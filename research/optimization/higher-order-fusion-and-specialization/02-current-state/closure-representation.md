# Telos closure and block representation

Source-confirmed against `feat/const-data` HEAD `89fa9338f45d` on 2026-12-08.

## Compiled callable

`telos-core/src/callable.rs` defines `Callable` as shared compiled code plus metadata, including:

- `Chunk`;
- stack-slot requirements;
- arity and parameter shape;
- `UpvalueDescriptor` entries describing local versus outer-upvalue capture.

This compiled callable is distinct from a runtime closure instance.

## Runtime ClosureObject

`telos-core/src/heap/closure.rs` defines `ClosureObject` with:

- shared `Rc<Callable>`;
- defining module;
- heap upvalue-cell handles;
- lexical class;
- `super_anchor`;
- foreign-receiver guard;
- intrinsic-context requirement and optional `IntrinsicContext`.

A block template can therefore have fixed code identity while runtime instances differ in their captured cells and contextual metadata.

## Runtime BlockObject

`telos-core/src/heap/block.rs` wraps the closure handle with:

- `home_frame_token`;
- runtime type environment;
- runtime conformance environment.

The block wrapper is semantically relevant to non-local return and generic/conformance lookup. Eliminating only the `ClosureObject` is therefore not equivalent to eliminating the whole block representation.

## Allocation path

`Bytecode::Closure` in `vm/dispatch.rs`:

1. reads the template closure;
2. resolves/captures every upvalue descriptor;
3. allocates a fresh `Object::Closure`;
4. stamps the current frame token and runtime environments;
5. allocates a fresh `Object::Block`;
6. pushes the block value.

This establishes two explicit guest heap-object allocation sites for ordinary block materialization, plus any newly allocated upvalue cells.

No dynamic allocation count has yet been measured.
