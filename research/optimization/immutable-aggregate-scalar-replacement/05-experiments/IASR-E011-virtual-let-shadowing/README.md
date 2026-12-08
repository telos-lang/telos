# IASR-E011 — virtual let publication and shadowing

## Question

Does current LANG005 preserve lexical initializer resolution when a virtualized local shadows an outer binding of the same source name?

## Source-confirmed mismatch

Ordinary let lowering compiles the initializer first, then binds the resulting value.

ProductPlanner follows the same semantic order: it visits the initializer before inserting the new candidate binding into its scope.

The virtual binding code path differs:

1. reserve_virtual_binding_slots(source_symbol, ...);
2. the head local is immediately named with the new source symbol;
3. compile_virtual_constructor_into_slots(initializer, ...);
4. only after compilation, register ActiveVirtualProduct.

Nested lexical shadowing is allowed because add_local rejects only same-depth redeclaration.

Therefore a reference to an outer binding with the same name inside the initializer can resolve to the newly reserved inner virtual head slot during code generation.

## Minimal discriminator

    let x = 7
    if true {
      let x = Pair(x, 2)
      x.first
    }

Semantic analysis resolves the constructor argument x to the outer Int binding.

If the inner Pair binding is virtualized, code generation reserves the inner source-named x slot before compiling Pair(x, 2). Ordinary name resolution then finds the inner scratch slot instead of the outer x.

## Correctness rule

A virtual destination for a new lexical binding must remain compiler-private until the initializer has completed successfully.

Use the same publication pattern already implemented for executable pattern bindings:

- reserve destination slots under synthetic names;
- compile/stage the initializer while outer lexical resolution remains intact;
- after success, rename/promote the head local to the source symbol;
- then publish ActiveVirtualProduct / binding facts.

## Status

SOURCE-CONFIRMED lowering defect; runtime differential NOT RUN.
