use telos_core::heap::MAX_LIST_CAPACITY;
use telos_core::value::Value;

use super::vm_support::run_inline;

#[test]
fn list_with_capacity_reserves_and_rejects_invalid_requests() {
    let (vm, module) = run_inline("let items: List<Int> = List<Int>.withCapacity(4)\nitems.append(11)\nlet empty: List<Int> = List<Int>.withCapacity(0)\n")
        .expect("capacity constructors compile and run");

    let items_symbol = vm.interner.find("items").expect("items symbol");
    let items = vm.heap.module(module).get(items_symbol).expect("items binding");
    let items_id = items.as_obj().expect("List is heap-backed");
    assert_eq!(vm.heap.list(items_id).elements(), &[Value::int(11)]);

    let empty_symbol = vm.interner.find("empty").expect("empty symbol");
    let empty = vm.heap.module(module).get(empty_symbol).expect("empty binding");
    let empty_id = empty.as_obj().expect("List is heap-backed");
    assert!(vm.heap.list(empty_id).is_empty());

    let negative = match run_inline("List<Int>.withCapacity(-1)\n") {
        Err(error) => error,
        Ok(_) => panic!("negative capacity must fail"),
    };
    assert!(negative.to_string().contains("List capacity must be nonnegative"));

    let source = format!("List<Int>.withCapacity({})\n", MAX_LIST_CAPACITY + 1);
    let oversized = match run_inline(&source) {
        Err(error) => error,
        Ok(_) => panic!("over-budget capacity must fail"),
    };
    assert!(oversized.to_string().contains("shared limit"), "{oversized}");
}

#[test]
fn list_direct_indexing_is_strict_and_optional_lookup_normalizes() {
    let source = r#"
let values = List<Int>()
values.append(10)
values.append(20)
let last = values.get(-1).unwrap
let missing = values.get(2).isNone
let mut fallbackCalls = 0
let present = values.get(-1, orElse: |index| {
  fallbackCalls = fallbackCalls + 1
  index
})
let absent = values.get(5, orElse: |index| {
  fallbackCalls = fallbackCalls + 1
  index
})
let mut rejected = 0
try { let _ = values.at(-1) } catch error { rejected = rejected + 1 }
try { let _ = values.at(2) } catch error { rejected = rejected + 1 }
try { let _ = values[-1] } catch error { rejected = rejected + 1 }
try { values.at(-1, put: 99) } catch error { rejected = rejected + 1 }
try { values[-1] = 99 } catch error { rejected = rejected + 1 }
let unchanged = values.at(1)
"#;
    let (vm, module) = run_inline(source).expect("strict and optional List indexing");
    for (name, expected) in [
        ("last", Value::int(20)),
        ("missing", Value::bool(true)),
        ("present", Value::int(20)),
        ("absent", Value::int(5)),
        ("fallbackCalls", Value::int(1)),
        ("rejected", Value::int(5)),
        ("unchanged", Value::int(20)),
    ] {
        let symbol = vm.interner.find(name).expect("global symbol");
        assert_eq!(vm.heap.module(module).get(symbol), Some(expected), "{name}");
    }
}

#[test]
fn growable_collection_cursors_never_revive_after_observed_exhaustion() {
    let source = r#"
let list = List<Int>()
let listCursor = list.iter
let listInitiallyEmpty = listCursor.next.isNone
list.append(1)
let listSticky = listCursor.next.isNone
let freshList = list.iter.next.unwrap

let buffer = Buffer<Int>(4)
buffer.push(1)
let bufferCursor = buffer.iter
let bufferFirst = bufferCursor.next.unwrap
buffer.push(2)
let bufferLive = bufferCursor.next.unwrap
let bufferEnd = bufferCursor.next.isNone
buffer.push(3)
let bufferSticky = bufferCursor.next.isNone

let dict = IndexedDict<String, Int>()
dict.insert(1, for: "one")
let dictCursor = dict.iter
let dictFirst = dictCursor.next.isSome
let dictEnd = dictCursor.next.isNone
dict.insert(2, for: "two")
let dictSticky = dictCursor.next.isNone

let set = OrderedSet<Int>()
set.add(1)
let setCursor = set.iter
let setFirst = setCursor.next.unwrap
let setEnd = setCursor.next.isNone
set.add(2)
let setSticky = setCursor.next.isNone

let bag = MutableBag<Int>()
bag.add(1)
let bagCursor = bag.iter
let entriesCursor = bag.entries.iter
let bagFirst = bagCursor.next.unwrap
let entriesFirst = entriesCursor.next.isSome
let bagEnd = bagCursor.next.isNone
let entriesEnd = entriesCursor.next.isNone
bag.add(2)
let bagSticky = bagCursor.next.isNone
let entriesSticky = entriesCursor.next.isNone
"#;
    let (vm, module) = run_inline(source).expect("collection cursor exhaustion fixtures");
    for name in [
        "listInitiallyEmpty",
        "listSticky",
        "bufferEnd",
        "bufferSticky",
        "dictFirst",
        "dictEnd",
        "dictSticky",
        "setEnd",
        "setSticky",
        "entriesFirst",
        "bagEnd",
        "entriesEnd",
        "bagSticky",
        "entriesSticky",
    ] {
        let symbol = vm.interner.find(name).expect("global symbol");
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::bool(true)), "{name}");
    }
    for (name, expected) in [("freshList", 1), ("bufferFirst", 1), ("bufferLive", 2), ("setFirst", 1), ("bagFirst", 1)] {
        let symbol = vm.interner.find(name).expect("global symbol");
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::int(expected)), "{name}");
    }
}
