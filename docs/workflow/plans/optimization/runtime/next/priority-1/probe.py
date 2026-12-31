"""Produce a disposable differential Archon in a separate copy of the BEFORE tree."""
from pathlib import Path
import difflib
import shutil
import sys

here = Path(__file__).resolve().parent
base = Path(sys.argv[1]).resolve()
root = base / 'probe-source'
shutil.copytree(base / 'source', root)
path = root / 'telos-core/src/typing/runtime_conformance.rs'
adapter = root / 'telos-core/src/modules/package_executable.rs'
old = path.read_text()
assert old == (base / 'before.rs').read_text()
hooks = r"""
// Diagnostic copy only. One VM benchmark on this thread per process.
#[derive(Default, Clone, Copy, Debug, serde::Serialize)]
struct IdentityProbe {
    reuse: bool,
    entered: u64,
    no_method: u64,
    first: u64,
    first_none: u64,
    artifact_authority: u64,
    snapshot: u64,
    metadata_projected: u64,
    metadata_error: u64,
    metadata_empty: u64,
    qualifying: u64,
    second: u64,
    second_none: u64,
    reused: u64,
    mismatches: u64,
}
thread_local! {
    static IDENTITY_PROBE: std::cell::Cell<IdentityProbe> = std::cell::Cell::new(IdentityProbe::default());
}
fn identity_record(f: impl FnOnce(&mut IdentityProbe)) {
    IDENTITY_PROBE.with(|cell| {
        let mut v = cell.get();
        f(&mut v);
        cell.set(v);
    });
}
pub(crate) fn start_identity_probe() {
    let reuse = std::env::var("P1_IDENTITY").as_deref() == Ok("reuse");
    IDENTITY_PROBE.with(|c| c.set(IdentityProbe { reuse, ..Default::default() }));
}
pub(crate) fn finish_identity_probe() {
    let tally = IDENTITY_PROBE.with(|c| c.get());
    eprintln!("[identity-probe] {}", serde_json::to_string(&tally).unwrap());
}
"""
idx = old.index('fn resolve_runtime_conformance_environment_impl(')
prefix = old[:idx] + hooks + '\n'
s = old[idx:]
def change(a,b):
    global s
    assert a in s, a
    s = s.replace(a,b,1)
change('    if vm.runtime_conformance_environments.get(projected_conformance_env_id)', '''    identity_record(|p| p.entered += 1);
    if vm.runtime_conformance_environments.get(projected_conformance_env_id)''')
change('        return Ok(projected_conformance_env_id);','''        identity_record(|p| p.no_method += 1);
        return Ok(projected_conformance_env_id);''')
change('    let snapshot_opt = vm', '''    identity_record(|p| {
        p.first += 1;
        p.first_none += u64::from(callable_identity.is_none());
        p.artifact_authority += u64::from(vm.typing_registry.artifact_receiver_authority().is_some());
    });
    let snapshot_opt = vm''')
change('        if has_projected {','''        if has_projected {
            identity_record(|p| p.metadata_projected += 1);''')
change('        if has_callable_constraints || has_decl_conforms_hint {','''        if has_callable_constraints || has_decl_conforms_hint {
            identity_record(|p| p.metadata_error += 1);''')
change('        return Ok(RuntimeConformanceEnvironmentId::EMPTY);','''        identity_record(|p| p.metadata_empty += 1);
        return Ok(RuntimeConformanceEnvironmentId::EMPTY);''')
change('    let type_env = vm','''    identity_record(|p| p.snapshot += 1);
    let type_env = vm''')
change('    let callable_id = RuntimeTypes::callable_identity(&vm.typing_registry, &stable_callable)', '''    identity_record(|p| p.qualifying += 1);
    let callable_id = if IDENTITY_PROBE.with(|c| c.get().reuse) {
        identity_record(|p| p.reused += 1);
        callable_identity
    } else {
        let again = RuntimeTypes::callable_identity(&vm.typing_registry, &stable_callable);
        identity_record(|p| {
            p.second += 1;
            p.second_none += u64::from(again.is_none());
            p.mismatches += u64::from(again != callable_identity);
        });
        assert_eq!(again, callable_identity, "identity changed after authority selection");
        again
    }''')
before = adapter.read_text()
a = before.index('    fn execute_bench_direct_entry(')
pre, post = before[:a], before[a:]
post = post.replace('        let started = std::time::Instant::now();','''        crate::typing::runtime_conformance::start_identity_probe();
        let started = std::time::Instant::now();''',1)
post = post.replace('        let elapsed_nanoseconds = started.elapsed().as_nanos();','''        let elapsed_nanoseconds = started.elapsed().as_nanos();
        crate::typing::runtime_conformance::finish_identity_probe();''',1)
assert 'start_identity_probe();' in post and 'finish_identity_probe();' in post
for file, content in [(path,prefix+s),(adapter,pre+post)]:
    file.write_text(content)
