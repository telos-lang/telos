# Runtime attenuation

**Guide 13.3 · turning a structural contract into a smaller runtime receiver**

`Capability.attenuate` is Telos's clearest example of the difference between **typing** and **authority**.

A protocol can give code a narrower static view. Attenuation goes further: it constructs a new identity-bearing object whose generated extension surface contains only the admitted required operations.

---

# The complete example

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

The observations are deliberately chosen to demonstrate the model rather than just successful syntax:

| Observation | Expected | What it proves |
|---|---:|---|
| `reader.read() == 7` | `true` | admitted operation reaches the target |
| `reader is File` | `false` | the returned capability has its own runtime identity |
| dynamic `write(99)` fails | `true` | omitted operation is absent at runtime, not merely hidden statically |
| `file.read() == 7` | `true` | the failed capability send never fell through to the target |

---

# Read the type contract literally

The Universe declaration is:

```telos
Self.attenuate<S, T>(
  _ value: T
) -> S::Closed
  where S |= Protocol,
        T::Surface <: S::Requirements::Open
```

Each part exists for a reason.

## `S |= Protocol`

`S` must be a protocol-shaped behavioral contract. It defines the authority surface being delegated.

## `T::Surface <: S::Requirements::Open`

The target is not required to have *exactly* `S`'s surface.

It must cover `S`'s **required operations**, and it may have surplus behavior.

For the example:

```text
Reader requirements
    read() -> Int

File surface
    read()  -> Int
    write(Int) -> Unit

coverage succeeds because File provides the required read operation
```

This open-requirements proof is specific to attenuation's creation contract. It does **not** relax ordinary closed structural subtyping elsewhere in the language.

## Result: `S::Closed`

The returned capability has the closed generated extension shape promised by `S`.

That is the authority boundary:

```text
target coverage is open
    "does T provide everything S requires?"

delegated result is closed
    "the holder gets only the admitted generated S surface"
```

This asymmetry is intentional.

---

# Static narrowing versus attenuation

For ordinary API typing, an open protocol can provide a narrow view:

```telos
protocol ReaderView {
  read() -> Int
  ...
}

let reader: ReaderView = file
```

No new object is required:

```text
reader ───────────────────────────────► file
                                         read()
                                         write(_)

static type controls admitted source-level use through reader
```

Attenuation instead constructs:

```text
reader
  │
  ▼
generated capability object
  │
  ├── read() stub
  │       │
  │       └───────────────────────────► file.read()
  │
  └── no write(_) stub
```

The two references can coexist:

```telos
let file = File()                                 // owner keeps full object
let reader = Capability.attenuate<Reader, File>(file)  // delegate gets smaller object
```

Attenuation does not mutate, downgrade or consume the original target. It creates a separate delegated authority object.

---

# What exactly is generated?

For ground exact-selector attenuation, the compiler certifies the required routable non-reserved selector set and the VM synthesizes a generated class.

Conceptually:

```text
GeneratedReaderCapability
┌────────────────────────────────────┐
│ hidden target slot ───────────────► File
│                                    │
│ read()  -> forwarding ProxyStub    │
│                                    │
│ no write(_) stub                   │
└────────────────────────────────────┘
```

There is no interceptor slot because this is not interception.

The generated stub uses **forward delivery**:

```text
reader.read()
    │
    ▼
generated read() stub
    │
    ▼
fresh ordinary send to hidden target
    │
    ▼
File.read()
```

So attenuation gives **operation authority**. It does not freeze the exact implementation that will service `read()`.

---

# Why `Dynamic` cannot recover omitted behavior

This is the security-relevant part of the example:

```telos
let erased: Dynamic = reader

let writeRejected = (|| {
  erased.write(99)
}).attempt().isErr
```

The runtime performs lookup on the generated capability:

```text
erased.write(99)
      │
      ▼
generated capability lookup
      │
      ▼
no write(_) entry
      │
      ▼
terminal selector miss
```

It does **not** do:

```text
no stub?
   then try hidden target      ✗
```

A missing capability selector never falls through to the hidden target. Without this rule, attenuation would collapse into ordinary static narrowing after erasure.

---

# Required, optional and reserved operations

## Required operations

Required routable protocol entries produce the delegated authority surface.

## Optional operations

Optional entries do not become authority merely because the target happens to implement them.

If:

```telos
protocol Reader {
  read() -> Int
  optional flush() -> Unit
}
```

then target-side `flush()` does not automatically produce a capability stub. Optionality does not mean "copy this operation if convenient"; it means it is not part of the required coverage obligation.

## Reserved root operations

Reserved root behavior stays local to the generated capability object. It is not forwarded as ordinary target extension behavior.

That preserves the generated object's own identity and prevents root operations/reflection from becoming an unwrapping channel.

## Final target members

Target finality is about inheritance/override behavior, not about capability exposure. A final target operation omitted from the generated capability still has no stub and therefore does not create an authority hole.

---

# Creator authority

Attenuation can be created in a viewer that legitimately has access to target behavior the eventual holder does not.

The generated stubs therefore retain bounded creator authority sufficient to perform the hidden target operations represented by those stubs.

The boundary is exact:

```text
creator authority
      │
      ▼
generated stubs for S::Closed
      │
      ├── admitted hidden-target sends
      └── nothing else

holder cannot extract:
  hidden target
  creator viewer
  reusable authority token
  omitted selectors
```

This is how attenuation can intentionally delegate behavior without exporting the target itself.

---

# Current implementation boundary

The current `feat/const-data` implementation strongly covers the exact-selector case used above:

- required exact selectors are certified at creation;
- surplus target behavior is not exposed;
- optional operations are omitted;
- `Dynamic` does not recover omitted selectors;
- root behavior remains local;
- the generated object is not nominally the target;
- a `Dynamic` target cannot substitute for the static coverage proof.

Two current limits matter when reading the ratified model:

1. a generic wrapper whose attenuation surface remains symbolic at the creating call is rejected with `type.proxy.attenuation_surface_not_ground`;
2. the normative symbolic-rest model is broader than the exact canonical-selector path currently admitted by the VM.

The model remains: **open proof of target coverage, closed delegated capability, live forwarding within that closed authority domain**.

Normative owner: [attenuated capabilities](../../../../../../docs/spec/lang/dispatch/capabilities.md).
