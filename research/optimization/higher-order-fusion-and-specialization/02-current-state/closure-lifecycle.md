# Initial Telos closure lifecycle cross-check

Source-confirmed against live feat/const-data, HEAD 89fa9338f45d5be29527602568db8453853e3abb (dirty tree not assumed clean). Preliminary, not complete normative audit.

- telos-core/src/compiler/lib/expr.rs:2922 emits Bytecode::Closure for a compiled block template (callsite located; surrounding compiler path outstanding).
- telos-core/src/compiler/lib/scope.rs:958–1025 resolve_upvalue_in marks enclosing locals captured or recursively chains descriptors through outer function; add_upvalue deduplicates (index,is_local). resolve_captured_mutable distinguishes mutable binding without changing flags.
- telos-core/src/vm/dispatch.rs:3808 onward Closure reads template, clones descriptor vector and Rc callable, inherits lexical class/super anchor/foreign receiver guard/intrinsic context, builds captured upvalue vector using local capture or existing outer cell, allocates Object::Closure(Box<ClosureObject>) and Object::Block, stamps home frame token plus type/conformance environment, pushes block Value. This is two explicit guest allocation sites for ordinary runtime block creation, excluding possible upvalue allocations. Not a dynamic count or measured cost.
- dispatch.rs:5918–5941 GetUpvalue resolves Open {fiber,slot} against owning live or parked fiber stack; Closed stores value; checks uninitialized binding, surfaces absence, pushes result. SetUpvalue and close/capture, GC root paths, nonlocal returns and exception cleanup require follow-up.

Consequences: known code identity alone does not justify eliminating block materialization. Any replacement must preserve home frame and lexical context, intrinsic/type/conformance context, shared capture identity, late initialization, mutable updates, fiber and GC visibility. Establish exact normative spec and runtime tests first. An immutable, nonescaping, context-independent closure is a suitable initial test candidate, not a proven Telos optimization yet.
