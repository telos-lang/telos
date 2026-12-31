# Universe migration

Move **every standard guest failure** to immutable `data` with explicit or generated Error evidence. Keep `BaseError` as an opt-in library facility for user classes. `Raised`, `TypeCheckSite`, reasons, test records, validation values and host terminations describe other things. Giving them all a raise method would erase distinctions clients need.

[D11](decisions.md#ratification-register) fixes the migration policy. The [file inventory](inventory.md) covers the working sources. The [retained taxonomy](../../../../spec/lang/diagnostic/planned-taxonomy.md) supplies most target fields. This plan adds compatibility constraints from actual constructors and catch sites. The ledger gives target names and layouts. Verify each against its producer, caller and catch set before changing the public surface. Refer to [implementation order](implementation.md) before changing any public type.

## Preserve behavior while changing representation

1. Record each current qualified name, declaration and case identity, callable selector, access level, payload, catch membership, return channel, display and native producer. Capture fixtures for their semantics. Include typed variables and patterns in other packages, bootstrap-created values and generated checks.
2. Supply an immutable replacement and actual Error evidence at each producer. Use an exact-case type alias for an old name **only** if the whole old set equals the target case. An alias alone does not preserve constructor routes, subclassing, reflected names or artifact identity. Retain checked constructor adapters when representable. Otherwise migrate source, issue a breaking-change diagnostic and keep the old image usable with its matching toolchain.
3. Rewrite affected declaration, producer, import, type annotation, handler, test and package export as one coherent unit. Keep a given operation's failure channel unless its API owner separately approves a change. Old and new artifacts must never disagree silently on a type's representation.
4. Run the family gates with old inputs and new source. Require both positive and negative catch membership, payload fidelity, no partial mutation, output parity where promised, and fresh-process consumption with provider source denied. Switch the default only after those checks.

**Missing evidence has a cost.** Many current constructors receive prose only. Move extraction to the failing producer. Never reverse-parse a message or fill unknown offsets, indices, counts, selectors, native codes or source positions with zero. If an API truly lacks the fact, retain a compatibility product with an explicit optional field or a separate unavailable reason. Do not widen a narrow catch to make the fixture pass.

## Class ledger

The baseline contained 31 descendants plus the native root across ten source files. The private implementation replaced the UnwrapError class with a three-case data type in `diagnostic.protocol`. The live hierarchy now has 30 descendants. Each row identifies the intended destination and a distinguishing migration check. Case names after `::` are abbreviated here. Generate the full selector shape in source.

| Current class | Destination and structured data | Compatibility check |
|---|---|---|
| [Error](../../../../../packages/universe/src/diagnostic/error.telos) | Trait `Error`, alias `AnyError`, immutable `MessageError(summary)` for deliberate free text | `Error("…")` becomes a typed family when known, else `MessageError`. Migrate bare `Error()` separately. Root catch still sees every ordinary guest failure |
| `MessageNotUnderstood` | Product `MessageNotUnderstood(receiver: Any, sent: AnyMessage)` | Keep real receiver, sent selector and arguments under existing access policy. Compute visible suggestions separately. Distinguish missing selector, denied access and no applicable arm |
| `CannotYieldAcrossNativeFrame` | `FiberError::YieldAcrossNativeFrame(native: Option<Selector>)` | Preserve native boundary and reject root/dead-frame misclassification. Audit resume and yield independently |
| `UseAfterCloseError` | `StreamError::UseAfterClose` | Native resource and source stream paths agree. A second idempotent close still succeeds |
| `UnwrapError` | `UnwrapError::{EmptyOption, ErrResult, OkResult}` with optional note and relevant payload | `unwrap` and `expect` classify the wrong case even for arbitrary `E`. `get()` raises the actual error |
| `TimeoutError` | `Timeout(after: Duration, operation: Option<Selector>)` | Retain duration at scheduling site. A late completion cannot replace a winning timeout |
| [ArgumentError](../../../../../packages/universe/src/diagnostic/argument.telos) | Product `ArgumentError(selector?, slot?, reason)`, grouping `ArgumentFailure` | Broad old catches include two descendants. Rewrite broad catches to the group. Keep construction of a plain argument failure distinct |
| `InvalidIntervalError` | `IntervalError(lower, upper, problem)` with unordered/empty reasons, also `ArgumentFailure` | Unordered comparisons and invalid intervals remain catchable by the old broad group |
| `RangeOverlapError` | `RangeOverlapError(lower, upper)` as a distinct product in `ArgumentFailure` and `CollectionFailure` | Keep this product unless case-specific evidence is proven. Putting it in a root-wide `CollectionConflict` conforming to `ArgumentFailure` would also catch duplicate keys |
| `KeyError` | `IndexingError::Key(key: Any)` | Preserve actual key with safe Display. A missing lookup via Option still returns None |
| `IndexError` | `IndexingError::Index(index, count)` | Preserve requested coordinate and count. Text boundary failures need the original string index and a reason where relevant |
| `SliceError` | `IndexingError::Slice(lower, upper, count, reason)` | Preserve open bounds and invalid coordinate/type cases. No partial replacement |
| `DuplicateKeyError` | `CollectionConflict::DuplicateKey(key: Any)` | Preserve observable `key` and the duplicate chosen by iteration order |
| `BijectionConflictError` | `CollectionConflict::BijectionConflict(key, value)` | Failed association leaves both directions intact |
| [ZipLengthMismatchError](../../../../../packages/universe/src/diagnostic/iteration.telos) | `ZipLengthMismatch(position, exhausted)` | Preserve strict zip termination and identify the exhausted lane. No extra iterator consumption for diagnostics |
| [PreconditionError](../../../../../packages/universe/src/diagnostic/contracts.telos) | `ContractViolation::Precondition(holder, selector?, condition)` | Catchable separately at entry. Preserve source expression and mode |
| `PostconditionError` | `ContractViolation::Postcondition(holder, selector?, condition)` | Check once at the contracted exit, including explicit return paths |
| `InvariantError` | `ContractViolation::Invariant(holder, selector?, condition)` | Preserve reentrancy guard, receiver isolation and exceptional exit. These three cases favor exact catches over a single product with a kind tag |
| [Utf8Error](../../../../../packages/universe/src/text/errors.telos) | `Utf8Error(validUpTo: Int, errorLength: Option<Int>)` | Both positional and labeled constructors. Invalid after a nonempty valid prefix, truncated sequence and lossy conversion |
| `IntParseError` | Immutable named product with target, position, integer radix and reason | Preserve `Int.parse` overloads and old optional index view. Invalid radix versus invalid text stays distinguishable |
| `FloatParseError` | Immutable named product with target, position and reason | Keep the Float-only catch. Check overflow and invalid literals without echoing raw input |
| `BoolParseError` | Immutable named product with target, position and reason | Preserve exact accepted Boolean spellings. A failed parse is a returned error |
| [SelectorSyntaxError](../../../../../packages/universe/src/selector.telos) | `SelectorSyntaxError(position, reason)` | `Selector.parse` invalid input returns `Result::Error`. A pattern passed as a selector receives a useful correction |
| `SelectorFormationError` | Sum for slot order, kind/base mismatch and duplicate label. Extend after auditing decoder reasons | `Selector.make` returns typed failure with the right offending part. Keep invalid reflective requests distinct |
| [NumericalRangeError](../../../../../packages/universe/src/math/errors.telos) | `NumericalError::OutOfRange(operation)` in `NumericFailure` | Sum/mean and finite binary64 limits retain their operation. Separate invalid input from an unrepresentable result |
| `NumericalEvaluationError` | `NumericalError::DidNotConverge(operation, iterations)` or a distinct evaluation reason | Use nonconvergence only with producer evidence. Preserve exported construction even if in-tree calls are rare |
| [EntropyError](../../../../../packages/universe/src/random/secure.telos) | `EntropyError(osCode?, reason)` | Retain the native failure at the adapter. Never include generated data or assume an OS code exists |
| [UnflushedError](../../../../../packages/universe/src/collection/bytes.telos) | `StreamError::Unflushed(pending)` | A failed close leaves the writer open with the pending suffix intact |
| `ConcurrentOperationError` | `StreamError::ConcurrentOperation(operation)` | Reject overlap without cancelling the active operation or clearing its busy flag |
| `StreamProtocolError` | `StreamError::InvalidByteCount(count, submitted)` | Preserve invalid negative and excessive counts, leave retryable bytes intact |
| `WriteZeroError` | `StreamError::WriteZero(remaining)` | Reject lack of progress without looping or dropping the buffered suffix |
| [AssertionRaised](../../../../../packages/universe/src/testing/assertion.telos) | `AssertionRaised(site, relation, actual, expected, detailMessage)` | Maintain the harness classifier and operand rendering. Do not replace structured assertion details with a generic string |

The three scalar parse products initially share a `ValueParseReason` and a common `ValueParseFailure` trait. This preserves the distinct [text API](../../../../spec/universe/text.md) signatures. A single `ValueParseError` product with a target field cannot provide three disjoint type catches. Consider consolidation only if the owners accept new catch semantics. A shared `ParseFailure` requires a genuine `TextPosition` with zero-based UTF-8 offset and one-based line and Unicode code-point column. Keep a separate binary span group and do not promise text positions for non-text input. Migration adapters without location evidence cannot conform to a trait that requires it.

## Existing structured errors

| Existing data | Required work |
|---|---|
| [TypeError](../../../../../packages/universe/src/diagnostic/type_error.telos) | Add Display and Error evidence using current expected/actual descriptors and `TypeCheckSite`. Preserve all six sites, normalized admitted domain, exact selector and slot. A site is a classification value |
| [Unimplemented](../../../../../packages/universe/src/diagnostic/unimplemented.telos) | Keep declaring holder and selector. Move inherent message logic behind one Display witness. Reject guessed holder identity |
| [Unsupported](../../../../../packages/universe/src/feature/unsupported.telos) | Keep `Member` and `Operands` with their current exact fields. Never expose the bilateral probe's private decline |
| [MethodAcquisitionError](../../../../../packages/universe/src/diagnostic/method_acquisition_error.telos) | Provide disclosure-safe messages for all six cases. `Unavailable` reveals no inaccessible arm, signature, help or per-arm code. Acquisition remains Result-based |
| [UriSyntaxError](../../../../../packages/universe/src/reflect/uri.telos) | Preserve internal construction and `Uri.parse` result. Keep reason, add position at the native parser if available. Require accurate positions before adopting the text grouping |

Do not turn [tooling query outcomes](../../../../../packages/universe/src/reflect/result.telos), `TypeCheckSite`, `AssertionFailure`, `FailureDetail`, `TestFailure`, `TestFailed`, `TestOutcome`, `ErrorType`, `FailureOrigin`, `Validation`, `Option`, or `Result::Error` into throwable types by name. [Testing failures](../../../../../packages/universe/src/testing/failure.telos) retain their reporting role. `AssertionRaised` is the guest condition.

## Producers and callers

The baseline contains 44 single-line `Result<…, Error>` matches across eight files, including locals. Changing every one to `AnyError` would erase useful public contracts.

| Surface | Target change | Gate |
|---|---|---|
| `callable/function.telos` | Preserve `attempt`, infer success where possible, return `AnyError`. Add occurrence-preserving capture | A normally returned error and an actual raise differ |
| `concurrency/future.telos` and `completion_source.telos` | Keep heterogeneity with `AnyError` in public outcomes, callbacks, rejections, all-settled and timeout forwarding. Store a single internal failure record | Completion order, failed adoption, user callback failure, timeout winner, rethrow provenance and no double settlement |
| `collection/buffer.telos` | `push` returns a capacity case of `ResourceExhausted` including requested and allowed sizes | At capacity the buffer and cursor stay unchanged |
| `collection/list.telos` | `insert`, `remove`, `swap` and `replace` return the appropriate indexing family or exact case | Distinguish both swap indices and invalid slices. Retain narrower returns only after auditing assignments to existing Result types |
| `collection/indexed_dict.telos` | Move/remove return indexing failure. Insert has index and duplicate-key outcomes | Use a closed error union when proven through the full ABI or an explicit `any CollectionFailure` boundary after both indexing and conflict families adopt that group. Preserve the original concrete value on `get()` |
| `collection/ordered_set.telos` | Move/remove use indexing. Insert/replace also preserve duplicate-member rejection | Keep the existing argument catch for duplicates until a separate identity decision. Use a witnessed heterogeneous boundary when needed |
| `collection/bytes.telos` | Keep `close` synchronous, `finish` as future of result, and `catch` paths distinct. Use `AnyError` for open wrapped providers and a concrete stream type for closed operations | Test throw before submission, rejected future and returned inner failure separately. No implicit close or finalization |

For heterogeneous collections, prefer an explicit closed union of witnessed concrete types when existing type and artifact owners support that projection. Otherwise use a grouping existential only if every old member carries that exact group. Use `AnyError` with the failure set documented when neither option applies. Do not grant all argument failures collection membership for one operation. Do not wrap a failure in a second domain object just to narrow a signature. Before changing any public result, qualify assignment and callback compatibility. Never assume generic covariance.

Other producers need a source-level pass even when no declaration changes locally.

- `collection/range.telos` uses blank-root text for missing bounds, absent size and bad indices. Use interval/range failures or indexing failures with actual coordinates. `array`, `vector`, `slice`, `buffer` and `bytes` forward `rawSliceBounds` errors. Preserve this direct raise with `get()` where appropriate. Audit map, mutable map, range map, bijection, tuple, strict iteration and adapter paths together.
- Follow the [UTF-8 migration](end-to-end.md) to keep the valid prefix and invalid length while preserving the separate Option, Result and lossy APIs. `int`, `float` and `bool` construct prose containing input. Derive reason and location before discarding parser state. Review string-index boundary errors, substrings, numeric conversions and reductions.
- [Selector natives](../../../../../telos-core/src/primitive/selector.rs) currently construct `Ok` on success but send invalid parse and formation through `RuntimeError::Message`. Build the declared error case on failure. Change the decoder's lossy failure path first. Apply the same success/failure audit to URI parsing, `Message` construction/decode and exact method acquisition.
- Time, calendar, backoff, random, math, numeric, iteration and other argument producers need selector, slot and reason at the source. Keep existing preconditions separate from optional future `parse` redesigns. Do not globally turn argument raises into Result returns.
- Replace root-only scheduler deadlock, future self-adoption and inconsistent settlement messages by distinct `FiberError` or `FutureError` conditions where guest-reachable. A proven corrupt state belongs to the fatal owner. Change [fiber wakeup](../../../../../telos-core/src/primitive/fiber.rs) and source `await` together. Preserve `Fiber.error`, `Tracer.threw` and `expectRaises` via `AnyError`.
- [Attribute contexts](../../../../../packages/universe/src/attribute.telos) document compiler-only bodies. Preserve static rejection and fail-closed context issuance. Migrate placeholder throws to a typed internal rejection only where executable source needs it. Test harness, event stream, context and registration checks get typed test-protocol failures. Preserve an original selector error as cause, without exposing private test registration data.
- Functional adapters (`ReaderResult`, `StateResult`, `rollbackOnError`, folds and Validation) retain unrestricted `E`. Their short-circuit, rollback and accumulation rules must not acquire an Error requirement. Printing `Result::Error` uses its existing variant identity.

### I/O extensions

The proposed `IoError(kind, operation, path?, osCode?)` is a new immutable product, distinct from the current Rust host I/O enum. Add it when a real provider can supply the facts. Use the [planned cases](../../../../spec/lang/diagnostic/planned-taxonomy.md) for portable kinds and operations, including unknown platform errors. Keep unknown OS codes and lossy path rendering separate from identity. An exposed path must be an authorized snapshot. Preserve transient interruption policy in the platform adapter and keep cancellation on its owner. Protocol clients can implement a network grouping trait. A single value of `IoError` cannot conditionally acquire trait conformance based on its kind.

## VM disposition

The [current Rust enum](../../../../../telos-core/src/error.rs) is an implementation inventory. Classify each producer before enabling the [proposed mapping](../../../../spec/lang/diagnostic/vm-mapping.md). Some variants conflate invalid guest operations with malformed executable state. This table assigns the decision to the producer. No global conversion of strings to recoverable conditions is allowed.

| Rust variant or group | Target destination or boundary |
|---|---|
| `Raise` | Preserve witnessed guest value, origin, help and capture. Never box an already raised value again |
| `Type`, `TypeConversion`, `InvalidCompareReturn`, `InvalidHash` | `TypeError` with an exact boundary/result site and actual descriptors. Capture the typed producer before erasing to a string |
| `Arity`, `ArgumentError`, `SelectorPatternMismatch`, `AssociatedFamilyNoMatchingCandidate`, `NotAnAssociatedFamily` | Static rejection where known. Otherwise structured argument or boundary failure, preserving selector, expected shape and slot |
| `ComputedLabelNotSymbol`, `DuplicateArgumentLabel`, `DuplicateProductLabel`, `RecordFieldKeyType`, `RecordLabelNotSymbol`, `NonSymbolRecordKeyInExpansion`, `NonIterableStarOperand`, `InvalidStarStarOperand`, `NonSymbolMapKeyInExpansion`, `InvalidStarStarStarOperand` | Typed-away or dynamic pack/product boundary failure. Never expose a statically impossible case as a new user error class |
| `UnsupportedOperation`, `StrictZipLengthMismatch`, `PatternMismatch` | Appropriate `Unsupported` case only after the owning refusal rule, `ZipLengthMismatch`, `MatchError`. Protect private operator decline and distinguish a typed route miss |
| `ResourceLimit`, `ListCapacityLimit`, `ListAllocationFailure`, `ByteBufferLimit`, `ByteBufferAllocation`, `DepthExceeded`, `OptionNestingLimit`, `SendArityExceedsLimit` | Recoverable managed rejection becomes `ResourceExhausted` with limit facts if safely representable. Hard allocation/step budget, deadline, cancellation and host OOM retain host/fatal handling |
| `DivideByZero`, `NonFiniteNumber`, `NumericLimit`, `InvalidShift`, `InvalidBitIndex`, `UndefinedNumericOperation`, `NumericConversion`, `NumericOverflow` | `ArithmeticError` with exact operation, target, count or index. Separate numeric domain limits from host resource exhaustion |
| `NumericText` | Target-specific parse product, preserving byte offset and declared Result versus raise contract |
| `AbstractClass`, `InstantiateNonClass`, `AccessFieldsNonInstance`, `DirectEnumRootInstantiation` | Static rejection, or structured boundary TypeError for a genuine dynamic/reflective operation. Include the [class allocator](../../../../../telos-core/src/primitive/class.rs) that currently builds a generic `abstractClass` raise |
| `DeadFrameError`, `ConcurrentMutation`, `ImmutableCasePayload`, `FrozenMutation` | `FiberError::DeadFrame` or the appropriate `MutationError`. Preserve mutation atomicity |
| `InvalidSetSuper`, `FrozenNamespace`, `InvalidSuperClass`, `IncompatibleMethodLayout`, `DuplicateRestMethodFamily` | Declaration/load rejection or authorized tooling failure. No new general-purpose guest catch |
| `NotAllowed` | Inventory each site. Separate denied access, invalid fiber lifecycle and tooling errors. Do not treat denied access as a method miss |
| `UndefinedVariable`, `UninitializedBinding`, `UninitializedField`, `InvalidVariantPayloadSlot`, `UnknownVariantId`, `Internal` | Reject malformed state before execution or enter the fatal path for an invariant violation. Confirm guest-unreachability before reclassifying a live site |
| `Message` | Eliminate site by site. Fix selector Result failures first. Block retirement while any reachable source is unclassified |
| Other `PhError` paths | Normalize `NativeOrigin` once. Keep `NativeDecline` private. Split genuine I/O from parse, compilation, loading and string-only host diagnostics. Never let the catch reducer blindly wrap every host error |

### Compatibility edits the tools can offer

| Old use | Migration edit | What to check at the use site |
|---|---|---|
| `throw Error(summary)` | `throw MessageError(summary)` | Replace with a specific domain condition when its producer has structured facts |
| `r.unwrap` inside `on IoError e` | `r.get()` | Offer only when `E` carries the witness and the intended payload is caught here |
| `on ArgumentError e` | `on ArgumentFailure e` | Inspect use of subclass members and source shadows before changing the binding |
| `on KeyError e` | `on IndexingError::Key(key: _) e` | Confirm full exact selector, visibility and old constructor migration |
| `class X is Error` | `class X is BaseError` plus explicit conformances and details initialization | Review identity, inherited state, mutators and Debug. A leaf with no identity requirement can become data |
| `e.kind` or a symbolic branch | Match a domain case, payload or typed kind | Preserve the legacy host symbol for the old JSON consumer until its version changes |
| `throw e` from a handler | Bind the occurrence and call `raised.rethrow()` if preserving the original site is intended | Retain `throw e` for a deliberate new raise |
| `ensure { file.close }` | Handle the returned result, or use `file.close.get()` to let a close error win | Choosing which failure wins is a policy change, never an automatic fix |

Tie legacy host `kind` to the [existing symbol map](../../../../../telos-core/src/vm/api.rs) during migration. Resolve from the classified producer, never from instance slot 1 or parsing text. Keep the existing empty/absent behavior when no mapping exists. Explicitly qualify the message-miss layout conflict in [current behavior](current-state.md) and the result's old unqualified `Err` binding before removing compatibility.

## Retiring the class root

Keep one coherent source/metadata/image version at each step. Introduce the new trait, temporary native `ErrorObject` compatibility key if needed, and **explicit** conformances on every remaining guest class together. The old root's class-only slot layout must never be registered as the trait. Freeze an old toolchain and image as a rollback pair. Reject stale schema versions before execution. Avoid keeping two active implementations of throw.

Retire the old root only after all of these checks succeed.

- Native binding metadata, bootstrap registrations, [prelude exceptions](../../../../../telos-semantic/src/prelude.rs), [invariants](../../../../../telos-core/src/universe/invariants.rs), package exports, fixtures and artifact keys resolve the new identities. The old instance field ordinals and mutation selectors are absent from every raisable producer and renderer.
- No standard guest condition uses `is Error`, `is ErrorObject` or `is BaseError`. Distinguish class declaration syntax from legitimate type tests. Every catalogued condition has an immutable payload, a checked Error witness, an intentional Debug policy and a producer test. No residual `Error()` or `Error(text)` root construction remains. Qualified Result variants stay intact.
- Old narrow and broad handlers, `unwrap` sites, imports, class extensions and old kind-based branches have a recorded rewrite or explicit compatibility break. Include package clients in [the inventory](inventory.md), examples and embedded sources. Replacing an arbitrary subclass may require `BaseError` or delegation. Never automatically turn its identity-bearing state into data.
- Fresh consumers with provider source denied agree with cold source behavior, including membership, witness dispatch, hints, tracing, code lookup and private-case visibility. The matching release rebuilds the canonical Universe artifact through its owner. If any prerequisite fails, keep the last complete toolchain/image pair and hold removal.
