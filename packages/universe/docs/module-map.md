# Current Universe source map

This inventory reflects the live `packages/universe/src` tree. Module paths follow source paths: a `.telos` file names a module, while `.telos` inside a directory defines that package module. The declaration scan is lexical and limited to unindented top-level type-like declarations and values; it does not establish resolved semantic identity or runtime behavior.

Top-level type-like declarations: **512**. Top-level values: **111**.

| Module | Source file | Top-level type-like declarations | Top-level values |
|---|---|---|---|
| `universe` | `.telos` | — | — |
| `universe.attribute` | `attribute.telos` | Attribute | — |
| `universe.behavior` | `behavior.telos` | Behavior | — |
| `universe.bool` | `bool.telos` | Bool | — |
| `universe.callable` | `callable/.telos` | — | — |
| `universe.callable.closure` | `callable/closure.telos` | Closure | — |
| `universe.callable.family` | `callable/family.telos` | Family, MethodFamily, BoundMethodFamily | — |
| `universe.callable.function` | `callable/function.telos` | Function | — |
| `universe.callable.method` | `callable/method.telos` | Method, BoundMethod | — |
| `universe.char` | `char.telos` | Char | — |
| `universe.class` | `class.telos` | Class | — |
| `universe.collection` | `collection/.telos` | — | — |
| `universe.collection.array` | `collection/array.telos` | Array, ArrayIter | — |
| `universe.collection.bag` | `collection/bag.telos` | Bag, BagIter | — |
| `universe.collection.bijection` | `collection/bijection.telos` | Bijection, BijectionIter | — |
| `universe.collection.buffer` | `collection/buffer.telos` | Buffer, BufferIter | — |
| `universe.collection.bytes` | `collection/bytes.telos` | Bytes, BytesIter, OpenMode, Path, Resource, UnflushedError, ConcurrentOperationError, StreamProtocolError, WriteZeroError, BytesReader, BytesWriter, BufferedWriter, BufferedReader | — |
| `universe.collection.indexed_dict` | `collection/indexed_dict.telos` | IndexedDict, IndexedDictIter | — |
| `universe.collection.interval` | `collection/interval.telos` | Bound, Interval, LowerBound, UpperBound, IntervalView, IntervalPieces, IntervalRelation, AllenRelation | — |
| `universe.collection.list` | `collection/list.telos` | List, ListIter | — |
| `universe.collection.map` | `collection/map.telos` | Map, MapIter, MapKeysView, MapValuesView, Entry, MapEntriesView, MapKeysIter, MapValuesIter, MapEntriesIter | — |
| `universe.collection.mutable_bag` | `collection/mutable_bag.telos` | MutableBag, MutableBagIter, MutableBagEntriesView, MutableBagEntriesIter | — |
| `universe.collection.ordered_set` | `collection/ordered_set.telos` | OrderedSet, OrderedSetIter | — |
| `universe.collection.range` | `collection/range.telos` | Range, RangeIter | — |
| `universe.collection.range_map` | `collection/range_map.telos` | RangeMapNode, RangeMap, RangeMapIter | — |
| `universe.collection.set` | `collection/set.telos` | Set, SetIter | — |
| `universe.collection.slice` | `collection/slice.telos` | Slice, SliceIter | — |
| `universe.collection.vector` | `collection/vector.telos` | Vector, VectorIter | — |
| `universe.concurrency` | `concurrency/.telos` | — | — |
| `universe.concurrency.backoff` | `concurrency/backoff.telos` | Backoff | — |
| `universe.concurrency.completion_source` | `concurrency/completion_source.telos` | CompletionSource | — |
| `universe.concurrency.fiber` | `concurrency/fiber.telos` | System, Fiber, FutureSubscription, Future | — |
| `universe.crypto` | `crypto/.telos` | — | — |
| `universe.crypto.sha1` | `crypto/sha1.telos` | SHA1 | — |
| `universe.data` | `data.telos` | Data, SumData | — |
| `universe.diagnostic` | `diagnostic/.telos` | — | — |
| `universe.diagnostic.argument` | `diagnostic/argument.telos` | ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError | — |
| `universe.diagnostic.contracts` | `diagnostic/contracts.telos` | PreconditionError, PostconditionError, InvariantError | — |
| `universe.diagnostic.error` | `diagnostic/error.telos` | Error, MessageNotUnderstood, CannotYieldAcrossNativeFrame, UseAfterCloseError, UnwrapError, TimeoutError | — |
| `universe.diagnostic.indexing` | `diagnostic/indexing.telos` | — | — |
| `universe.diagnostic.iteration` | `diagnostic/iteration.telos` | ZipLengthMismatchError | — |
| `universe.diagnostic.tracer` | `diagnostic/tracer.telos` | Tracer | — |
| `universe.diagnostic.unimplemented` | `diagnostic/unimplemented.telos` | Unimplemented | — |
| `universe.diagnostic.unsupported` | `diagnostic/unsupported.telos` | Unsupported | unsupported |
| `universe.ellipsis` | `ellipsis.telos` | Ellipsis | ellipsis |
| `universe.features` | `features/.telos` | — | — |
| `universe.features.off_behavior` | `features/off_behavior.telos` | OffBehavior | — |
| `universe.float` | `float.telos` | Float | — |
| `universe.fs` | `fs/.telos` | — | — |
| `universe.functional` | `functional/.telos` | — | — |
| `universe.functional.algebra` | `functional/algebra.telos` | Semigroup, Monoid, Additive, Multiplicative, AllTrue, AnyTrue, First, Last, Dual, Endo | — |
| `universe.functional.arrow` | `functional/arrow.telos` | Profunctor, Arrow, ArrowContext | — |
| `universe.functional.chain` | `functional/chain.telos` | Chain, Partition, ChainIter, NonEmpty | — |
| `universe.functional.effects` | `functional/effects.telos` | Effects | — |
| `universe.functional.either` | `functional/either.telos` | Either | — |
| `universe.functional.fold` | `functional/fold.telos` | Fold, FoldFactory | — |
| `universe.functional.folds` | `functional/folds.telos` | Folds | — |
| `universe.functional.higher_kinded` | `functional/higher_kinded.telos` | Functor, Applicative, Monad, Identity, IdentityContext, OptionContext, ChainContext, NonEmptyContext | — |
| `universe.functional.journal` | `functional/journal.telos` | Journal | — |
| `universe.functional.lens` | `functional/lens.telos` | Lens | — |
| `universe.functional.optics` | `functional/optics.telos` | Iso, Optional, Prism | — |
| `universe.functional.reader` | `functional/reader.telos` | Reader | — |
| `universe.functional.reader_result` | `functional/reader_result.telos` | ReaderResult | — |
| `universe.functional.state` | `functional/state.telos` | StateStep, State | — |
| `universe.functional.state_result` | `functional/state_result.telos` | StateResult | — |
| `universe.functional.validation` | `functional/validation.telos` | Validation | — |
| `universe.functional.writer` | `functional/writer.telos` | Writer | — |
| `universe.int` | `int.telos` | Int | — |
| `universe.io` | `io/.telos` | — | — |
| `universe.iteration` | `iteration/.telos` | — | — |
| `universe.iteration.chain` | `iteration/chain.telos` | ChainIter | — |
| `universe.iteration.filter` | `iteration/filter.telos` | FilterIter, FilterMapIter | — |
| `universe.iteration.flatmap` | `iteration/flatmap.telos` | FlatMapIter | — |
| `universe.iteration.flatten` | `iteration/flatten.telos` | FlattenIter | — |
| `universe.iteration.indexed` | `iteration/indexed.telos` | IndexedIter | — |
| `universe.iteration.inspect` | `iteration/inspect.telos` | InspectIter | — |
| `universe.iteration.iter` | `iteration/iter.telos` | Iter | — |
| `universe.iteration.iterate` | `iteration/iterate.telos` | Iterate, IterSupport | — |
| `universe.iteration.map` | `iteration/map.telos` | MappedIter, MapWhileIter | — |
| `universe.iteration.skip` | `iteration/skip.telos` | SkipIter, SkipWhileIter | — |
| `universe.iteration.take` | `iteration/take.telos` | TakeIter, TakeWhileIter | — |
| `universe.iteration.zip` | `iteration/zip.telos` | StrictZipIter | — |
| `universe.json` | `json/.telos` | — | parse, stringify |
| `universe.math` | `math/.telos` | — | pi, tau, e, ln2, ln10, sqrt2, sqrt, cbrt, exp, exp2, expm1, ln, ln1p, log, log2, log10, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, acosh, atanh, hypot, degrees, radians, gcd, lcm, factorial, choose, fallingFactorial, risingFactorial, isqrt, sum, mean, meanOption, logAddExp, log1mexp, logSumExp |
| `universe.math.complex` | `math/complex.telos` | — | sqrt, exp, log, log1p, sin, cos, tan, asin, acos, atan, sinh, cosh, tanh, asinh, acosh, atanh, powInt, pow |
| `universe.math.errors` | `math/errors.telos` | NumericalRangeError, NumericalEvaluationError | — |
| `universe.math.float` | `math/float.telos` | — | sqrt, cbrt, exp, exp2, expm1, ln, ln1p, log, log2, log10, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, acosh, atanh, hypot, degrees, radians |
| `universe.math.integer` | `math/integer.telos` | IntegerMath | — |
| `universe.math.reduction` | `math/reduction.telos` | — | sum, mean, meanOption, logAddExp, log1mexp, logSumExp |
| `universe.message` | `message.telos` | Message | — |
| `universe.metaclass` | `metaclass.telos` | Metaclass | — |
| `universe.module` | `module.telos` | Module | — |
| `universe.net` | `net/.telos` | — | — |
| `universe.nil` | `nil.telos` | Nil | — |
| `universe.number` | `number.telos` | Number | — |
| `universe.object` | `object.telos` | Object | — |
| `universe.operators` | `operators.telos` | Add, RAdd, Sub, RSub, Mul, RMul, Div, RDiv, FloorDiv, RFloorDiv, Mod, RMod, Pow, RPow, BitAnd, RBitAnd, BitOr, RBitOr, BitXor, RBitXor, BitNot, Neg, Shl, RShl, Shr, RShr, Zero, One | — |
| `universe.option` | `option.telos` | Option | — |
| `universe.ordering` | `ordering.telos` | Ordering | — |
| `universe.pack` | `pack.telos` | Pack, PositionalPack, LabeledPack, CompletePack, PositionalPackView, LabeledPackView, PositionalTypePackView, LabeledTypePackView | — |
| `universe.package` | `package.telos` | Package | — |
| `universe.path` | `path/.telos` | — | — |
| `universe.process` | `process/.telos` | — | — |
| `universe.project` | `project.telos` | Project | — |
| `universe.random` | `random/.telos` | — | — |
| `universe.random.bernoulli` | `random/bernoulli.telos` | Bernoulli | — |
| `universe.random.distribution` | `random/distribution.telos` | Distribution | — |
| `universe.random.generator` | `random/generator.telos` | Generator | — |
| `universe.random.secure` | `random/secure.telos` | EntropyError, SecureRandom | — |
| `universe.random.uniform_int` | `random/uniform_int.telos` | UniformInt | — |
| `universe.random.xoshiro256pp` | `random/xoshiro256pp.telos` | Xoshiro256PlusPlus | WORD_MODULUS, WORD_MASK, GAMMA, MUL1, MUL2 |
| `universe.record` | `record.telos` | RecordFields, FieldKey, Record, EmptyRecord | — |
| `universe.reflect` | `reflect/.telos` | TypingContext, Typing, ReflectionCapability, GenericSignature, TypingResult, TypingKnown, TypingUnknown, TypingInvalid, TypingUnavailable, TypingCancelled, TypingBudgetExceeded, TypeRelationResult, RelationSatisfied, RelationRejected, RelationDynamicBoundary, RelationBlocked, RelationCancelled, RelationBudgetExceeded, MemberLookupResult, MemberFound, MemberMissing, MemberDynamicBoundary, MemberBlocked, MemberCancelled, MemberBudgetExceeded, CallableParameter, CallableDeclarationSignature, FieldSignature, TypeParameter, Variance, GenericConstraint, GeneratedTypeIdentity, TypeConstructor, DeclarationForm, TypeParameterDescriptor, GenericParameterDescriptor, ParameterIdentity, BoundDescriptor, RestKind, RestContractDescriptor, ParameterDescriptor, CallableSignature, RowTail, RecordFieldDescriptor, RecordRowDescriptor, TypeDescriptor, LaneTail, ParameterShape, DispatchRoute, RouteArmView, DynamicMethodView, TypeArgumentView, TypeDescriptorView, CallableSignatureView, SurfaceEntryView, RestSurfaceEntryView, RouteOriginView, CallableOriginDescriptor, CallKeyDescriptor, RouteArmDescriptor, RouteSetDescriptor, SurfaceEntry, RestSurfaceEntry, SurfaceResolution, SurfaceDescriptor, GenericInstantiationDescriptor, GenericInferenceDescriptor, RouteMismatchDescriptor, RouteMethodSelection, DynamicRouteResolution, DynamicMethod, DynamicRoute, MethodTable, Product, OrderedProduct, UnorderedProduct, Sum, ProductKind, ProductShape, OrderedTail, PositionalTail, LabeledTail, OrderedShape, Presence, FieldInfo, ProductField, FixedFields, UnorderedTail, UnorderedShape, FieldLookup, UnorderedShapeView, Variant, Variants, VariantNames, ProjectManifest, ProjectDependencyDeclaration, PackageInfo, PackageAuthor, PackageRequirement, PackageOrigin, ResolvedProjectDependency, ModuleDependency, DependencyPhase, DependencyReason, MetadataTarget, MetadataValue, MetadataField, ModuleMetadata, Export, ExportKind, ModuleIdentity, PackageIdentity, StableProjectIdentity, ProjectSessionToken, ProjectIdentity, Uri, UriSyntaxError | —
| `universe.reflect.context` | `reflect/context.telos` | TypingContext, Typing | —
| `universe.reflect.dependency_phase` | `reflect/dependency-phase.telos` | DependencyPhase | —
| `universe.reflect.dependency_reason` | `reflect/dependency-reason.telos` | DependencyReason | —
| `universe.reflect.dynamic_route` | `reflect/dynamic_route.telos` | DynamicRoute, MethodTable | —
| `universe.reflect.evidence` | `reflect/evidence.telos` | ReflectionCapability | —
| `universe.reflect.export` | `reflect/export.telos` | Export | —
| `universe.reflect.export_kind` | `reflect/export-kind.telos` | ExportKind | —
| `universe.reflect.generic_signature` | `reflect/generic-signature.telos` | GenericSignature | —
| `universe.reflect.metadata_target` | `reflect/metadata-target.telos` | MetadataTarget | —
| `universe.reflect.metadata_value` | `reflect/metadata-value.telos` | MetadataValue, MetadataField | —
| `universe.reflect.module_dependency` | `reflect/module-dependency.telos` | ModuleDependency | —
| `universe.reflect.module_identity` | `reflect/module-identity.telos` | ModuleIdentity | —
| `universe.reflect.module_metadata` | `reflect/module-metadata.telos` | ModuleMetadata | —
| `universe.reflect.package_author` | `reflect/package-author.telos` | PackageAuthor | —
| `universe.reflect.package_identity` | `reflect/package-identity.telos` | PackageIdentity | —
| `universe.reflect.package_info` | `reflect/package-info.telos` | PackageInfo | —
| `universe.reflect.package_requirement` | `reflect/package-requirement.telos` | PackageRequirement | —
| `universe.reflect.project_dependency_declaration` | `reflect/project-dependency-declaration.telos` | ProjectDependencyDeclaration | —
| `universe.reflect.project_identity` | `reflect/project-identity.telos` | StableProjectIdentity, ProjectSessionToken, ProjectIdentity | —
| `universe.reflect.project_manifest` | `reflect/project-manifest.telos` | ProjectManifest | —
| `universe.reflect.resolved_project_dependency` | `reflect/resolved-project-dependency.telos` | ResolvedProjectDependency | —
| `universe.reflect.result` | `reflect/result.telos` | TypingResult, TypingKnown, TypingUnknown, TypingInvalid, TypingUnavailable, TypingCancelled, TypingBudgetExceeded, TypeRelationResult, RelationSatisfied, RelationRejected, RelationDynamicBoundary, RelationBlocked, RelationCancelled, RelationBudgetExceeded, MemberLookupResult, MemberFound, MemberMissing, MemberDynamicBoundary, MemberBlocked, MemberCancelled, MemberBudgetExceeded | —
| `universe.reflect.routes` | `reflect/routes.telos` | LaneTail, ParameterShape, DispatchRoute, RouteArmView, DynamicMethodView, TypeArgumentView, TypeDescriptorView, CallableSignatureView, SurfaceEntryView, RestSurfaceEntryView, RouteOriginView, CallableOriginDescriptor, CallKeyDescriptor, RouteArmDescriptor, RouteSetDescriptor, SurfaceEntry, RestSurfaceEntry, SurfaceResolution, SurfaceDescriptor, GenericInstantiationDescriptor, GenericInferenceDescriptor, RouteMismatchDescriptor, RouteMethodSelection, DynamicRouteResolution, DynamicMethod | —
| `universe.reflect.signature` | `reflect/signature.telos` | CallableParameter, CallableDeclarationSignature, FieldSignature | —
| `universe.reflect.structural` | `reflect/structural.telos` | Product, OrderedProduct, UnorderedProduct, ProductKind, ProductShape, OrderedTail, PositionalTail, LabeledTail, OrderedShape, Presence, FieldInfo, ProductField, FixedFields, UnorderedTail, UnorderedShape, FieldLookup, UnorderedShapeView, Sum, Variant, Variants, VariantNames | —
| `universe.reflect.type_descriptor` | `reflect/type_descriptor.telos` | GeneratedTypeIdentity, TypeConstructor, DeclarationForm, TypeParameterDescriptor, GenericParameterDescriptor, ParameterIdentity, BoundDescriptor, RestKind, RestContractDescriptor, ParameterDescriptor, CallableSignature, RowTail, RecordFieldDescriptor, RecordRowDescriptor, TypeDescriptor | —
| `universe.reflect.type_parameter` | `reflect/type_parameter.telos` | TypeParameter, Variance, GenericConstraint | —
| `universe.reflect.uri` | `reflect/uri.telos` | Uri, UriSyntaxError | —
| `universe.regex` | `regex/.telos` | — | — |
| `universe.result` | `result.telos` | Result | — |
| `universe.selector` | `selector.telos` | Selector, SelectorPattern | — |
| `universe.string` | `string.telos` | String, StringChars, StringCharIter, StringByteSequence, StringByteIter, StringCodePointSequence, StringCodePointIter | — |
| `universe.string_index` | `string_index.telos` | StringIndex | — |
| `universe.symbol` | `symbol.telos` | Symbol | — |
| `universe.text` | `text/.telos` | — | — |
| `universe.text.builder` | `text/builder.telos` | StringBuilder | — |
| `universe.text.cursor` | `text/cursor.telos` | TextCursor | — |
| `universe.text.errors` | `text/errors.telos` | Utf8Error, IntParseError, FloatParseError, BoolParseError | — |
| `universe.text.line_map` | `text/line_map.telos` | SourceLocation, LineMap | — |
| `universe.text.lines` | `text/lines.telos` | — | — |
| `universe.text.patterns` | `text/patterns.telos` | TextPattern | — |
| `universe.text.split` | `text/split.telos` | — | — |
| `universe.text.substring` | `text/substring.telos` | Substring, SubstringChars, SubstringCharIter, SubstringBytes, SubstringByteIter, Split, SplitIter, SplitWhitespace, SplitWhitespaceIter, Lines, LinesIter | — |
| `universe.text.traits` | `text/traits.telos` | Text | — |
| `universe.text.writer` | `text/writer.telos` | TextWriter | — |
| `universe.time` | `time/.telos` | — | clock |
| `universe.time.calendar` | `time/calendar/.telos` | — | — |
| `universe.time.calendar.date` | `time/calendar/date.telos` | DateOverflow, Date | — |
| `universe.time.calendar.datetime` | `time/calendar/datetime.telos` | DateTime, LocalTimeDisambiguation, ZonedDateTime, LocalTimeResolution | — |
| `universe.time.calendar.month` | `time/calendar/month.telos` | Gregorian, Month | — |
| `universe.time.calendar.partial` | `time/calendar/partial.telos` | YearMonth, MonthDay | — |
| `universe.time.calendar.period` | `time/calendar/period.telos` | Period | — |
| `universe.time.calendar.time` | `time/calendar/time.telos` | Time | — |
| `universe.time.calendar.weekday` | `time/calendar/weekday.telos` | Weekday | — |
| `universe.time.clock` | `time/clock.telos` | Instant, Clock, SystemClock | — |
| `universe.time.duration` | `time/duration.telos` | Duration, Measurement | — |
| `universe.time.offset` | `time/offset.telos` | UtcOffset | — |
| `universe.time.resolution` | `time/resolution.telos` | — | — |
| `universe.time.testing` | `time/testing.telos` | ManualClock, ManualWallClock | — |
| `universe.time.timestamp` | `time/timestamp.telos` | WallClock, SystemWallClock, Timestamp | wallClock |
| `universe.time.timezone` | `time/timezone.telos` | TimeZone | — |
| `universe.time.zone_transition` | `time/zone_transition.telos` | ZoneTransition | — |
| `universe.time.zoned` | `time/zoned.telos` | — | — |
| `universe.traits` | `traits.telos` | Eq, Hash, KeyEq, PartialOrd, Ord, Enum, Collect | — |
| `universe.tuple` | `tuple.telos` | TypePack, LabeledTypePack, CompleteTypePack, Tuple, TupleIter, TupleZipIter, TupleZipView | — |
| `universe.type` | `type/.telos` | Kind, Parameter, BinderMode, BoundType, Boundary, TypeForm, AnyForm, Type, SubtypeOf, Testable, TypeTest, Meta, Any, Never, TypeShape, Argument, CallableShape, CallableParameterShape, CallableRestMode, CallableRestContract, DeclarationRef, CallShape, Responds, Understands, Accepts, Applies, CallKey, Call, RouteArm, Intercepted, Rekey, Proceed, Intercept, Transform, Invocation | Dynamic |
| `universe.type.boundary` | `type/boundary.telos` | Boundary | Dynamic |
| `universe.type.dispatch` | `type/dispatch.telos` | CallShape, Responds, Understands, Accepts, Applies, CallKey, Call, RouteArm, Intercepted, Rekey, Proceed, Intercept, Transform, Invocation | — |
| `universe.type.domain` | `type/domain.telos` | Kind, Parameter, BinderMode, BoundType | — |
| `universe.type.identity` | `type/identity.telos` | DeclarationRef | — |
| `universe.type.shape` | `type/shape.telos` | TypeShape, Argument, CallableShape, CallableParameterShape, CallableRestMode, CallableRestContract | — |
| `universe.type.type` | `type/type.telos` | TypeForm, AnyForm, Type, SubtypeOf, Testable, TypeTest, Meta, Any, Never | — |
| `universe.unit` | `unit.telos` | Unit | — |
| `universe.value` | `value.telos` | Value | — |

## Authored interface and import statements

These are the top-level `import`, `from`, `export`, and `expose` statements found in the source. Import paths are shown as authored; the dependency graph resolves their module targets.

| Module | Direct source statements |
|---|---|
| `universe` | `expose .any`; `expose .object`; `expose .value`; `expose .data`; `expose .behavior`; `expose .class`; `expose .metaclass`; `expose .ellipsis`; `expose .ordering`; `expose .traits`; `expose .bool`; `expose .char`; `expose .float`; `expose .int`; `expose .nil`; `expose .number`; `expose .string`; `expose .string_index`; `expose .symbol`; `expose .unit`; `expose .selector`; `expose .project`; `expose .module`; `expose .package`; `expose .system`; `expose .message`; `expose .attribute`; `expose .result`; `expose .callable`; `expose .option`; `expose .functional`; `expose .time`; `expose .concurrency`; `expose .diagnostic`; `expose .feature`; `expose .collection`; `expose .iteration`; `expose .unsupported`; `expose .tuple`; `expose .pack`; `expose .record`; `expose .reflect`; `expose .io`; `expose .fs`; `expose .path`; `expose .text`; `expose .regex`; `expose .json`; `expose .math`; `expose .numeric`; `expose .operators`; `expose .random`; `expose .crypto`; `expose .process`; `expose .net`; `expose .type`; `export Attribute from .attribute`; `export Behavior from .behavior`; `export Bool from .bool`; `export ( Function, Closure, Method, BoundMethod, Family, MethodFamily, BoundMethodFamily ) from .callable`; `export Char from .char`; `export Class from .class`; `export ( Array, Bag, BagIter, Bijection, BijectionIter, Buffer, Bytes, IndexedDict, Bound, LowerBound, UpperBound, Interval, IntervalView, IntervalPieces, IntervalRelation, AllenRelation, List, Map, MutableBag, OrderedSet, Range, RangeMap, RangeMapIter, Set, Slice, Vector ) from .collection`; `export ( Backoff, CompletionSource, System, Fiber, Future, FutureSubscription ) from .concurrency`; `export SHA1 from .crypto`; `export ( Data, SumData ) from .data`; `export ( ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError ) from .diagnostic`; `export ( Ellipsis, ellipsis ) from .ellipsis`; `export OffBehavior from .feature`; `export Float from .float`; `export ( State, StateStep, Reader, Validation, Lens, Chain, NonEmpty, Partition, Semigroup, Monoid, Additive, Multiplicative, AllTrue, AnyTrue, First, Last, Dual, Endo, Writer, Journal, StateResult, ReaderResult, Functor, Applicative, Monad, Identity, IdentityContext, OptionContext, ChainContext, NonEmptyContext, Effects, Folds, Fold, FoldFactory, Iso, Optional, Prism, Either, Arrow, ArrowContext, Profunctor ) from .functional`; `export Int from .int`; `export ( Iter, Iterate, MappedIter, FilterIter, FilterMapIter, FlatMapIter, FlattenIter, ChainIter, SkipIter, SkipWhileIter, TakeIter, TakeWhileIter, MapWhileIter, InspectIter, StrictZipIter, IndexedIter ) from .iteration`; `export ( parse, stringify ) from .json`; `export ( pi, tau, e, ln2, ln10, sqrt2, sum, NumericalRangeError, NumericalEvaluationError ) from .math`; `export sqrt(_) from .math`; `export cbrt(_) from .math`; `export exp(_) from .math`; `export exp2(_) from .math`; `export expm1(_) from .math`; `export ln(_) from .math`; `export ln1p(_) from .math`; `export log(_, base) from .math`; `export log2(_) from .math`; `export log10(_) from .math`; `export sin(_) from .math`; `export cos(_) from .math`; `export tan(_) from .math`; `export asin(_) from .math`; `export acos(_) from .math`; `export atan(_) from .math`; `export atan2(_, _) from .math`; `export sinh(_) from .math`; `export cosh(_) from .math`; `export tanh(_) from .math`; `export asinh(_) from .math`; `export acosh(_) from .math`; `export atanh(_) from .math`; `export hypot(_, _) from .math`; `export degrees(_) from .math`; `export radians(_) from .math`; `export gcd(_, _) from .math`; `export lcm(_, _) from .math`; `export factorial(_) from .math`; `export choose(_, _) from .math`; `export fallingFactorial(_, _) from .math`; `export risingFactorial(_, _) from .math`; `export isqrt(_) from .math`; `export (RuntimeMessage, Message) from .message`; `export Metaclass from .metaclass`; `export Module from .module`; `export Number from .number`; `export ( Rational, Complex, ComplexDivision, Quaternion, I, J, K, Basis, i, j, k, Neg, Zero, One, RealizeBasis, EmbedReal ) from .numeric`; `export Object from .object`; `export (Add, Sub, Mul, Pow) from .operators`; `export Option from .option`; `export Ordering from .ordering`; `export ( PositionalPackView, LabeledPackView, PositionalTypePackView, LabeledTypePackView, Pack, PositionalPack, LabeledPack, CompletePack ) from .pack`; `export Package from .package`; `export Project from .project`; `export ( Generator, Xoshiro256PlusPlus, Distribution, UniformInt, Bernoulli, SecureRandom, EntropyError ) from .random`; `export ( FieldKey, RecordFields, Record, EmptyRecord ) from .record`; `export ( ProjectManifest, ProjectDependencyDeclaration, PackageInfo, PackageAuthor, PackageRequirement, PackageOrigin, ResolvedProjectDependency, ModuleDependency, DependencyPhase, DependencyReason, Export, ExportKind, ModuleIdentity, PackageIdentity, ProjectIdentity, Uri, Product, OrderedProduct, UnorderedProduct, Sum, ProductKind, ProductShape, OrderedTail, PositionalTail, LabeledTail, OrderedShape, Presence, FieldInfo, ProductField, FixedFields, UnorderedTail, UnorderedShape, FieldLookup, UnorderedShapeView, Variant, Variants, VariantNames ) from .reflect`; `export ( TypingContext, Typing, ReflectionCapability, GenericSignature, TypingResult, TypingKnown, TypingUnknown, TypingInvalid, TypingUnavailable, TypingCancelled, TypingBudgetExceeded, TypeRelationResult, RelationSatisfied, RelationRejected, RelationDynamicBoundary, RelationBlocked, RelationCancelled, RelationBudgetExceeded, MemberLookupResult, MemberFound, MemberMissing, MemberDynamicBoundary, MemberBlocked, MemberCancelled, MemberBudgetExceeded, CallableSignature, CallableParameter, FieldSignature, TypeParameter, Variance, GenericConstraint ) from .reflect`; `export Result from .result`; `export ( Selector, SelectorPattern ) from .selector`; `export ( StringChars, StringCharIter, StringByteSequence, StringByteIter, StringCodePointSequence, StringCodePointIter ) from .string`; `export StringIndex from .string_index`; `export Symbol from .symbol`; `export ( Substring, SubstringChars, SubstringCharIter, SubstringBytes, SubstringByteIter, Text, TextPattern, Split, SplitIter, SplitWhitespace, SplitWhitespaceIter, Lines, LinesIter, TextWriter, StringBuilder, TextCursor, SourceLocation, LineMap, Utf8Error, IntParseError, FloatParseError, BoolParseError ) from .text`; `export ( Clock, Instant, SystemClock, Duration, Measurement, Timestamp, WallClock, SystemWallClock, UtcOffset, TimeZone, ZoneTransition, ZonedDateTime, LocalTimeDisambiguation, LocalTimeResolution, Month, Weekday, Period, Date, DateOverflow, Time, DateTime, YearMonth, MonthDay, clock, wallClock ) from .time`; `export ( Eq, Hash, KeyEq, PartialOrd, Ord, Enum, Collect ) from .traits`; `export ( CompleteTypePack, Tuple ) from .tuple`; `export ( Kind, Parameter, BinderMode, BoundType, TypeForm, AnyForm, Type, SubtypeOf, Testable, TypeTest, Meta, Any, Never, Boundary, Dynamic, TypeShape, Argument, CallableShape, CallableParameterShape, CallableRestMode, CallableRestContract, DeclarationRef ) from .type`; `export Unit from .unit`; `export Value from .value` |
| `universe.attribute` | `export Attribute` |
| `universe.behavior` | `export Behavior` |
| `universe.bool` | `from universe.text.errors import BoolParseError`; `export Bool` |
| `universe.callable` | `expose .function`; `expose .closure`; `expose .method`; `expose .family`; `export Function from .function`; `export Closure from .closure`; `export (Method, BoundMethod) from .method`; `export (Family, MethodFamily, BoundMethodFamily) from .family` |
| `universe.callable.closure` | `export Closure` |
| `universe.callable.family` | `from .method import Method`; `export Family, MethodFamily, BoundMethodFamily` |
| `universe.callable.function` | `export Function` |
| `universe.callable.method` | `from ..behavior import Behavior`; `export Method, BoundMethod` |
| `universe.char` | `from universe.value import Value`; `from universe.text.substring import Substring`; `export Char` |
| `universe.class` | `from .behavior import Behavior`; `export Class` |
| `universe.collection` | `expose .list`; `expose .array`; `expose .vector`; `expose .slice`; `expose .buffer`; `expose .map`; `expose .set`; `expose .mutable_bag`; `expose .indexed_dict`; `expose .ordered_set`; `expose .bag`; `expose .bijection`; `expose .range`; `expose .bytes`; `expose .interval`; `expose .range_map`; `export Array from .array`; `export (Bag, BagIter) from .bag`; `export (Bijection, BijectionIter) from .bijection`; `export Buffer from .buffer`; `export Bytes from .bytes`; `export IndexedDict from .indexed_dict`; `export (Bound, LowerBound, UpperBound, Interval, IntervalView, IntervalPieces, IntervalRelation, AllenRelation) from .interval`; `export List from .list`; `export Map from .map`; `export MutableBag from .mutable_bag`; `export OrderedSet from .ordered_set`; `export Range from .range`; `export (RangeMap, RangeMapIter) from .range_map`; `export Set from .set`; `export Slice from .slice`; `export Vector from .vector` |
| `universe.collection.array` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import IndexError`; `export Array` |
| `universe.collection.bag` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `export Bag, BagIter` |
| `universe.collection.bijection` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `export Bijection, BijectionIter` |
| `universe.collection.buffer` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `export Buffer` |
| `universe.collection.bytes` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.concurrency.fiber import Future`; `from universe.diagnostic.argument import ArgumentError, IndexError`; `from universe.diagnostic.error import UseAfterCloseError`; `export Bytes` |
| `universe.collection.indexed_dict` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import IndexError, KeyError`; `export IndexedDict` |
| `universe.collection.interval` | `export Bound, LowerBound, UpperBound, Interval, IntervalView, IntervalPieces, IntervalRelation, AllenRelation` |
| `universe.collection.list` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import ArgumentError, IndexError, SliceError`; `from universe.text.builder import StringBuilder`; `export List` |
| `universe.collection.map` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import ArgumentError, KeyError`; `export Map` |
| `universe.collection.mutable_bag` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `export MutableBag` |
| `universe.collection.ordered_set` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import ArgumentError, IndexError`; `export OrderedSet` |
| `universe.collection.range` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate, TakeIter`; `from universe.diagnostic.argument import ArgumentError, SliceError`; `export Range` |
| `universe.collection.range_map` | `from universe.collection.interval import Bound, Interval`; `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `export RangeMap, RangeMapIter` |
| `universe.collection.set` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `export Set` |
| `universe.collection.slice` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `export Slice` |
| `universe.collection.vector` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import IndexError`; `export Vector` |
| `universe.concurrency` | `expose .fiber`; `expose .backoff`; `expose .completion_source`; `export Backoff from .backoff`; `export CompletionSource from .completion_source`; `export (System, Fiber, Future, FutureSubscription) from .fiber` |
| `universe.concurrency.backoff` | `from universe.diagnostic.argument import ArgumentError`; `from universe.time.duration import Duration`; `export Backoff` |
| `universe.concurrency.completion_source` | `from .fiber import Future`; `from universe.result import Result`; `export CompletionSource` |
| `universe.concurrency.fiber` | `from universe.diagnostic.argument import ArgumentError`; `from universe.diagnostic.error import TimeoutError`; `export System, Fiber, Future, FutureSubscription` |
| `universe.crypto` | `expose .sha1`; `from .sha1 import SHA1`; `export SHA1` |
| `universe.crypto.sha1` | `from universe.collection.bytes import Bytes`; `from universe.diagnostic.argument import ArgumentError`; `export SHA1` |
| `universe.data` | `from universe.value import Value`; `export Data, SumData` |
| `universe.diagnostic` | `expose .error`; `expose .argument`; `expose .iteration`; `expose .indexing`; `expose .contracts`; `expose .unsupported`; `expose .unimplemented`; `expose .tracer`; `from .argument import ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError`; `export ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError` |
| `universe.diagnostic.argument` | `export ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError` |
| `universe.diagnostic.contracts` | — |
| `universe.diagnostic.error` | `export MessageNotUnderstood, UnwrapError, TimeoutError, UseAfterCloseError` |
| `universe.diagnostic.indexing` | — |
| `universe.diagnostic.iteration` | `export ZipLengthMismatchError` |
| `universe.diagnostic.tracer` | `export Tracer` |
| `universe.diagnostic.unimplemented` | — |
| `universe.diagnostic.unsupported` | `export unsupported` |
| `universe.ellipsis` | `export Ellipsis, ellipsis` |
| `universe.features` | `expose .off_behavior`; `export OffBehavior from .off_behavior` |
| `universe.features.off_behavior` | `from universe.option import Option`; `export OffBehavior` |
| `universe.float` | `from .number import Number`; `from universe.text.errors import FloatParseError`; `export Float` |
| `universe.fs` | — |
| `universe.functional` | `expose .state`; `expose .reader`; `expose .validation`; `expose .lens`; `expose .chain`; `expose .algebra`; `expose .writer`; `expose .journal`; `expose .state_result`; `expose .reader_result`; `expose .higher_kinded`; `expose .effects`; `expose .folds`; `expose .fold`; `expose .optics`; `expose .either`; `expose .arrow`; `from .state import State, StateStep`; `from .reader import Reader`; `from .validation import Validation`; `from .lens import Lens`; `from .chain import Chain, ChainIter, NonEmpty, Partition`; `from .algebra import Semigroup, Monoid, Additive, Multiplicative, AllTrue, AnyTrue, First, Last, Dual, Endo`; `from .writer import Writer`; `from .journal import Journal`; `from .state_result import StateResult`; `from .reader_result import ReaderResult`; `from .higher_kinded import Functor, Applicative, Monad, Identity, IdentityContext, OptionContext, ChainContext, NonEmptyContext`; `from .effects import Effects`; `from .folds import Folds`; `from .fold import Fold, FoldFactory`; `from .optics import Iso, Optional, Prism`; `from .either import Either`; `from .arrow import Arrow, ArrowContext, Profunctor`; `export State, StateStep`; `export Reader`; `export Validation`; `export Lens`; `export Chain, ChainIter, NonEmpty, Partition`; `export Semigroup, Monoid, Additive, Multiplicative, AllTrue, AnyTrue, First, Last, Dual, Endo`; `export Writer`; `export Journal`; `export StateResult`; `export ReaderResult`; `export Functor, Applicative, Monad, Identity, IdentityContext, OptionContext, ChainContext, NonEmptyContext`; `export Effects`; `export Folds`; `export Fold, FoldFactory`; `export Iso, Optional, Prism`; `export Either`; `export Arrow, ArrowContext, Profunctor` |
| `universe.functional.algebra` | `from .chain import Chain, NonEmpty`; `from universe.operators import Add, Mul, Zero, One`; `export Semigroup, Monoid, Additive, Multiplicative, AllTrue, AnyTrue, First, Last, Dual, Endo` |
| `universe.functional.arrow` | `from .either import Either`; `export Arrow, ArrowContext, Profunctor` |
| `universe.functional.chain` | `from universe.iteration import Iter, Iterate`; `export Chain, ChainIter, NonEmpty, Partition` |
| `universe.functional.effects` | `from .higher_kinded import Functor, Applicative, Monad`; `from .chain import Chain`; `from universe.iteration import Iterate`; `export Effects` |
| `universe.functional.either` | `export Either` |
| `universe.functional.fold` | `from .chain import Chain`; `from universe.iteration import Iterate`; `from universe.operators import Add, Zero`; `export Fold, FoldFactory` |
| `universe.functional.folds` | `from .algebra import Semigroup, Monoid`; `from .chain import Chain, NonEmpty`; `from .validation import Validation`; `from universe.iteration import Iterate`; `export Folds` |
| `universe.functional.higher_kinded` | `from .chain import Chain, NonEmpty`; `export Functor, Applicative, Monad, Identity, IdentityContext, OptionContext, ChainContext, NonEmptyContext` |
| `universe.functional.journal` | `from .chain import Chain`; `from .algebra import Semigroup`; `export Journal` |
| `universe.functional.lens` | `export Lens` |
| `universe.functional.optics` | `from .lens import Lens`; `from universe.reflect.structural import Product`; `export Iso, Optional, Prism` |
| `universe.functional.reader` | `export Reader` |
| `universe.functional.reader_result` | `from .reader import Reader`; `export ReaderResult` |
| `universe.functional.state` | `from .lens import Lens`; `export State, StateStep` |
| `universe.functional.state_result` | `from .state import State, StateStep`; `from .lens import Lens`; `export StateResult` |
| `universe.functional.validation` | `from .algebra import Semigroup`; `export Validation` |
| `universe.functional.writer` | `from .algebra import Semigroup, Monoid`; `export Writer` |
| `universe.int` | `from .number import Number`; `from universe.text.errors import IntParseError`; `export Int` |
| `universe.io` | — |
| `universe.iteration` | `export Iter from .iter`; `export Iterate from .iterate`; `export (MappedIter, MapWhileIter) from .map`; `export (FilterIter, FilterMapIter) from .filter`; `export (FlatMapIter, FlattenIter) from .flatten`; `export ChainIter from .chain`; `export (SkipIter, SkipWhileIter) from .skip`; `export (TakeIter, TakeWhileIter) from .take`; `export StrictZipIter from .zip`; `export IndexedIter from .indexed`; `export InspectIter from .inspect` |
| `universe.iteration.chain` | — |
| `universe.iteration.filter` | — |
| `universe.iteration.flatmap` | — |
| `universe.iteration.flatten` | — |
| `universe.iteration.indexed` | — |
| `universe.iteration.inspect` | — |
| `universe.iteration.iter` | — |
| `universe.iteration.iterate` | `from universe.text.builder import StringBuilder`; `from universe.diagnostic.argument import ArgumentError` |
| `universe.iteration.map` | — |
| `universe.iteration.skip` | `from universe.diagnostic.argument import ArgumentError` |
| `universe.iteration.take` | `from universe.diagnostic.argument import ArgumentError` |
| `universe.iteration.zip` | `from universe.diagnostic.iteration import ZipLengthMismatchError` |
| `universe.json` | `export parse`; `export stringify` |
| `universe.math` | `expose .complex`; `export ( NumericalRangeError, NumericalEvaluationError ) from .errors`; `export sqrt(_) from .float`; `export cbrt(_) from .float`; `export exp(_) from .float`; `export exp2(_) from .float`; `export expm1(_) from .float`; `export ln(_) from .float`; `export ln1p(_) from .float`; `export log(_, base) from .float`; `export log2(_) from .float`; `export log10(_) from .float`; `export sin(_) from .float`; `export cos(_) from .float`; `export tan(_) from .float`; `export asin(_) from .float`; `export acos(_) from .float`; `export atan(_) from .float`; `export atan2(_, _) from .float`; `export sinh(_) from .float`; `export cosh(_) from .float`; `export tanh(_) from .float`; `export asinh(_) from .float`; `export acosh(_) from .float`; `export atanh(_) from .float`; `export hypot(_, _) from .float`; `export degrees(_) from .float`; `export radians(_) from .float`; `export gcd(_, _) from .integer`; `export lcm(_, _) from .integer`; `export factorial(_) from .integer`; `export choose(_, _) from .integer`; `export fallingFactorial(_, _) from .integer`; `export risingFactorial(_, _) from .integer`; `export isqrt(_) from .integer`; `export sum(_) from .reduction`; `export mean(_) from .reduction`; `export meanOption(_) from .reduction`; `export logAddExp(_, _) from .reduction`; `export log1mexp(_) from .reduction`; `export logSumExp(_) from .reduction`; `export const pi: Float = 3.141592653589793`; `export const tau: Float = 6.283185307179586`; `export const e: Float = 2.718281828459045`; `export const ln2: Float = 0.6931471805599453`; `export const ln10: Float = 2.302585092994046`; `export const sqrt2: Float = 1.4142135623730951` |
| `universe.math.complex` | `from ...numeric.complex import Complex`; `from ...numeric.float_complex import FloatComplex as H`; `from .float import ( sqrt(_) as floatSqrt, hypot(_, _) as floatHypot, atan2(_, _) as floatAtan2, ln(_) as floatLn, ln1p(_) as floatLn1p, exp(_) as floatExp, cos(_) as floatCos, sin(_) as floatSin, cosh(_) as floatCosh, sinh(_) as floatSinh, tanh(_) as floatTanh, tan(_) as floatTan, asinh(_) as floatAsinh )`; `export fn powInt(_ z: Complex<Float>, _ exponent: Int) -> Complex<Float> = z ** exponent`; `export fn pow(_ z: Complex<Float>, _ exponent: Complex<Float>) -> Complex<Float> {`; `export fn sqrt(_ z: Complex<Float>) -> Complex<Float> {`; `export fn log(_ z: Complex<Float>) -> Complex<Float> {`; `export fn log1p(_ z: Complex<Float>) -> Complex<Float> {`; `export fn exp(_ z: Complex<Float>) -> Complex<Float> {`; `export fn cosh(_ z: Complex<Float>) -> Complex<Float> {`; `export fn sinh(_ z: Complex<Float>) -> Complex<Float> {`; `export fn tanh(_ z: Complex<Float>) -> Complex<Float> {`; `export fn cos(_ z: Complex<Float>) -> Complex<Float> = cosh(Complex<Float>(-z.imag, z.real))`; `export fn sin(_ z: Complex<Float>) -> Complex<Float> {`; `export fn tan(_ z: Complex<Float>) -> Complex<Float> {`; `export fn acos(_ z: Complex<Float>) -> Complex<Float> {`; `export fn acosh(_ z: Complex<Float>) -> Complex<Float> {`; `export fn asinh(_ z: Complex<Float>) -> Complex<Float> {`; `export fn atanh(_ z: Complex<Float>) -> Complex<Float> {`; `export fn asin(_ z: Complex<Float>) -> Complex<Float> {`; `export fn atan(_ z: Complex<Float>) -> Complex<Float> {` |
| `universe.math.errors` | `export class NumericalRangeError is Error {}`; `export class NumericalEvaluationError is Error {}` |
| `universe.math.float` | `export native fn sqrt(_ value: Float) -> Float`; `export native fn cbrt(_ value: Float) -> Float`; `export native fn exp(_ value: Float) -> Float`; `export native fn exp2(_ value: Float) -> Float`; `export native fn expm1(_ value: Float) -> Float`; `export native fn ln(_ value: Float) -> Float`; `export native fn ln1p(_ value: Float) -> Float`; `export native fn log(_ value: Float, base: Float) -> Float`; `export native fn log2(_ value: Float) -> Float`; `export native fn log10(_ value: Float) -> Float`; `export native fn sin(_ value: Float) -> Float`; `export native fn cos(_ value: Float) -> Float`; `export native fn tan(_ value: Float) -> Float`; `export native fn asin(_ value: Float) -> Float`; `export native fn acos(_ value: Float) -> Float`; `export native fn atan(_ value: Float) -> Float`; `export native fn atan2(_ y: Float, _ x: Float) -> Float`; `export native fn sinh(_ value: Float) -> Float`; `export native fn cosh(_ value: Float) -> Float`; `export native fn tanh(_ value: Float) -> Float`; `export native fn asinh(_ value: Float) -> Float`; `export native fn acosh(_ value: Float) -> Float`; `export native fn atanh(_ value: Float) -> Float`; `export native fn hypot(_ x: Float, _ y: Float) -> Float`; `export fn degrees(_ value: Float) -> Float {`; `export fn radians(_ value: Float) -> Float {` |
| `universe.math.integer` | `from universe.diagnostic.argument import ArgumentError`; `export fn gcd(_ a: Int, _ b: Int) -> Int {`; `export fn lcm(_ a: Int, _ b: Int) -> Int {`; `export fn factorial(_ n: Int) -> Int {`; `export fn choose(_ n: Int, _ k: Int) -> Int {`; `export fn fallingFactorial(_ n: Int, _ k: Int) -> Int {`; `export fn risingFactorial(_ n: Int, _ k: Int) -> Int {`; `export fn isqrt(_ n: Int) -> Int {` |
| `universe.math.reduction` | `from .float import exp(_), expm1(_), ln(_), ln1p(_)`; `from .errors import NumericalRangeError`; `from universe.iteration import Iterate`; `from universe.diagnostic.argument import ArgumentError`; `export fn sum<I>(_ values: I) -> Float`; `export fn mean<I>(_ values: I) -> Float`; `export fn meanOption<I>(_ values: I) -> Option<Float>`; `export fn logAddExp(_ a: Float, _ b: Float) -> Float {`; `export fn log1mexp(_ x: Float) -> Float {`; `export fn logSumExp<I>(_ values: I) -> Float` |
| `universe.message` | `export Message` |
| `universe.metaclass` | `from .behavior import Behavior`; `export Metaclass` |
| `universe.module` | `from .message import Message`; `from .reflection.package_info import PackageInfo`; `from .reflection.uri import Uri`; `from .reflection.module_identity import ModuleIdentity`; `from .reflection.module_dependency import ModuleDependency`; `from .reflection.export_table import ExportTable`; `from .package import Package`; `export Module` |
| `universe.net` | — |
| `universe.nil` | `from universe.value import Value` |
| `universe.number` | `from universe.value import Value`; `export Number` |
| `universe.numeric` | `expose .algebra`; `expose .complex`; `expose .quaternion`; `expose .rational`; `expose .float_complex`; `from universe.operators import Add, Sub, Mul, Neg, Pow, Zero, One`; `from .algebra import I, J, K, Basis, i, j, k, RealizeBasis, EmbedReal`; `from .complex import Complex, ComplexDivision`; `from .quaternion import Quaternion`; `from .rational import Rational`; `export Rational, Complex, ComplexDivision, Quaternion, I, J, K, Basis, i, j, k, Add, Sub, Mul, Neg, Pow, Zero, One, RealizeBasis, EmbedReal` |
| `universe.numeric.algebra` | `export I, J, K, Basis, i, j, k, EmbedReal, RealizeBasis` |
| `universe.numeric.complex` | `from universe.operators import Add, RAdd, Sub, RSub, Mul, RMul, Div, RDiv, Pow, Neg, Zero, One`; `from .algebra import Basis, I, RealizeBasis, EmbedReal`; `from .rational import Rational`; `from .float_complex import FloatComplex as FC`; `from ..math.float import hypot(_, _), atan2(_, _)`; `from universe.diagnostic.argument import ArgumentError`; `export Complex, ComplexDivision` |
| `universe.numeric.float_complex` | `from ..math.float import cos(_), sin(_)`; `export FloatComplex` |
| `universe.numeric.quaternion` | `from universe.operators import Add, RAdd, Sub, RSub, Mul, RMul, Neg, Zero, One`; `from .algebra import Basis, I, J, K, RealizeBasis, EmbedReal`; `from .complex import Complex`; `export Quaternion` |
| `universe.numeric.rational` | `from universe.operators import Add, RAdd, Sub, RSub, Mul, RMul, Div, RDiv, Pow, Neg, Zero, One`; `from ..math.integer import gcd(_, _)`; `from universe.diagnostic.argument import ArgumentError`; `export Rational` |
| `universe.object` | `from universe.any import Any`; `export Object` |
| `universe.operators` | `export Add, RAdd, Sub, RSub, Mul, RMul, Div, RDiv, FloorDiv, RFloorDiv, Mod, RMod, Pow, RPow, BitAnd, RBitAnd, BitOr, RBitOr, BitXor, RBitXor, BitNot, Neg, Shl, RShl, Shr, RShr, Zero, One` |
| `universe.option` | `from universe.diagnostic.argument import ArgumentError`; `export Option` |
| `universe.ordering` | `export Ordering` |
| `universe.pack` | `from universe.tuple import CompleteTypePack`; `export PositionalPackView`; `export LabeledPackView`; `export PositionalTypePackView`; `export LabeledTypePackView`; `export Pack, PositionalPack, LabeledPack, CompletePack` |
| `universe.package` | `from .module import Module`; `from .reflect.package_info import PackageInfo`; `export Package` |
| `universe.path` | — |
| `universe.process` | — |
| `universe.project` | `from .reflect.project_manifest import ProjectManifest`; `from .package import Package`; `from .reflect.module_identity import ModuleIdentity`; `from .reflect.project_identity import ProjectIdentity`; `from .reflect.resolved_project_dependency import ResolvedProjectDependency`; `export Project` |
| `universe.random` | `from .generator import Generator`; `from .xoshiro256pp import Xoshiro256PlusPlus`; `from .distribution import Distribution`; `from .uniform_int import UniformInt`; `from .bernoulli import Bernoulli`; `from .secure import SecureRandom, EntropyError`; `export Generator, Xoshiro256PlusPlus, Distribution, UniformInt, Bernoulli, SecureRandom, EntropyError` |
| `universe.random.bernoulli` | `from .generator import Generator`; `from .distribution import Distribution`; `from universe.diagnostic.argument import ArgumentError`; `export Bernoulli` |
| `universe.random.distribution` | `from .generator import Generator`; `export Distribution` |
| `universe.random.generator` | `from universe.diagnostic.argument import ArgumentError`; `export Generator` |
| `universe.random.secure` | `from universe.diagnostic.argument import ArgumentError`; `export SecureRandom, EntropyError` |
| `universe.random.uniform_int` | `from .generator import Generator`; `from .distribution import Distribution`; `from universe.diagnostic.argument import ArgumentError`; `export UniformInt` |
| `universe.random.xoshiro256pp` | `from .generator import Generator`; `from universe.diagnostic.argument import ArgumentError`; `export Xoshiro256PlusPlus` |
| `universe.record` | `export FieldKey`; `export RecordFields`; `export Record`; `export EmptyRecord` |
| `universe.reflect` | `expose .context`; `expose .evidence`; `expose .generic_signature`; `expose .result`; `expose .signature`; `expose .type_parameter`; `expose .type_descriptor`; `expose .routes`; `expose .dynamic_route`; `expose .structural`; `expose .project_manifest`; `expose .project_dependency_declaration`; `expose .package_info`; `expose .package_author`; `expose .package_requirement`; `expose .resolved_project_dependency`; `expose .module_dependency`; `expose .dependency_phase`; `expose .dependency_reason`; `expose .metadata_target`; `expose .metadata_value`; `expose .module_metadata`; `expose .export`; `expose .export_kind`; `expose .module_identity`; `expose .package_identity`; `expose .project_identity`; `expose .uri`; `export (TypingContext, Typing) from .context`; `export ReflectionCapability from .evidence`; `export GenericSignature from .generic_signature`; `export ( TypingResult, TypingKnown, TypingUnknown, TypingInvalid, TypingUnavailable, TypingCancelled, TypingBudgetExceeded, TypeRelationResult, RelationSatisfied, RelationRejected, RelationDynamicBoundary, RelationBlocked, RelationCancelled, RelationBudgetExceeded, MemberLookupResult, MemberFound, MemberMissing, MemberDynamicBoundary, MemberBlocked, MemberCancelled, MemberBudgetExceeded ) from .result`; `export (CallableParameter, CallableDeclarationSignature, FieldSignature) from .signature`; `export (TypeParameter, Variance, GenericConstraint) from .type_parameter`; `export ( GeneratedTypeIdentity, TypeConstructor, DeclarationForm, TypeParameterDescriptor, GenericParameterDescriptor, ParameterIdentity, BoundDescriptor, RestKind, RestContractDescriptor, CallableSignature, RowTail, RecordFieldDescriptor, RecordRowDescriptor, TypeDescriptor ) from .type_descriptor`; `export ( LaneTail, ParameterShape, DispatchRoute, RouteArmView, DynamicMethodView, TypeArgumentView, TypeDescriptorView, CallableSignatureView, SurfaceEntryView, RestSurfaceEntryView, RouteOriginView, CallableOriginDescriptor, CallKeyDescriptor, RouteArmDescriptor, RouteSetDescriptor, SurfaceEntry, RestSurfaceEntry, SurfaceResolution, SurfaceDescriptor, GenericInstantiationDescriptor, GenericInferenceDescriptor, RouteMismatchDescriptor, RouteMethodSelection, DynamicRouteResolution, DynamicMethod ) from .routes`; `export (DynamicRoute, MethodTable) from .dynamic_route`; `export ( Product, OrderedProduct, UnorderedProduct, Sum, ProductKind, ProductShape, OrderedTail, PositionalTail, LabeledTail, OrderedShape, Presence, FieldInfo, ProductField, FixedFields, UnorderedTail, UnorderedShape, FieldLookup, UnorderedShapeView, Variant, Variants, VariantNames ) from .structural`; `export ProjectManifest from .project_manifest`; `export ProjectDependencyDeclaration from .project_dependency_declaration`; `export PackageInfo from .package_info`; `export PackageAuthor from .package_author`; `export PackageRequirement from .package_requirement`; `export ResolvedProjectDependency from .resolved_project_dependency`; `export ModuleDependency from .module_dependency`; `export DependencyPhase from .dependency_phase`; `export DependencyReason from .dependency_reason`; `export MetadataTarget from .metadata_target`; `export MetadataValue, MetadataField from .metadata_value`; `export ModuleMetadata from .module_metadata`; `export Export from .export`; `export ExportKind from .export_kind`; `export ModuleIdentity from .module_identity`; `export PackageIdentity from .package_identity`; `export StableProjectIdentity, ProjectSessionToken, ProjectIdentity from .project_identity`; `export Uri, UriSyntaxError from .uri` |
| `universe.reflect.context` | `export TypingContext, Typing` |
| `universe.reflect.dependency_phase` | `export DependencyPhase` |
| `universe.reflect.dependency_reason` | `export DependencyReason` |
| `universe.reflect.dynamic_route` | `from universe.selector import Selector`; `from .routes import ( DynamicMethodView, DynamicRouteResolution, RouteMethodSelection, RouteSetDescriptor, TypeArgumentView, TypeDescriptorView, )`; `export DynamicRoute, MethodTable` |
| `universe.reflect.evidence` | `export ReflectionCapability` |
| `universe.reflect.export` | `from .export_kind import ExportKind`; `from ..module import Module`; `export Export` |
| `universe.reflect.export_kind` | `export ExportKind` |
| `universe.reflect.generic_signature` | `from universe.pack import PositionalPack`; `from .type_parameter import TypeParameter`; `export GenericSignature` |
| `universe.reflect.metadata_target` | `export MetadataTarget` |
| `universe.reflect.metadata_value` | `from universe.pack import PositionalPack`; `export MetadataValue, MetadataField` |
| `universe.reflect.module_dependency` | `from ..module import Module`; `from .dependency_phase import DependencyPhase`; `from .dependency_reason import DependencyReason`; `export ModuleDependency` |
| `universe.reflect.module_identity` | `from .uri import Uri`; `export ModuleIdentity` |
| `universe.reflect.module_metadata` | `from universe.pack import PositionalPack`; `from universe.attribute import Attribute`; `export ModuleMetadata` |
| `universe.reflect.package_author` | `from .uri import Uri`; `export PackageAuthor` |
| `universe.reflect.package_identity` | `export PackageIdentity` |
| `universe.reflect.package_info` | `from .package_author import PackageAuthor`; `from .package_identity import PackageIdentity`; `from .package_requirement import PackageRequirement`; `from .uri import Uri`; `export PackageInfo` |
| `universe.reflect.package_requirement` | `export PackageRequirement` |
| `universe.reflect.project_dependency_declaration` | `from .uri import Uri`; `export ProjectDependencyDeclaration` |
| `universe.reflect.project_identity` | `export StableProjectIdentity, ProjectSessionToken, ProjectIdentity` |
| `universe.reflect.project_manifest` | `from .package_author import PackageAuthor`; `from .project_dependency_declaration import ProjectDependencyDeclaration`; `from .uri import Uri`; `export ProjectManifest` |
| `universe.reflect.resolved_project_dependency` | `from .package_requirement import PackageRequirement`; `from .package_info import PackageInfo`; `from .uri import Uri`; `from ..package import Package`; `export ResolvedProjectDependency` |
| `universe.reflect.result` | `export ( TypingResult, TypingKnown, TypingUnknown, TypingInvalid, TypingUnavailable, TypingCancelled, TypingBudgetExceeded, TypeRelationResult, RelationSatisfied, RelationRejected, RelationDynamicBoundary, RelationBlocked, RelationCancelled, RelationBudgetExceeded, MemberLookupResult, MemberFound, MemberMissing, MemberDynamicBoundary, MemberBlocked, MemberCancelled, MemberBudgetExceeded )` |
| `universe.reflect.routes` | `from universe.pack import PositionalPack`; `from universe.reflect.structural import Presence`; `from universe.selector import Selector`; `from .type_descriptor import CallableSignature, RowTail, TypeDescriptor`; `export ( LaneTail, ParameterShape, DispatchRoute, RouteArmView, DynamicMethodView, TypeArgumentView, TypeDescriptorView, CallableSignatureView, SurfaceEntryView, RestSurfaceEntryView, RouteOriginView, CallableOriginDescriptor, CallKeyDescriptor, RouteArmDescriptor, RouteSetDescriptor, SurfaceEntry, RestSurfaceEntry, SurfaceResolution, SurfaceDescriptor, GenericInstantiationDescriptor, GenericInferenceDescriptor, RouteMismatchDescriptor, RouteMethodSelection, DynamicRouteResolution, DynamicMethod )` |
| `universe.reflect.signature` | `from universe.pack import PositionalPack`; `from universe.selector import Selector`; `from universe.type.shape import CallableRestMode`; `from universe.type.type import Type`; `export CallableParameter, CallableDeclarationSignature, FieldSignature` |
| `universe.reflect.structural` | `from universe.pack import PositionalPack, LabeledPack, CompletePack`; `from universe.record import FieldKey`; `from universe.type.type import Type`; `export Product, OrderedProduct, UnorderedProduct, Sum`; `export ProductKind, ProductShape, OrderedTail, PositionalTail, LabeledTail, OrderedShape`; `export Presence, FieldInfo, ProductField, FixedFields, UnorderedTail, UnorderedShape, FieldLookup, UnorderedShapeView`; `export Variant, Variants, VariantNames` |
| `universe.reflect.type_descriptor` | `from universe.module import Module`; `from universe.pack import PositionalPack`; `from universe.record import FieldKey`; `from universe.selector import Selector`; `from universe.type.domain import Kind`; `from universe.reflect.structural import Presence`; `from .routes import SurfaceDescriptor`; `from .type_parameter import Variance`; `export ( GeneratedTypeIdentity, TypeConstructor, DeclarationForm, TypeParameterDescriptor, GenericParameterDescriptor, ParameterIdentity, BoundDescriptor, RestKind, RestContractDescriptor, ParameterDescriptor, CallableSignature, RowTail, RecordFieldDescriptor, RecordRowDescriptor, TypeDescriptor )` |
| `universe.reflect.type_parameter` | `from universe.pack import PositionalPack`; `from universe.type.domain import Kind`; `from universe.type.type import Type`; `export TypeParameter, Variance, GenericConstraint` |
| `universe.reflect.uri` | `export Uri, UriSyntaxError` |
| `universe.regex` | — |
| `universe.result` | `from universe.diagnostic.error import UnwrapError`; `export Result` |
| `universe.selector` | `export Selector`; `export SelectorPattern` |
| `universe.string` | `from universe.value import Value`; `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import ArgumentError, IndexError`; `from universe.string_index import StringIndex`; `from universe.text.errors import Utf8Error`; `from universe.text.substring import ( Substring, Split, SplitWhitespace, Lines )`; `export ( StringChars, StringCharIter, StringByteSequence, StringByteIter, StringCodePointSequence, StringCodePointIter )` |
| `universe.string_index` | `from universe.diagnostic.argument import ArgumentError`; `export StringIndex` |
| `universe.symbol` | `from universe.value import Value`; `export Symbol` |
| `universe.text` | `expose .substring`; `expose .traits`; `expose .patterns`; `expose .split`; `expose .lines`; `expose .writer`; `expose .builder`; `expose .cursor`; `expose .line_map`; `expose .errors`; `from .substring import ( Substring, SubstringChars, SubstringCharIter, SubstringBytes, SubstringByteIter )`; `from .traits import Text`; `from .patterns import TextPattern`; `from .split import ( Split, SplitIter, SplitWhitespace, SplitWhitespaceIter )`; `from .lines import ( Lines, LinesIter )`; `from .writer import TextWriter`; `from .builder import StringBuilder`; `from .cursor import TextCursor`; `from .line_map import ( SourceLocation, LineMap )`; `from .errors import ( Utf8Error, IntParseError, FloatParseError, BoolParseError )`; `export ( Substring, SubstringChars, SubstringCharIter, SubstringBytes, SubstringByteIter, Text, TextPattern, Split, SplitIter, SplitWhitespace, SplitWhitespaceIter, Lines, LinesIter, TextWriter, StringBuilder, TextCursor, SourceLocation, LineMap, Utf8Error, IntParseError, FloatParseError, BoolParseError )` |
| `universe.text.builder` | `from universe.text.writer import TextWriter`; `export StringBuilder` |
| `universe.text.cursor` | `from universe.string_index import StringIndex`; `from universe.text.substring import Substring`; `export TextCursor` |
| `universe.text.errors` | `export ( Utf8Error, IntParseError, FloatParseError, BoolParseError )` |
| `universe.text.line_map` | `from universe.string_index import StringIndex`; `from universe.text.substring import Substring`; `export ( SourceLocation, LineMap )` |
| `universe.text.lines` | `from .substring import ( Lines, LinesIter )`; `export ( Lines, LinesIter )` |
| `universe.text.patterns` | `from universe.text.substring import Substring`; `export TextPattern` |
| `universe.text.split` | `from .substring import ( Split, SplitIter, SplitWhitespace, SplitWhitespaceIter )`; `export ( Split, SplitIter, SplitWhitespace, SplitWhitespaceIter )` |
| `universe.text.substring` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import ArgumentError, IndexError, SliceError`; `from universe.string_index import StringIndex`; `export ( Substring, SubstringChars, SubstringCharIter, SubstringBytes, SubstringByteIter, Split, SplitIter, SplitWhitespace, SplitWhitespaceIter, Lines, LinesIter )` |
| `universe.text.traits` | `from universe.string import ( StringChars, StringByteSequence )`; `from universe.text.substring import ( Substring, SubstringChars, SubstringBytes )`; `export Text` |
| `universe.text.writer` | `export TextWriter` |
| `universe.time` | `expose .clock`; `expose .duration`; `expose .timestamp`; `expose .offset`; `expose .calendar`; `expose .timezone`; `expose .zone_transition`; `expose .zoned`; `expose .resolution`; `expose .testing`; `from universe.time.clock import ( Clock, Instant, SystemClock )`; `from universe.time.duration import ( Duration, Measurement )`; `from universe.time.timestamp import ( Timestamp, WallClock, SystemWallClock, wallClock )`; `from universe.time.offset import UtcOffset`; `from universe.time.timezone import TimeZone`; `from universe.time.zone_transition import ZoneTransition`; `from universe.time.zoned import ZonedDateTime`; `from universe.time.resolution import LocalTimeDisambiguation, LocalTimeResolution`; `from universe.time.calendar.month import Month`; `from universe.time.calendar.weekday import Weekday`; `from universe.time.calendar.period import Period`; `from universe.time.calendar.date import ( Date, DateOverflow )`; `from universe.time.calendar.time import Time`; `from universe.time.calendar.datetime import DateTime`; `from universe.time.calendar.partial import ( YearMonth, MonthDay )`; `export ( Clock, Instant, SystemClock, Duration, Measurement, Timestamp, WallClock, SystemWallClock, UtcOffset, TimeZone, ZoneTransition, ZonedDateTime, LocalTimeDisambiguation, LocalTimeResolution, Month, Weekday, Period, Date, DateOverflow, Time, DateTime, YearMonth, MonthDay, clock, wallClock )` |
| `universe.time.calendar` | `expose .month`; `expose .weekday`; `expose .period`; `expose .date`; `expose .time`; `expose .datetime`; `expose .partial`; `from universe.time.calendar.month import Month`; `from universe.time.calendar.weekday import Weekday`; `from universe.time.calendar.period import Period`; `from universe.time.calendar.date import ( Date, DateOverflow )`; `from universe.time.calendar.time import Time`; `from universe.time.calendar.datetime import DateTime`; `from universe.time.calendar.partial import ( YearMonth, MonthDay )`; `export ( Month, Weekday, Period, Date, DateOverflow, Time, DateTime, YearMonth, MonthDay )` |
| `universe.time.calendar.date` | `from universe.time.calendar.month import Month, Gregorian`; `from universe.time.calendar.period import Period`; `from universe.time.calendar.weekday import Weekday`; `from universe.time.timezone import TimeZone`; `from universe.time.timestamp import Timestamp`; `from universe.diagnostic.argument import ArgumentError`; `export Date, DateOverflow` |
| `universe.time.calendar.datetime` | `from universe.time.calendar.date import Date, DateOverflow`; `from universe.time.calendar.period import Period`; `from universe.time.calendar.time import Time`; `from universe.time.calendar.month import Month`; `from universe.time.offset import UtcOffset`; `from universe.time.timezone import TimeZone`; `from universe.time.timestamp import Timestamp`; `from universe.time.duration import Duration`; `from universe.diagnostic.argument import ArgumentError`; `export DateTime, ZonedDateTime, LocalTimeDisambiguation, LocalTimeResolution` |
| `universe.time.calendar.month` | `from universe.diagnostic.argument import ArgumentError`; `export Month, Gregorian` |
| `universe.time.calendar.partial` | `from universe.time.calendar.date import Date`; `from universe.time.calendar.month import Month, Gregorian`; `from universe.diagnostic.argument import ArgumentError`; `export YearMonth, MonthDay` |
| `universe.time.calendar.period` | `from universe.diagnostic.argument import ArgumentError`; `export Period` |
| `universe.time.calendar.time` | `from universe.diagnostic.argument import ArgumentError`; `export Time` |
| `universe.time.calendar.weekday` | `from universe.diagnostic.argument import ArgumentError`; `export Weekday` |
| `universe.time.clock` | `from universe.time.duration import Duration, Measurement`; `from universe.diagnostic.argument import ArgumentError`; `export Clock, Instant, SystemClock` |
| `universe.time.duration` | `from universe.diagnostic.argument import ArgumentError`; `export Duration, Measurement` |
| `universe.time.offset` | `from universe.diagnostic.argument import ArgumentError`; `export UtcOffset` |
| `universe.time.resolution` | `from universe.time.calendar.datetime import LocalTimeDisambiguation, LocalTimeResolution`; `export LocalTimeDisambiguation, LocalTimeResolution` |
| `universe.time.testing` | `from universe.time.clock import Clock, Instant`; `from universe.time.duration import Duration`; `from universe.time.timestamp import Timestamp`; `from universe.time.timestamp import WallClock`; `from universe.diagnostic.argument import ArgumentError`; `export ManualClock, ManualWallClock` |
| `universe.time.timestamp` | `from universe.time.duration import Duration`; `export Timestamp, WallClock, SystemWallClock, wallClock` |
| `universe.time.timezone` | `from universe.time.offset import UtcOffset`; `from universe.time.duration import Duration`; `from universe.time.timestamp import Timestamp`; `from universe.time.zone_transition import ZoneTransition`; `export TimeZone` |
| `universe.time.zone_transition` | `from universe.time.timestamp import Timestamp`; `from universe.time.offset import UtcOffset`; `export ZoneTransition` |
| `universe.time.zoned` | `from universe.time.calendar.datetime import ZonedDateTime`; `export ZonedDateTime` |
| `universe.traits` | `from universe.any import Any`; `from universe.iteration import Iterate`; `from universe.ordering import Ordering`; `export Eq, Hash, KeyEq, PartialOrd, Ord, Enum, Collect` |
| `universe.tuple` | `from universe.iteration import Iter as CanonicalIter, Iterate as CanonicalIterate`; `from universe.diagnostic.argument import IndexError, KeyError`; `from universe.diagnostic.error import MessageNotUnderstood`; `from universe.diagnostic.iteration import ZipLengthMismatchError`; `export CompleteTypePack`; `export Tuple` |
| `universe.type` | `expose .domain`; `expose .boundary`; `expose .shape`; `expose .identity`; `expose .dispatch`; `expose .type`; `export (Kind, Parameter, BinderMode, BoundType) from .domain`; `export (Boundary, Dynamic) from .boundary`; `export (TypeForm, AnyForm, Type, SubtypeOf, Testable, TypeTest, Meta, Any, Never) from .type`; `export (TypeShape, Argument, CallableShape, CallableParameterShape, CallableRestMode, CallableRestContract) from .shape`; `export DeclarationRef from .identity`; `export (CallShape, Responds, Understands, Accepts, Applies, CallKey, Call, RouteArm, Intercepted, Rekey, Proceed, Intercept, Transform, Invocation) from .dispatch` |
| `universe.type.boundary` | `export Boundary, Dynamic` |
| `universe.type.dispatch` | `from universe.pack import CompletePack, PositionalPack`; `from universe.selector import Selector`; `from universe.message import Message`; `from universe.reflect.routes import TypeArgumentView`; `from universe.type.type import Type`; `export (CallShape, Responds, Understands, Accepts, Applies, CallKey, Call, RouteArm, Intercepted, Rekey, Proceed, Intercept, Transform, Invocation)` |
| `universe.type.domain` | `from universe.pack import PositionalPack`; `export Kind, Parameter, BinderMode, BoundType` |
| `universe.type.identity` | `from universe.reflect.module_identity import ModuleIdentity`; `export DeclarationRef` |
| `universe.type.shape` | `from universe.pack import PositionalPack`; `from universe.reflect.structural import ProductShape`; `from .domain import Kind`; `from .type import AnyForm, Meta, SubtypeOf, Testable, Type, TypeForm`; `from .identity import DeclarationRef`; `export TypeShape, Argument, CallableShape, CallableParameterShape, CallableRestMode, CallableRestContract` |
| `universe.type.type` | `from .domain import Kind`; `export TypeForm, AnyForm, Type, SubtypeOf, Testable, TypeTest, Meta, Any, Never` |
| `universe.unit` | `export Unit` |
| `universe.value` | `from universe.any import Any`; `export Value` |
