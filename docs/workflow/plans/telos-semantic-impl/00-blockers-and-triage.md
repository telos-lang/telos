# 00 — Blockers & Immediate Triage (`Slice S0`)

No further feature work should land on top of an uncompiled, unexecuted package. **Slice S0** resolves the four blockers currently preventing `archon check` and `archon test --test runtime` from passing on `packages/telos-semantic`.

---

## Blocker Inventory

### B1 — Rust Host `QueryBudget::default()` Exhaustion (10k Ceiling)
- **Symptom:** `archon check` and `archon test --test runtime` abort during package lowering with `semantic update budget exceeded: limit 10000, used 10001`.
- **Location:** `telos-semantic/src/types/outcome.rs:169` (`QueryBudget::default().max_steps = 10_000`), currently bumped to `100_000` in the dirty working tree.
- **Root Cause:** A single fixed `10_000`-step budget across an entire ~12k-LOC package (plus 5.7k LOC of tests) is undersized for real multi-module packages, and `archon` exposes no CLI or environment override (`--query-budget` / `ARCHON_QUERY_BUDGET`).
- **Resolution Plan:**
  1. **Short-term (S0):** Keep a sensible host default (e.g., `100_000` or per-module/scaled budget) **and** expose an explicit `archon` CLI flag / env var (`--semantic-budget <N>` / `TELOS_SEMANTIC_BUDGET`) so large packages and CI can tune budgets without patching compiler source.
  2. **Follow-up diagnostic (S0b):** Profile where the >10k steps are spent when checking `packages/telos-semantic` (e.g., repeated `Alias` / `Iterate` / `match` queries) to distinguish legitimate package scale from accidental quadratic query churn in Rust `telos-semantic`.

---

### B2 — `packages/universe/Archon.toml` Reserved Namespace Rejection
- **Symptom:** Running `archon check` inside the normal repository workspace fails immediately because `packages/universe/Archon.toml` declares `namespace = "universe"`, which Archon rejects as a reserved namespace.
- **Workaround currently used:** Copying `packages/telos-semantic` and `packages/telos-parser` into `/tmp/telos-semantic-workspace-check-*`.
- **Resolution Plan:**
  - Inspect Archon's workspace/manifest discovery logic for reserved `universe` namespace handling.
  - Either allow the canonical stdlib package at `packages/universe` to declare `namespace = "universe"` (e.g., via an explicit toolchain/stdlib manifest flag or workspace exclusion) or make `archon check --manifest-path packages/telos-semantic/Archon.toml` ignore unrelated sibling workspace members that aren't in its dependency graph.
  - **Exit Criterion:** `archon check` and `archon test --test runtime` run directly against the worktree without `/tmp` workspace cloning.

---

### B3 — `alias_template.telos:232` & `:250` (`match.analysis.blocked`)
- **Diagnostics:**
  - `src/types/alias_template.telos:232:9` — `error[match.analysis.blocked]: match analysis could not establish executable coverage` on `match formed` (type `Analysis<TypeAliasTemplate>`).
  - `src/types/alias_template.telos:250:15` — `error[match.analysis.blocked]: match analysis could not establish executable coverage` on `match waiting.get(dependency.raw)` (type `Option<List<(ordinal: Int, definition: TypeAliasDefinition)>>`).
- **Observed Code Defect in `alias_template.telos:249`:**
  ```telos
  // Line 249 (inside Blocked(_) arm):
  const dependent = (ordinal: candidate.key, definition: definition)
  ```
  `candidate` has type `(ordinal: Int, definition: TypeAliasDefinition)` (from `List<(ordinal: Int, definition: TypeAliasDefinition)>`), **not** a `.key` field — it should be `candidate.ordinal`!
- **Suspected Dual Cause:**
  1. **Package bug:** `candidate.key` is an invalid tuple field access (`ordinal` vs `key`), which likely taints the type of `dependent` / `waiting` or triggers error recovery inside the `Blocked(_)` arm.
  2. **Compiler check:** Verify whether `match.analysis.blocked` on `match formed` and `match waiting.get(...)` disappears once `candidate.key -> candidate.ordinal` is fixed, or whether Rust `telos-semantic`'s match-exhaustiveness analyzer also fails to establish coverage for unqualified enum variants (`Ready`/`Blocked`/`Invalid` vs `Analysis::Ready`/etc.) or `Option` returned by `IndexedDict::get`.
- **Resolution Plan:**
  1. Fix `candidate.key` → `candidate.ordinal` in `alias_template.telos:249`.
  2. Re-run `archon check`. If `match.analysis.blocked` persists, inspect the Rust match-coverage pass (`match.analysis.blocked` emitter) and fix the compiler's coverage analysis for generic enum scrutinees / `Option<List<...>>` rather than littering Telos code with dummy wildcard arms.

---

### B4 — `relation.telos:62–63` & `:86–87` (`match.pattern_unresolved` & `associated.member.missing`)
- **Diagnostics:**
  - `src/types/relation.telos:62:7` & `86:7` — `error[match.pattern_unresolved]: variant Blocked has no declaration-backed owner for scrutinee type`
  - `src/types/relation.telos:63:54` & `87:54` — `error[associated.member.missing]: no variant matching reason in expected owner(s) RelationBlock`
- **Inspected Code (`src/types/relation.telos:53–92`):**
  ```telos
  fn allRelations<I>(_ source: I) -> Relation
  where I |= Iterate<Item = Relation>
  {
    let mut firstBlocked: Option<RelationBlock> = None
    for relation in source {
      match relation {
        Proven => {}
        Refuted => return Refuted
        Blocked(reason) => {
          if firstBlocked.isNone { firstBlocked = Some(reason) }
        }
      }
    }
    ...
  ```
- **Root Cause Analysis:**
  - `relation` is the loop element of `for relation in source`, where `I |= Iterate<Item = Relation>`.
  - Its syntactic type is the associated-type projection `I::Item`. The Rust compiler's `telos-semantic` is **not normalizing `I::Item` to `Relation`** via the `where I |= Iterate<Item = Relation>` equality constraint before resolving match pattern owners.
  - Because `relation`'s scrutinee type stays unnormalized, `Proven` and `Refuted` (bare identifiers with no payload) are silently bound as catch-all pattern variables (a latent miscompilation hazard!), while `Blocked(reason)` fails `match.pattern_unresolved` because a constructor pattern requires a declaration-backed enum owner, leaving `reason` unbound on lines 63 and 87.
- **Resolution Plan:**
  1. **Preferred (Compiler Fix):** Fix associated-type projection normalization in Rust `telos-semantic` so `for`-loop element types and match scrutinees normalize `I::Item` using in-scope `Iterate<Item = Relation>` constraints. Add a Rust compiler regression test for `where I |= Iterate<Item = Enum>` + `match item`.
  2. **Defensive Package Hardening:** Qualify enum patterns explicitly (`Relation::Proven`, `Relation::Refuted`, `Relation::Blocked(reason)`) in `allRelations` and `sufficientRelation` so bare unit variants can never silently decay into catch-all bindings even under partial type info.

---

## S0 Exit Gate (Definition of Done)

Slice S0 is complete only when all of the following pass cleanly in the `codex/semantic-proof-kernel-20261219` worktree:
1. `archon check` succeeds on `packages/telos-semantic` directly in-tree (no `/tmp` copy).
2. `archon test --test runtime` executes and passes **all 21 test suites** (including the newly added `constraint_environment_test.telos`, `query_key_test.telos`, `relation_test.telos`, and `session_test.telos`).
3. Any Rust compiler fixes (`outcome.rs`, match analysis, associated-type normalization, workspace namespace handling) have focused unit/regression tests and are committed cleanly on the branch (or split cleanly if desired — see `04-decisions-register.md`, ADR-01).
