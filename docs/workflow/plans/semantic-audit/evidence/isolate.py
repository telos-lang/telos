"""Assemble an isolated Telos witness on stdout from a repository root."""
from pathlib import Path
import sys

src = Path("packages/telos-semantic/src")
engine = sys.argv[1:] == ["--engine"]


def include(file, start, end=None):
    text = (src / f"{file}.telos").read_text()
    first = text.index(start)
    last = text.index(end, first) if end else len(text)
    print(text[first:last])


print("""from universe.diagnostic.argument import IndexError
from universe.iteration import Iter, Iterate
from universe.text import StringBuilder
""")
include("identity", "export data PackageId")
include("arena", "export class Arena")
include("frozen_list", "export class FrozenList")
include("ordering", "export fn copyList")
include("types/type", "export data TupleRemainder")
include("types/row", "export data SemanticFieldKey")
include("types/key_encoding", "export fn renderKeyFrame")
include("query/result", "export data AnalysisBlock", "impl<T> Analysis")
include("types/store", "export data TypeStoreMetrics")
include("types/relation", "export data AuthorityRequirement", "/// Controls whether")
include("inference/term", "export data SolverTerm")
include("inference/constraint", "export data InferenceConstraint")
include("inference/solver", "data BoundEntry(")
include("checking/context", "export data OverloadCandidate", "/// Bidirectional checker")

# The fixture excludes declaration lookup and conformance search.
print("""
data SemanticDiagnostic(_ id: Int)
data SemanticProofId(_ id: Int)
data TraitRequirementRef(_ declaration: DeclarationId)
data SemanticConformanceDerivation {
  Proven(_ proof: SemanticProofId)
  Blocked(_ reason: AnalysisBlock)
  Refuted
}
""")

if engine:
    include("types/relation", "export data EvaluationMode")
    include("types/proof", "export data RelationProofId")
    include("types/derive", "data ActiveRelation(")
    include("signature/constraint_semantic", "export data SemanticConstraint {",
            "export data SemanticConstraintEntry")
    include("symbol/generic", "export data TypeParameterVariance", "/// Syntactic relation")
    include("constraint/environment", "export data ConstraintEnvironmentId", "fn hasAssumption")
    include("constraint/environment", "fn sameType", "fn hasBlockedDeclaration")
    include("query/runtime", "export data QueryRuntimeMetrics")
    include("session", "fn relationKey", "/// Reusable semantic authority")
    print("""
data FixtureParameter(_ mode: TypeParameterMode, _ variance: TypeParameterVariance)
data DeclarationHead(_ typeParameters: List<FixtureParameter>)
class DeclarationIndex {
  init Self(_ declarations: List<DeclarationHead>) {
    if declarations.size != 0 { throw Error("expected empty declaration index") }
  }
  get(_ id: DeclarationId) -> Option<DeclarationHead> = None
}
class HierarchyIndex {
  directSupertype(_ s: TypeStore, _ d: DeclarationId, _ a: List<SemanticTypeId>) ->
    Analysis<Option<SemanticTypeId>> { throw Error("unexpected hierarchy query") }
  isComplete(_ d: DeclarationId) -> Bool { throw Error("unexpected hierarchy query") }
  blockFor(_ d: DeclarationId) -> Option<AnalysisBlock> { throw Error("unexpected hierarchy query") }
}
data FixtureConfig(_ relationBudget: Int)
class SemanticSession {
  _store: TypeStore
  _config: FixtureConfig
  _relations: RelationAuthority
  _queryCache: QueryRuntime<Relation>
  _allModules: List<ModuleId>
  init Self(_ store: TypeStore) {
    _store = store
    _config = FixtureConfig(512)
    _relations = RelationAuthority([])
    _queryCache = QueryRuntime<Relation>()
    _allModules = [ModuleId(1)]
  }
  recordTrace(_ category: String, _ summary: String) -> Unit {}
""")
    include("session", "  subtypeInEnvironmentWithDeps(\n    _ environment:", "  /// Authority-aware equivalence")
else:
    print("""
data ConstraintEnvironment(_ id: Int)
class SemanticSession {
  _store: TypeStore
  init Self(_ store: TypeStore) { _store = store }

  subtypeInEnvironment(
    _ environment: ConstraintEnvironment, _ a: SemanticTypeId, _ b: SemanticTypeId,
  ) -> Relation {
    if _store.same(a, b) or _store.same(b, _store.any) or _store.same(a, _store.never) {
      return Relation::Proven
    }
    if _store.same(a, _store.any) and
      (_store.same(b, _store.never) or _store.same(b, _store.nominal(DeclarationId(1), []))) {
      return Relation::Refuted
    }
    Relation::Blocked(RelationBlock::Unsupported("outside the fixture"))
  }
""")

print("""
  deriveConformance(
    _ e: ConstraintEnvironment, _ t: SemanticTypeId, _ r: TraitRequirementRef,
  ) -> SemanticConformanceDerivation {
    throw Error("unexpected conformance query")
  }
}

let store = TypeStore()
let session = SemanticSession(store)
let atom = store.nominal(DeclarationId(1), [])
""")
if engine:
    print("""let env = ConstraintEnvironment(
  ConstraintEnvironmentId(1), DeclarationId(1), None, [], EnvironmentCompleteness::Complete,
)""")
else:
    print("let env = ConstraintEnvironment(1)")
driver = Path(__file__).with_name("package.telos").read_text()
print(driver[driver.index("let top ="):driver.index("let l = store.union")])
print("""
let roundTrip = InferenceSolver(store).materialize(solverTermFromSemanticType(store, labeled, [])).unwrap
print(store.same(roundTrip, labeled))
print(store.same(roundTrip, bare))

let known = OverloadCandidate(CallableId(1), [store.any], atom)
let open = OverloadCandidate(CallableId(2), [param], store.any)
print(describe(session.subtypeInEnvironment(env, atom, param)))
let alternatives = List<List<OverloadCandidate>>()
alternatives.append([known])
alternatives.append([open])
alternatives.append([known, open])
alternatives.append([open, known])
alternatives.append([known, OverloadCandidate(CallableId(3), [atom], atom)])
for options in alternatives {
  match resolveOverload(session, env, options, [atom]) {
    OverloadResolution::Resolved(candidate) => print(candidate.callable.raw)
    OverloadResolution::NoMatch => print("no match")
    OverloadResolution::Ambiguous(_) => print("ambiguous")
  }
}
""")
if engine:
    print(driver[driver.index("let l = store.union"):])
    print(Path(__file__).with_name("engine.telos").read_text())
