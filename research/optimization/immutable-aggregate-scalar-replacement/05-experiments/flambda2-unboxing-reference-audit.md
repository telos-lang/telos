# Flambda2 unboxing reference audit — IASR-R005

Classification: EXTERNAL-CONFIRMED checked-in regression expectations; not a newly executed test. Pinned OxCaml commit 530620aa29a063f3867016eddc3e06be4a43d485, 2026-12-08.

Local toolchains: telos-coq OCaml 5.2.1, switch 5.5.0 OCaml 5.5.0, both arm64 and flambda:false. No Flambda2 executable established or built.

Audited fixtures under testsuite/tests/flambda2/examples:
- [block_unboxed.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/block_unboxed.ml) and its .simplify.reference: record construction removed in foo, naked float passed to handler, x reused.
- [float_unboxing_rec.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/float_unboxing_rec.ml) and reference: naked counter and float loop state, boxed float only at final return.
- [option_accumulator_unboxing.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/option_accumulator_unboxing.ml) and reference: no Some/Just accumulator construction, nonrecursive exit discriminator/payload with poison on inactive branch. Not proof of unrestricted recursive variant unboxing.

Pinned test harness requests compile_only, flambda2, setup-ocamlopt.byte-build-env, ocamlopt.byte with dump-simplify, check-fexpr-dump. Reproduce with matching source-built compiler and its test harness, capturing compiler provenance and comparing generated dumps. No exact standalone command or successful test run asserted. Local source cache .artifacts/ocaml-source/testsuite/tests/flambda2/examples/.

Do not count top-level module/closure constructors as loop allocations. Reference dumps are structural evidence only: no dynamic allocation counts, timing, machine register mapping or performance parity. See [dossier](../01-literature/ocaml-unboxing.md).
