//! Publish new direct and reflected methods between construction and use.
use telos_core::heap::Object;
use telos_core::method::{MethodObject, Signature, SignatureKind};
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;

#[test]
fn ordered_lineages_retain_their_bilateral_world_through_publication_and_gc() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("Archon.toml"),
        r#"[package]
name = "order_test"
namespace = "order_test"
version = "0.1.0"
[lib]
[[bin]]
name = "order_test"
entry = "order_test.main"
"#,
    )
    .unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(
        dir.path().join("src/main.telos"),
        r#"
from universe.collection import BTreeMap, MutBinaryHeap
from universe.traits import Eq, PartialOrd, Ord
from universe import Ordering

base class Key {
  _rank: Int
  init Self(_ rank: Int) { _rank = rank }
  rank -> Int = _rank
  ==(_ other: Any) -> Bool {
    if other is Key { return _rank == other.rank }
    false
  }
  <=>(_ other: Key) -> Ordering {
    if _rank < 0 { unsupported() }
    if _rank == 99 { return Ordering::Unordered }
    _rank <=> other.rank
  }
  <=>(from other: Key) -> Ordering {
    if _rank == -2 { unsupported() }
    other.rank <=> _rank
  }
  descending(_ other: Key) -> Ordering {
    if _rank < 0 { unsupported() }
    other.rank <=> _rank
  }
  descendingReflected(_ other: Key) -> Ordering = _rank <=> other.rank
  min(_ other: Key) -> Key = if _rank < other.rank { self } else { other }
  max(_ other: Key) -> Key = if _rank > other.rank { self } else { other }
  clamp(_ low: Key, _ high: Key) -> Key = self.max(low).min(high)
}

impl Eq for Key {}
impl PartialOrd for Key {}
impl Ord for Key {}

class Preferred is Key {
  mut _calls: Int
  init Self(_ rank: Int) {
    super(rank)
    _calls = 0
  }
  calls -> Int = _calls
  <=>(from other: Key) -> Ordering {
    _calls = _calls + 1
    if self.rank == 5 { unsupported() }
    other.rank <=> self.rank
  }
}

let one = Key(1)
let two = Key(2)

fn forwarded<T>(_ first: T) -> BTreeMap<T, Int> where T |= Ord {
  BTreeMap<T, Int>().setting(1, for: first)
}

let before = forwarded(one).setting(2, for: two)
let blank = BTreeMap<Key, Int>()
let reflected = forwarded(Key(-1))
let invalid = forwarded(Key(99))
let heap = MutBinaryHeap<Key>()
heap.push(one)
let saved = heap.freeze

class Probe {
  init Self() {}

  verify -> Bool {
    let child = before.setting(3, for: Key(3))
    let edited = child.thaw
    edited[Key(1)] = 4
    let retained = edited.freeze
    let fromEmpty = blank.setting(1, for: one).setting(2, for: two)
    let fresh = forwarded(one).setting(2, for: two)
    let oldFallback = reflected.setting(2, for: two)
    let newFallback = forwarded(Key(-1)).setting(2, for: two)
    let preferred = Preferred(4)
    let withSubclass = before.setting(4, for: preferred)
    let declining = Preferred(5)
    let afterDecline = before.setting(5, for: declining)
    let oldHeap = saved.thaw
    oldHeap.push(two)
    let newHeap = MutBinaryHeap<Key>()
    newHeap.push(one)
    newHeap.push(two)
    let mut raised = false
    try { let _ = invalid.get(two) } catch error { raised = true }
    let mut exhausted = false
    try { let _ = reflected.get(Key(-2)) } catch error { exhausted = true }
    raised and exhausted and before.get(one).unwrap == 1 and before.size == 2 and
      child.lastEntry.unwrap.key.rank == 3 and retained.firstEntry.unwrap.key === one and
      retained.get(one).unwrap == 4 and fromEmpty.firstEntry.unwrap.key === one and
      fresh.firstEntry.unwrap.key === two and (one <=> two) === Ordering::Greater and
      oldFallback.firstEntry.unwrap.key.rank == -1 and newFallback.firstEntry.unwrap.key === two and
      preferred.calls > 0 and withSubclass.lastEntry.unwrap.key === preferred and
      declining.calls > 0 and afterDecline.lastEntry.unwrap.key === declining and
      oldHeap.peek.unwrap === two and newHeap.peek.unwrap === one
  }
}
let probe = Probe()
export probe
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(dir.path().to_path_buf())).unwrap();
    let mut vm = telos_core::vm::VM::new();
    vm.run_compiled(&program).unwrap();
    let module = vm.module_registry.get(program.initialization_order.last().unwrap()).unwrap().object;
    let one = vm.heap.module(module).get(vm.interner.find("one").unwrap()).unwrap();
    let probe = vm.heap.module(module).get(vm.interner.find("probe").unwrap()).unwrap();
    let class = one.class(&vm);
    for (selector, donor) in [("<=>(_)", "descending(_)"), ("<=>(from)", "descendingReflected(_)")] {
        let selector = vm.interner.find(selector).expect("operator selector");
        assert!(vm.heap.class(class).get_method(selector).is_some());
        let donor = vm.heap.class(class).get_method(vm.interner.find(donor).unwrap()).unwrap();
        let replacement = MethodObject::new(Signature::new(selector, SignatureKind::Method(1), 1), vm.heap.method(donor).kind, Some(class));
        let replacement = vm.heap.alloc(Object::Method(Box::new(replacement)));
        vm.install_method_binding(class, selector, replacement).unwrap();
    }
    vm.force_gc();
    let verify = vm.get_or_intern("verify");
    assert_eq!(vm.send_dynamic(probe, verify, &[]).unwrap(), Value::bool(true));
}
