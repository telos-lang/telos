---
id: LSPX002.C1.P1
category: LSPX
program: LSPX002
checkpoint: LSPX002.C1
kind: implementation
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on: []
follows: null
supersedes: null
deferred_reason: null
---

# LSPX002.C1.P1 — LSP performance baseline

Yes. If the goal is “Telos is the high-level object-oriented interface, Rust is the native implementation substrate,” then this deserves to be treated as a foundational interoperability model, not merely an FFI feature.

The closest analogy is not really “Telos can call Rust functions.” It is:

```text
Python                    Telos
  │                          │
Python object model       Telos object model
  │                          │
extension API             native extension API
  │                          │
C/C++ implementation      Rust implementation
  │                          │
NumPy/OpenCV/etc.         ndarray/image/polars/etc.
```

CPython extensions can expose ordinary Python modules, types, methods and subclasses while implementing them in C/C++; NumPy adds separate memory-sharing protocols so high-level objects can exchange large native buffers without converting them element-by-element.

For Telos, I think the right destination is even cleaner because Rust can be the privileged native implementation language from the beginning.

The first major decision is what “Rust compatibility” means.

It should not mean binary compatibility with arbitrary Rust crates. Rust's native `"Rust"` ABI explicitly provides no stability guarantee.

So this would be the wrong architecture:

```text
telos runtime
      ↓
loads arbitrary .rlib/.so
      ↓
calls Rust ABI directly
```

Instead:

```text
                Telos
                   │
        stable native object API
                   │
              Rust SDK
                   │
          ordinary Rust crate
                   │
    ndarray / tokio / image / etc.
```

Existing Rust crates remain normal Rust dependencies. A small native extension crate adapts them to Telos.

That is analogous to how Python doesn't magically understand every C library. An extension layer adapts native functionality into Python modules and objects.

And this leads to the most important architectural recommendation:

> Rust types should not define Telos's object model. Telos objects should contain or reference Rust implementations.

For example, conceptually:

```telos
native class Image {
    width() -> Int
    height() -> Int

    resize(width: Int, height: Int) -> Image

    save(path: Path) -> Result<(), IOError>
}
```

while Rust implements it with something like:

```rust
struct ImagePayload {
    image: image::DynamicImage,
}
```

The public thing is still a Telos `Image`.

`ImagePayload` is an implementation detail.

That gives you:

```text
Image
├── Telos class identity
├── metaclass
├── Telos inheritance
├── selectors
├── reflection
├── type contract
├── Phaldoc
├── ordinary Telos fields if desired
└── native payload
       └── Rust object
```

That is much better than saying:

```text
Rust struct == Telos class
```

because those two object models have fundamentally different constraints.

This also means native and pure-Telos implementations could eventually be interchangeable.

```telos
class Compressor {
    compress(data: Bytes) -> Bytes {
        ...
    }
}
```

could later be replaced by a Rust implementation without changing the public type/selector contract.

That's extremely valuable.

The second foundational decision is which side owns the API declaration.

I recommend that Telos does.

For mixed packages, something along these lines:

```text
graphics/
├── telos.toml
├── src/
│   ├── image.telos
│   └── color.telos
└── native/
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

`image.telos` contains the public object-oriented contract:

```telos
native class Image {
    static open(path: Path) -> Result<Image, ImageError>

    width() -> Int
    height() -> Int

    resize(width: Int, height: Int) -> Image
}
```

Rust says:

```rust
#[telos::class(Image)]
struct ImagePayload {
    inner: image::DynamicImage,
}
```

and:

```rust
#[telos::method(Image, "resize(_:height:)")]
fn resize(
    image: NativeRef<ImagePayload>,
    width: usize,
    height: usize,
) -> NativeResult<ImagePayload> {
    ...
}
```

The exact syntax is obviously future work. The important relationship is:

```text
Telos declaration
       │
       │ authoritative public contract
       ▼
Rust implementation
       │
       │ build-time verification
       ▼
native module
```

I strongly prefer this over Rust macros being the only definition of the API.

Why?

Because then the LSP, checker and documentation system do not need to load or execute the native library to understand it.

They just see ordinary Telos declarations:

```text
LSP             sees Image
checker         sees Image
docs            see Image
type system     sees Image
reflection      sees Image
package index   sees Image
```

Rust is implementation.

That's exactly the abstraction you're describing.

There are then several areas that need explicit language/runtime decisions.

1. Native ABI stability. I would copy one particularly good idea from CPython: have multiple compatibility levels.

Python distinguishes its ordinary/version-specific C API from a Limited API / Stable ABI; the stable subset sacrifices some implementation-specific optimizations in exchange for binaries that work across multiple Python versions.

Telos could have:

```text
Telos Native API
    rich source-level Rust API

Telos Stable Native ABI
    narrow opaque binary interface

Telos Internal Native API
    runtime/core only; no stability guarantee
```

For example:

```text
telos-native       Rust SDK
telos-native-sys   raw ABI
```

Binary package:

```text
image-1.2.0
linux-x86_64
telos-abi1
```

The stable ABI should expose opaque handles and functions, never Rust layouts.

Something like conceptually:

```rust
type PhValue = u64;      // actual representation undecided
type PhHandle = *mut ...;

extern "C" fn telos_module_init_v1(
    runtime: *const PhRuntimeApiV1,
    module: *mut PhModule
) -> PhStatus;
```

The Rust SDK turns that ugly ABI into safe Rust abstractions.

That allows the internal VM representation to change without breaking every extension.

2. Ownership and GC. This is probably the hardest runtime-design piece.

Telos owns object lifetime.

Rust owns native payload correctness.

The bridge should look roughly like:

```text
Telos GC object
      │
      └── native payload slot
               │
               ▼
             Box<T>
```

When the Telos object becomes unreachable:

```text
GC
 ↓
native finalization hook
 ↓
drop(Box<T>)
 ↓
Rust Drop
```

But native payloads that themselves retain Telos objects are more difficult.

You cannot simply store an untracked VM pointer in:

```rust
struct Widget {
    callback: PhValue,
}
```

because the GC does not know that `callback` is reachable.

You need SDK-owned handles:

```text
Local<T>       valid only during native call
Root<T>        GC-visible persistent reference
Weak<T>        non-owning GC reference
NativeRef<T>   borrowed native payload
NativeMut<T>   mutable native payload guard
```

or equivalent names.

The GC integration contract becomes fundamental.

A native payload either:

```text
contains no Telos references
```

or participates in tracing:

```text
NativePayload::trace(&mut Tracer)
```

I would favor making the safe SDK types automatically traceable wherever possible rather than expecting extension authors to manually write GC visitors.

3. Rust lifetimes must not escape into the Telos model.

This is a lesson PyO3 has had to formalize: a dynamic-language object can survive arbitrarily long, so an exported native object cannot safely contain ordinary short-lived Rust borrows; PyO3 consequently restricts exposed classes with lifetime parameters and recommends owned/shared representations instead.

Telos should adopt the same underlying principle:

```text
long-lived Telos-visible native payload
→ owned / 'static
```

But native calls may use temporary borrowing:

```rust
fn hash(data: &[u8]) -> u64
```

if the SDK guarantees:

```text
borrow exists only for this native invocation
```

So the bridge should distinguish very sharply between:

```text
borrowed argument
owned argument
persistent handle
```

That lets Rust remain efficient without exposing lifetime syntax to Telos.

4. Conversion must distinguish zero-copy from converting/copying.

This is essential.

A naive FFI layer eventually becomes:

```text
Telos List
    ↓ copy
Vec<T>
    ↓ Rust computation
Vec<T>
    ↓ copy
Telos List
```

For tiny things, fine.

For a 4 GB matrix, catastrophic.

PyO3 itself explicitly distinguishes conversions into ordinary Rust types, which may carry conversion cost, from operating on interpreter-native objects with near-zero conversion overhead.

Telos's SDK should make this visible in the Rust type system.

For example:

```rust
FromTelos<T>
IntoTelos<T>

BorrowTelos<'vm, T>
NativeView<'vm, T>
```

Then:

```rust
String
```

might mean owned/copy/conversion.

Whereas:

```rust
PhStr<'vm>
```

means borrowed Telos string storage.

Likewise:

```rust
Vec<u8>
```

versus:

```rust
PhBytes<'vm>
```

This is a very worthwhile distinction.

5. Telos needs a first-class buffer/memory protocol.

If you want a future Telos equivalent of NumPy, Polars, Arrow, image processing, ML tensors, audio, GPU buffers, database columns, etc., ordinary object FFI is insufficient.

NumPy's array interface exists specifically so array-like objects can share N-dimensional data buffers rather than copying data between implementations.

Telos should eventually have a language/runtime-level protocol something conceptually like:

```text
Buffer
├── memory owner
├── data
├── byte length
├── element type
├── shape
├── strides
├── mutability
├── alignment
└── device/location
```

Not necessarily a literal class with those fields.

Then:

```text
Telos Array
      │
      ├─────────── zero-copy ─────────► ndarray
      │
      ├─────────── zero-copy ─────────► image
      │
      ├─────────── zero-copy ─────────► compression
      │
      └─────────── zero-copy ─────────► foreign library
```

The central concept should probably be a lease:

```text
BufferLease
```

While Rust holds the lease:

```text
storage cannot move/free
```

and for mutable access:

```text
no conflicting mutable/shared access
```

This is where Rust's borrow model can actually help Telos implement a very safe buffer protocol.

6. Basic type mappings need exact decisions.

You'd need a canonical Rust ↔ Telos mapping.

Some are natural:

```text
Rust              Telos

bool              Bool
String            String
&str              borrowed String
Vec<u8>            Bytes
&[u8]             borrowed Bytes
Option<T>          Option<T>
Result<T,E>        Result<T,E>
()                 ()
```

`Option` and `Result` are an especially nice fit given the direction Telos has already taken.

But numbers need considerable thought.

Rust has:

```text
i8 i16 i32 i64 i128 isize
u8 u16 u32 u64 u128 usize
f32 f64
```

Telos's final numeric hierarchy needs to decide how these are represented and checked.

You want to avoid an FFI surprise such as:

```text
Telos Int
→ Rust i32
→ silent overflow
```

The bridge must define exact range checking and conversion failure.

7. Rust generics and Telos generics must not be naïvely equated.

This is another big one.

Rust:

```rust
struct Matrix<T> { ... }
```

is monomorphized into concrete compiled representations.

Telos's:

```telos
Matrix<Float>
```

is a runtime-visible type specialization under the model we've been developing.

Those are related but not identical.

So:

```text
Rust generic
≠
Telos generic
```

The bridge could support explicit registrations:

```rust
#[telos::specializations(
    Matrix<f32>,
    Matrix<f64>,
    Matrix<i64>
)]
```

or type-erasure internally:

```rust
struct MatrixPayload {
    dtype: DType,
    storage: ...
}
```

For scientific-computing libraries, type-erased native storage is often going to fit Telos's dynamic object model better.

This decision has to integrate with the type specialization/canonicalization model we've already worked out.

8. Native classes should remain ordinary Telos classes with respect to inheritance.

I would not make a parallel:

```text
NativeClass
```

object model visible to programmers.

A native-backed class should participate normally in:

```text
inheritance
metaclasses
reflection
selectors
method families
type checking
attributes
subclassing
```

The native payload is merely one implementation facility.

This likely implies instance layout based on composition:

```text
Telos instance
├── class pointer
├── ordinary Telos state
└── optional native payload
```

rather than trying to make the Rust struct itself be the VM object.

That also lets a Telos subclass extend a native class:

```telos
class Thumbnail : Image {
    label

    describe() {
        ...
    }
}
```

without requiring Rust to understand the subclass layout.

9. Constructor and partial initialization semantics need care.

Suppose:

```telos
Image open(path)
```

ultimately creates:

```rust
ImagePayload
```

and Rust initialization fails halfway through.

The object must never become a partially initialized visible Telos instance.

So native construction should be transactional:

```text
allocate/build Rust payload
      ↓ success
create/attach Telos instance
      ↓
publish result
```

or otherwise have explicit initialization state.

10. Errors and panics need separate semantics.

Normal Rust failures:

```rust
Result<T, E>
```

should normally map to Telos `Result<T,E>`.

A Rust panic is something else.

It must never arbitrarily unwind through the Telos runtime boundary. Rust's FFI documentation explicitly requires careful ABI treatment for unwinding, and `catch_unwind` only catches unwinding panics, not `panic=abort`.

I would make official Telos native modules use generated boundary trampolines:

```text
Telos
   ↓
generated Rust trampoline
   ↓
catch_unwind
   ↓
extension implementation
```

Then:

```text
Result::Err
    → normal declared failure

Telos Error/raise
    → language exceptional path

Rust panic
    → NativePanicError / extension failure
```

Whether production configuration should recover or terminate on a panic deserves its own decision, but never let it accidentally cross the boundary.

11. Threading and `Send`/`Sync` need to become part of the native-object contract.

Rust libraries will naturally contain:

```text
Send + Sync resources
Send but !Sync resources
!Send thread-affine resources
```

Telos must decide whether an object/fiber can migrate between OS threads.

That determines whether native payloads require:

```text
Send
Send + Sync
```

or can declare:

```text
thread-affine
```

PyO3 has had to explicitly impose thread/lifetime restrictions on native classes for similar reasons.

I would not simply require `Send + Sync` universally. It would unnecessarily exclude useful Rust libraries.

Instead make thread capability metadata explicit.

12. Blocking native work needs scheduler integration.

A Rust extension doing:

```rust
std::fs::read(...)
```

or a 500 ms compression operation must not freeze the Telos runtime scheduler.

Native methods probably need classifications like:

```text
fast native
blocking
CPU-intensive
async
```

or runtime APIs that let them enter the appropriate execution domain.

Ideally a native function that has converted all inputs to owned Rust values can detach completely from VM access while doing expensive work.

13. Rust `Future`s should eventually map into Telos concurrency.

This becomes necessary if Telos wants serious access to Tokio, network libraries, database clients, etc.

PyO3's async integration similarly requires an adapter between Rust `Future`s and Python's coroutine/event-loop model.

Telos should not bake Tokio itself into the native ABI.

Instead:

```text
Rust Future
     ↓
NativeFuture adapter
     ↓
Telos scheduler/fiber
```

The bridge needs to define:

```text
polling
wakeups
cancellation
object rooting while suspended
panic/error propagation
thread affinity
```

That should be designed alongside the final Telos fiber/concurrency model.

14. Callbacks need VM re-entry semantics.

This matters as soon as a Rust library wants:

```rust
sort_by(...)
map(...)
event callback
parser callback
GUI callback
```

and Telos passes:

```telos
|x| { ... }
```

Rust can't simply retain a borrowed pointer to the block.

It needs something like:

```rust
Root<PhCallable>
```

Then invoke:

```rust
ctx.call(callback, args)
```

through an official VM re-entry API.

If the callback occurs on a foreign Rust thread, the runtime must either permit safe re-entry or marshal the callback onto a Telos execution thread.

This decision intersects directly with fibers.

15. Native reflection metadata should be generated at build time.

This is another place where your LSP work pays off.

A native package should expose statically:

```text
classes
methods
selectors
parameter contracts
return contracts
inheritance
attributes
docs
constants
native capabilities
```

The LSP should not do:

```text
dlopen random native binary
execute module initializer
ask it what it contains
```

just to provide completion.

If the public declarations live in `.telos`, most of this already comes naturally.

The native build can additionally emit a compact metadata manifest for binary verification.

Then:

```text
Telos interface hash
         =
native module metadata hash
```

can be checked when loading.

That prevents accidentally installing:

```text
image.telos says resize(Int, Int) -> Image

native image.so actually exports incompatible ABI
```

16. Packaging needs to treat Rust as part of a Telos package, not a separate user workflow.

I would want:

```bash
telos build
```

to discover:

```text
pure Telos sources
+
native Rust sources
```

invoke Cargo when required, then produce one Telos package artifact.

Likewise:

```bash
telos publish
```

could publish:

```text
source package
+
platform binaries
```

similar conceptually to Python source distributions and native wheels.

A user should install:

```text
image
```

not manually install:

```text
image-telos-wrapper
image-rust-runtime
image-native-linux-x86
```

The registry resolves that.

17. There should be an escape hatch for raw Rust crates without forcing them into OO mapping.

Sometimes you don't want to expose a Rust type.

You just want:

```telos
Crypto.sha256(bytes)
```

implemented using:

```rust
sha2
```

Fine.

A mixed package should support native:

```text
methods
functions/module methods
classes
constants
opaque resources
```

without requiring every Rust abstraction to become a Telos abstraction.

This is especially important because Rust traits, lifetimes and generic combinators often have no sensible direct Telos representation.

The wrapper should adapt semantics, not mechanically transcribe Rust APIs.

18. Traits require an explicit policy.

I would not automatically map:

```rust
trait Read
```

to some Telos inheritance relationship.

Instead:

```text
Rust trait
    implementation mechanism

Telos protocol/interface/type contract
    language abstraction
```

A native wrapper can explicitly declare that a Rust-backed object satisfies a Telos protocol.

That avoids importing Rust's trait coherence, associated types, lifetime bounds and generic constraints into the Telos surface.

19. Unsafe Rust needs containment.

The SDK should strive for this:

```rust
#[telos::method]
fn foo(...) -> ... {
    // safe Rust
}
```

The generated trampoline and raw VM interaction can be unsafe internally.

Extension authors only need `unsafe` when they're actually doing unsafe things.

That's analogous to what PyO3 does by wrapping raw Python runtime interactions in higher-level Rust conversions, classes, borrowed handles and owned handles.

20. And finally, the type system should treat native contracts exactly like Telos contracts.

This is critical.

Given:

```telos
native class Image {
    resize(width: Int, height: Int) -> Image
}
```

the checker doesn't care that implementation is Rust.

It checks:

```telos
image.resize("big", 400)
```

exactly as it would for a pure Telos method.

The LSP gets exact return information.

The typed runner can check residual boundary conversions.

And the native build verifies that the Rust trampoline actually satisfies the declared signature.

So you get:

```text
                       Type contract
                            │
            ┌───────────────┼───────────────┐
            ▼               ▼               ▼
          LSP             checker       native builder
      understands it   validates uses   validates Rust bridge
                            │
                            ▼
                       typed runner
                     verifies residuals
```

This can become extremely strong.

The most important decisions I would lock in early are therefore:

- Telos object model is authoritative; Rust is implementation.
- Public native APIs are preferably declared as Telos interfaces/contracts.
- Rust native ABI is never used as Telos's plugin ABI because Rust explicitly does not guarantee its stability.
- Define a narrow, language-neutral stable ABI plus an ergonomic Rust SDK over it.
- Native objects use payload composition, not Rust struct layout as VM object layout.
- Long-lived native payloads are owned/`'static`; temporary call arguments may be borrowed.
- GC-visible handles are mandatory for native payloads retaining Telos objects.
- Rust `Option`/`Result` should map naturally into Telos's corresponding abstractions where type-compatible.
- Rust panic and Telos failure semantics remain separate.
- Build a zero-copy buffer/tensor protocol rather than relying on collection conversions.
- Rust generics and Telos generics are explicitly distinct.
- Thread affinity, blocking behavior, async and callback re-entry become declared native capabilities.
- LSP/checker consume static native interface metadata; they never need to execute native code.
- Mixed Rust/Telos source is one package and one registry identity.

If those foundations are right, you can get something very close to the Python/NumPy story—but with a much more intentional interface:

```text
Telos:
    ergonomic objects
    message sends
    reflection
    optional formal contracts
    fibers
    high-level APIs

Rust:
    memory-intensive algorithms
    SIMD
    native OS APIs
    networking
    cryptography
    parsers
    databases
    existing crates
    zero-copy storage
    hardware interaction

                   ↓

          one Telos object universe
```

That last part is what I would protect most strongly. Users should mostly be unable to tell whether `Image`, `Socket`, `Regex`, `DataFrame`, `Tensor`, or `Database` is written in Telos, Rust, or a mixture of both—except when they intentionally cross into low-level native APIs.

I think the core of the issue is this:

You want a language with Telos's object model and message sends to feel as natural as Python for general scripting and application-level work.

But you also want performance and low-level capabilities close to what Rust offers.

If you force every possible abstraction into the OO object model, you end up with either:

- awkward mappings (think Rust traits → Telos inheritance)
- or a type system that becomes unpleasantly complicated to keep fully sound.

So the strategy I'm advocating is:

Telos defines the visible universe of objects, contracts, messages and execution units ( Fibers, Tasks).

Rust is a high-performance implementation technology that can be used in several ways:

- inside objects, via Payload composition
- as standalone native modules implementing Telos contracts
- as libraries that expose low-level capabilities via restricted interfaces

The key idea is that the language surface stays clean and message-oriented.

Most Telos code never needs to know anything about Rust.

Even when you write a Telos module over Rust, the public interface should look like:

```telos
// NOT exposed via Rust ABI
native type Socket from rust/std::net::TcpSocket;

// Rust implementation satisfies this contract
interface closable {
  close()
}

// public message-passing API
method connect(address: String) -> Socket;

// Rust trait -> Telos interface example
interface readable implements closable {
  read(length: Int) -> Data;
}
```

The LSP and type checker only ever see the Telos surface.

Rust is only involved in the build step and the runtime execution kernel.

This way, you keep the Telos experience but can use Rust for performance.

What do you think of that as a way to resolve this trade-off?

Should I try to write out how this would look in the Rust SDK, LSP, and runner?
