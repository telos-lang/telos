# Universe package documentation

These pages describe the package modules authored under `../src/`. Import
paths follow the source layout: for example,
`../src/time/calendar/.telos` defines `universe.time.calendar`.

## Language and callable model

- [`universe.callable`](callable.md) — functions, closures, methods, and callable families.
- [`universe.feature`](feature.md) — behavior for disabled feature flags.
- [`universe.iteration`](iteration.md) — iteration protocols and adapters.
- [`universe.type`](type.md) — type forms, domains, shapes, and dispatch types.

## Collections and computation

- [`universe.collection`](collection.md) — collection types and data structures.
- [`universe.functional`](functional.md) — effects, persistent sequences, folds, algebra, and optics.

## Runtime and platform modules

- [`universe.concurrency`](concurrency.md) — fibers, futures, and scheduler support.
- [`universe.diagnostic`](diagnostic.md) — errors and tracing.
- [`universe.fs`](fs.md) — filesystem module.
- [`universe.io`](io.md) — input and output module.
- [`universe.net`](net.md) — networking module.
- [`universe.path`](path.md) — path module.
- [`universe.process`](process.md) — process module.

## Data and numeric facilities

- [`universe.crypto`](crypto.md) — SHA-1.
- [`universe.json`](json.md) — JSON module path and root exports.
- [`universe.math`](math.md) — real, integer, and complex math.
- [`universe.numeric`](numeric.md) — rational, complex, quaternion, and arithmetic types.
- [`universe.random`](random.md) — random generators and distributions.
- [`universe.regex`](regex.md) — regular-expression module.

## Reflection, text, and time

- [`universe.reflect`](reflect.md) — reflection descriptors, metadata, and queries.
- [`universe.text`](text.md) — UTF-8 text APIs.
- [`universe.time`](time.md) — clocks, durations, zones, and calendar values.
- [`universe.time.calendar`](time.calendar.md) — civil calendar values and date arithmetic.

[`module-map.md`](module-map.md) maps each package path to its source root.
