# Aegis comparative experiments

These experiments extend the qualified Java and Python baselines without modifying their source trees. They snapshot the relevant projects, verify source fingerprints, use temporary build directories, and preserve machine-readable results, generated source, and raw diagnostics under each experiment's evidence directory.

## Reproduce

Run from the parent resources directory on macOS:

```bash
export JAVA_HOME=$(/usr/libexec/java_home -v 17)
cd python/aegis && uv sync --locked --python 3.12 && cd ../..
python/aegis/.venv/bin/python experiments/extension/extend.py
python/aegis/.venv/bin/python experiments/surface/qualify.py
python/aegis/.venv/bin/python experiments/multidimensional/qualify.py
python/aegis/.venv/bin/python experiments/arguments/qualify.py
python/aegis/.venv/bin/python experiments/continuations/qualify.py
```

The experiments intentionally use the same locked Python environment as the application. They do not modify the original three-arm implementations. Expected negative witnesses and exploratory typing diagnostics are not treated as unexpected failures.

## Findings

- [Fourth-arm extension](extension/README.md): a fourth job and artifact are added to temporary copies of both applications. The generic replication algorithms remain unchanged. Source changes, tests, and source fingerprints are preserved.
- [Surface transformation](surface/README.md): a Java source generator emits typed interface and decorator implementations, and Python maps each service member through the existing ParamSpec combinator. Both techniques accept the fourth arm without changing their transformation algorithm.

- [Multidimensional dispatch](multidimensional/README.md): two argument dimensions, incomparable maximal arms, explicit intersection, result monotonicity, typed arm objects, and checker-specific overloaded-callable inference.

- [Argument transformation](arguments/README.md): nonidentity lowering, typed exposed/source/result indices, generic ticket retrieval, ParamSpec argument packs, cross-arm failure boundaries, and signature collapse.

- [Retained and forwarded continuations](continuations/README.md): immutable typed capture, replacement, nested adaptation and replication, receiver-local revocation, retained body replay and compatible live reselection.

None of these experiments establishes general language superiority, a runtime performance comparison, or native arm-indexed continuation equivalence. They are positive alternative baselines for the Telos research comparison. The same input manifests were verified for the two recorded runs.
