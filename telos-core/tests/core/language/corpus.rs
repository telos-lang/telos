//! Language acceptance corpus.
//!
//! Each test runs the drivers assigned to its subject directory.

use super::support;

macro_rules! subject {
    ($name:ident, $directory:literal) => {
        #[test]
        fn $name() {
            support::check_subject($directory);
        }
    };
}

subject!(arithmetic, "arithmetic");
subject!(bindings, "bindings");
subject!(booleans, "booleans");
subject!(bytes, "bytes");
subject!(classes, "classes");
subject!(classes_implementations, "classes/implementations");
subject!(classes_traits, "classes/traits");
subject!(collections, "collections");
subject!(collections_ranges, "collections/ranges");
subject!(concurrency, "concurrency");
subject!(control_flow, "control_flow");
subject!(control_flow_loops, "control_flow/loops");
subject!(data, "data");
subject!(decorators, "decorators");
subject!(dispatch, "dispatch");
subject!(dispatch_dnu, "dispatch/dnu");
subject!(errors, "errors");
subject!(functional, "functional");
subject!(functions, "functions");
subject!(indexing, "indexing");
subject!(iteration, "iteration");
subject!(iteration_protocols, "iteration/protocols");
subject!(lexical, "lexical");
subject!(math, "math");
subject!(membership, "membership");
subject!(option, "option");
subject!(option_combinators, "option/combinators");
subject!(path, "path");
subject!(patterns, "patterns");
subject!(printing, "printing");
subject!(random, "random");
subject!(reflection, "reflection");
subject!(reflection_methods, "reflection/methods");
subject!(streams, "streams");
subject!(strings, "strings");
subject!(system, "system");
subject!(time, "time");
subject!(typing, "typing");
subject!(values, "values");

#[test]
fn iteration_disasm() {
    support::check_for_no_block_call("iteration/for_disasm_no_block_call.telos");
    support::check_for_zero_alloc_loop("iteration/for_disasm_no_block_call.telos");
    support::check_for_no_wrapsome("iteration/zero_alloc_disasm_probe.telos");
}

#[test]
fn corpus_inventory() {
    support::check_inventory();
}

#[test]
fn corpus_selection_rules() {
    assert!(support::selector_matches("tuples/access", "tuples/access/lookup.telos"));
    assert!(!support::selector_matches("tuples/access", "tuples/accessory/lookup.telos"));
    assert!(support::selector_matches("tuples/access/lookup.telos", "tuples/access/lookup.telos"));
    assert!(!support::selector_matches("tuples/access/lookup.telos", "tuples/access/lookup_extra.telos"));
    assert!(support::selector_matches("lookup", "tuples/access/lookup.telos"));
    assert!(support::group_matches("math.special", "math.special.gamma"));
    assert!(support::group_matches("math.special", "math.special"));
    assert!(!support::group_matches("math.special", "math.specialized"));
}

#[test]
fn run_selected_case() {
    support::check_single_case();
}
