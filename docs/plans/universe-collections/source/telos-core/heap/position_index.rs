//! Architectural draft: incremental positional index repair for Vec-backed keyed collections.
//!
//! `IndexedDictObject` and `OrderedSetObject` currently store `hash -> Vec<slot>`
//! buckets and rebuild that index after cloning their entire entry Vec for many
//! positional mutations. This helper preserves the existing representation but
//! repairs slot numbers in place after the Vec itself is edited.

use std::collections::{HashMap, TryReserveError};

/// Hash-bucket index whose payloads are positions in an external entry Vec.
///
/// Bucket order is intentionally not semantic. Lookup checks the referenced
/// entries for key equivalence, so repairing numeric positions is sufficient.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PositionIndex {
    buckets: HashMap<i64, Vec<usize>>,
}

impl PositionIndex {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn bucket(&self, hash: i64) -> &[usize] {
        self.buckets.get(&hash).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn insert_initial(&mut self, hash: i64, slot: usize) {
        self.buckets.entry(hash).or_default().push(slot);
    }

    /// Ensures one additional slot can be indexed under `hash` using the
    /// runtime's current infallible-allocation policy.
    ///
    /// This is the drop-in path for existing IndexedDict/OrderedSet, whose Vec
    /// mutations likewise do not surface allocation failure as a catchable
    /// error. Preparing before entry mutation still prevents bucket growth from
    /// occurring after the logical commit has started.
    pub(crate) fn prepare_hash_slot(&mut self, hash: i64) {
        self.buckets.entry(hash).or_default().reserve(1);
    }

    /// Pre-reserves one additional position in `hash`'s bucket.
    ///
    /// This variant is retained for a future runtime policy that surfaces
    /// allocator failure as a recoverable ResourceLimit before mutation.
    pub(crate) fn try_prepare_hash_slot(&mut self, hash: i64) -> Result<(), TryReserveError> {
        let created = if self.buckets.contains_key(&hash) {
            false
        } else {
            self.buckets.try_reserve(1)?;
            self.buckets.insert(hash, Vec::new());
            true
        };

        let reserve = self.buckets.get_mut(&hash).expect("hash bucket was just ensured").try_reserve(1);
        if let Err(error) = reserve {
            if created {
                self.buckets.remove(&hash);
            }
            return Err(error);
        }
        Ok(())
    }

    /// Repairs existing positions after an entry is inserted at `slot`, then
    /// indexes the newly inserted entry under `hash`.
    pub(crate) fn after_insert(&mut self, slot: usize, hash: i64) {
        for positions in self.buckets.values_mut() {
            for position in positions {
                if *position >= slot {
                    *position += 1;
                }
            }
        }
        self.buckets.get_mut(&hash).expect("after_insert requires a prepared hash bucket").push(slot);
    }

    /// Removes the deleted entry's position and shifts all following positions
    /// left by one.
    pub(crate) fn after_remove(&mut self, slot: usize, hash: i64) {
        let mut remove_bucket = false;
        if let Some(positions) = self.buckets.get_mut(&hash) {
            positions.retain(|position| *position != slot);
            remove_bucket = positions.is_empty();
        }
        if remove_bucket {
            self.buckets.remove(&hash);
        }

        for positions in self.buckets.values_mut() {
            for position in positions {
                if *position > slot {
                    *position -= 1;
                }
            }
        }
    }

    /// Applies the exact positional permutation produced by `Vec::remove(from)`
    /// followed by `Vec::insert(to, entry)`.
    pub(crate) fn after_move(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }

        for positions in self.buckets.values_mut() {
            for position in positions {
                *position = remap_move_position(*position, from, to);
            }
        }
    }

    /// Reindexes one existing slot when its cached hash changes.
    pub(crate) fn replace_hash(&mut self, slot: usize, old_hash: i64, new_hash: i64) {
        if old_hash == new_hash {
            return;
        }

        let mut remove_bucket = false;
        if let Some(positions) = self.buckets.get_mut(&old_hash) {
            positions.retain(|position| *position != slot);
            remove_bucket = positions.is_empty();
        }
        if remove_bucket {
            self.buckets.remove(&old_hash);
        }
        self.buckets
            .get_mut(&new_hash)
            .expect("replace_hash requires a prepared destination bucket")
            .push(slot);
    }

    pub(crate) fn clear(&mut self) {
        self.buckets.clear();
    }

    #[cfg(test)]
    fn positions_for(&self, hash: i64) -> Vec<usize> {
        let mut positions = self.bucket(hash).to_vec();
        positions.sort_unstable();
        positions
    }
}

fn remap_move_position(position: usize, from: usize, to: usize) -> usize {
    if position == from {
        return to;
    }

    if from < to {
        if position > from && position <= to {
            return position - 1;
        }
        return position;
    }

    if position >= to && position < from {
        return position + 1;
    }
    position
}

#[cfg(test)]
mod tests {
    use super::{PositionIndex, remap_move_position};

    #[test]
    fn insertion_shifts_following_slots() {
        let mut index = PositionIndex::new();
        index.insert_initial(10, 0);
        index.insert_initial(20, 1);
        index.insert_initial(10, 2);

        index.try_prepare_hash_slot(30).unwrap();
        index.after_insert(1, 30);

        assert_eq!(index.positions_for(10), vec![0, 3]);
        assert_eq!(index.positions_for(20), vec![2]);
        assert_eq!(index.positions_for(30), vec![1]);
    }

    #[test]
    fn removal_deletes_slot_and_shifts_suffix() {
        let mut index = PositionIndex::new();
        index.insert_initial(10, 0);
        index.insert_initial(20, 1);
        index.insert_initial(10, 2);

        index.after_remove(1, 20);

        assert_eq!(index.positions_for(10), vec![0, 1]);
        assert!(index.bucket(20).is_empty());
    }

    #[test]
    fn move_mapping_matches_vec_semantics() {
        assert_eq!(remap_move_position(1, 1, 4), 4);
        assert_eq!(remap_move_position(2, 1, 4), 1);
        assert_eq!(remap_move_position(4, 1, 4), 3);

        assert_eq!(remap_move_position(4, 4, 1), 1);
        assert_eq!(remap_move_position(1, 4, 1), 2);
        assert_eq!(remap_move_position(3, 4, 1), 4);
    }

    #[test]
    fn move_repairs_all_buckets_without_rehashing() {
        let mut index = PositionIndex::new();
        index.insert_initial(1, 0);
        index.insert_initial(2, 1);
        index.insert_initial(3, 2);
        index.insert_initial(4, 3);

        index.after_move(0, 3);

        assert_eq!(index.positions_for(1), vec![3]);
        assert_eq!(index.positions_for(2), vec![0]);
        assert_eq!(index.positions_for(3), vec![1]);
        assert_eq!(index.positions_for(4), vec![2]);
    }
}
