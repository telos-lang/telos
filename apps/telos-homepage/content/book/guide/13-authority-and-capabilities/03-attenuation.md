# Runtime attenuation

**Guide 13.3 · production-backed example · `Capability.attenuate`**

A narrower static type is often enough for ordinary API design. It is not enough when the runtime object itself must stop exposing surplus operations to the holder.

`Capability.attenuate` exists for that stronger requirement.

## Complete example

The following source is kept intentionally close to the production regression `capability_attenuate_confines_target_to_protocol`:

```telos
from universe.proxy import Capability

protocol Reader {
  read() -> Int
}

class File {
  mut _data: Int

  init Self() {
    _data = 7
  }

  read() -> Int {
    _data
  }

  write(_ n: Int) -> Unit {
    _data = n
  }
}

let file = File()
let reader = Capability.attenuate<Reader, File>(file)

let readOk = reader.read() == 7
let isFile = reader is File

let erased: Dynamic = reader
let writeRejected = (|| {
  erased.write(99)
}).attempt().isErr

let targetUntouched = file.read() == 7
```

Complete source: [`examples/attenuated-file/main.telos`](examples/attenuated-file/main.telos).

| Binding | Expected value | Meaning |
|---|---:|---|
| `readOk` | `true` | the admitted route forwards |
| `isFile` | `false` | the capability is a distinct runtime object |
| `writeRejected` | `true` | erasing to `Dynamic` does not recover the omitted selector |
| `targetUntouched` | `true` | failed use of the capability did not mutate the retained target |

## Read the construction expression

```telos
let reader =
  Capability.attenuate<Reader, File>(file)
```

Each part has a different role:

| Part | Meaning |
|---|---|
| `Reader` | requested structural authority surface |
| `File` | static target type used in the coverage proof |
| `file` | runtime target retained opaquely by the generated capability |
| result `Reader::Closed` | closed extension surface promised to the holder |

The public Universe declaration is:

```telos
Self.attenuate<S, T>(_ value: T) -> S::Closed
  where S |= Protocol,
        T::Surface <: S::Requirements::Open
```

The target may have surplus behavior. It only has to cover the required open requirements of `S`. Surplus target selectors are deliberately not copied into the generated capability.

## Static narrowing and attenuation are different

For a surplus-tolerant static view, use an open protocol:

```telos
protocol ReaderView {
  read() -> Int
  ...
}

let reader: ReaderView = file
```

That assignment retains the same runtime object:

```text
reader --------> File
                 read()
                 write(_)
```

The closed `Reader` used by attenuation is deliberately different: `Capability.attenuate` proves the target against `Reader::Requirements::Open`, then returns `Reader::Closed`. Ordinary closed-surface subtyping is not relaxed just to make attenuation work.

Attenuation creates a second identity:

```text
reader
  |
  v
Generated capability
  |-- hidden target ------> File
  |                         read()
  |                         write(_)
  |
  '-- read() forwarding stub

no write(_) stub exists on the generated capability
```

That missing stub is the confinement boundary.

## Why `Dynamic` does not reopen the target

The strongest line in the example is not `reader.read()`. It is:

```telos
let erased: Dynamic = reader

let writeRejected = (|| {
  erased.write(99)
}).attempt().isErr
```

A dynamic send is performed against the generated capability object. The runtime does not apply a fallback rule such as "if the capability does not understand this selector, try its hidden target."

```text
erased.write(99)
      |
      v
lookup write(_) on generated capability
      |
      v
no forwarding stub
      |
      v
terminal miss
```

Without this rule, attenuation would be only a compile-time convenience.

## Optional entries are not ambient authority

Current regression coverage also exercises:

```telos
protocol Reader {
  read() -> Int
  optional flush() -> Unit
}
```

If the target happens to define `flush()`, attenuation does not synthesize that optional operation merely because the target has something at the selector. Required authority comes from the selected capability surface, not from scanning the target for extra behavior.

## Reserved root operations stay local

Root operations such as `toString` are not forwarded as ordinary extension stubs. Calling a reserved root operation observes the generated capability object itself rather than silently acting on the hidden target.

This matters for identity and reflection: a holder must not be able to unwrap the target by treating root behavior as a forwarding tunnel.

## What the compiler proves

Before runtime synthesis the compiler establishes the requested surface and target coverage. For ground structural attenuation it projects the required routable non-reserved selector set into creation evidence.

```text
Reader requirements
      |
      | prove File covers them
      v
certified selector scope
      |
      v
Capability.attenuate creation site
```

A `Dynamic` target cannot provide that proof and is rejected.

## What the VM constructs

The native boundary does not rediscover the surface from the target. It reads compiler-certified creation evidence and synthesizes an attenuating generated class.

```text
GeneratedCapability<Reader>
+-------------------------------+
| slot 0: hidden File target    |
|                               |
| read() -> forwarding stub     |
|                               |
| no interceptor slot           |
| no write(_) route             |
+-------------------------------+
```

The same generated-proxy machinery is reused, but attenuation selects forward-only delivery rather than interception.

## Current implementation status

On current `feat/const-data`:

- exact required-selector attenuation is implemented;
- omitted selectors remain unavailable through `Dynamic`;
- the generated capability has its own runtime identity;
- root selectors remain local;
- target coverage is checked;
- surplus target selectors are permitted but not exposed;
- optional entries are omitted.

Two boundaries remain important:

1. a generic wrapper whose attenuation surface is still symbolic is currently rejected with `type.proxy.attenuation_surface_not_ground`;
2. the ratified symbolic-rest attenuation model is broader than the exact canonical-selector path currently admitted by the VM.

Normative owner: [capability attenuation](../../../../../../docs/spec/lang/dispatch/capabilities.md). Runtime behavior is exercised in `telos-core/tests/core/language/typed_interception.rs`.
