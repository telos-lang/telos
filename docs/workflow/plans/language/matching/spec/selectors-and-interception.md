# Selector & Selector-Pattern Matching and Call Interception Routing

- **Owns:** Exact selector patterns, named/subscript/wildcard-base selector patterns, `Symbol` vs getter-`Selector` disambiguation, `Site::Sel` / `Arm::Sel` static refinement (single-arm and multi-arm), `S::Pick<P>` narrowing, and `ROOT-PROXY-LOCAL` closed-surface exhaustiveness for typed interception.
- **Related chapters:** [syntax-and-grammar.md](syntax-and-grammar.md), [guards-and-coverage.md](guards-and-coverage.md), [match-predicate.md](match-predicate.md).
- **Upstream dispatch contracts:** `docs/spec/lang/dispatch/selectors.md`, `docs/spec/lang/dispatch/surfaces.md`, `docs/spec/lang/dispatch/interception.md`, `docs/spec/lang/dispatch/typed-dispatch.md`.

---

## 1. Selector & Selector-Pattern Forms (`MATCH-I18`)

All forms denote canonical structural selector identity `(BasePattern, SelectorKindPattern, SlotPattern)` (`telos-common::selector`). Selector patterns in pattern position match **`Selector` values** by selector membership (`selector matches pattern`), never `SelectorPattern` objects by structural equality.

| Syntax | Category | Matched `Selector` Domain |
|---|---|---|
| `#name` | Exact getter | `{ (Named("name"), Getter, []) }` |
| `#name=(_)` | Exact setter | `{ (Named("name"), Setter, []) }` |
| `#render(_, debug)` | Exact method | `{ (Named("render"), Method, [Pos, Label("debug")]) }` |
| `#[_]` / `#[_]=(_)` | Exact subscript get / set | `{ (Subscript, SubscriptGet/Set, [Pos]) }` (0..255 slots admitted) |
| `#+(_)`, `#==(_)`, `#!=(_)`, `#<=>(_)` | Exact binary operator method | `{ (Named("+"), Method, [Pos]) }` etc. |
| `#-`, `#~` | Exact unary operator getter | `{ (Named("-"), Getter, []) }`, `{ (Named("~"), Getter, []) }` |
| `#render(...)` | Named method pattern | All `Method` selectors named `render` (0..255 slots) |
| `#render(_, ...)` | Named method prefix pattern | `render` methods with `>= 1` positional slot |
| `#render(_, ..., debug)` | Named method prefix + suffix | `render` methods starting with positional and ending with `debug:` |
| `#render...` | Named family pattern | Getter, setter, and all methods named `render` |
| `#name=` | Named accessor pattern | Getter `#name` OR setter `#name=(_)` |
| `#[...]` / `#[...]=(_)` | Subscript get / set pattern | All subscript getters / all subscript setters (0..255 slots) |
| `#[...]=` | Subscript accessor pattern | All subscript getters and setters |
| `#_` | Wildcard-base getter | Any named `Getter` |
| `#_=(_)` | Wildcard-base setter | Any named `Setter` |
| `#_=` | Wildcard-base accessor | Any named `Getter` or `Setter` |
| `#_()`, `#_(_)`, `#_(_, debug)` | Wildcard-base exact-slot method | Any named `Method` with those exact slots |
| `#_(...)`, `#_(_, ...)`, `#_(_, ..., debug)` | Wildcard-base method pattern | Any named `Method` matching the slot pattern |
| `#_...` | Wildcard-base family | Any named selector (`Getter`, `Setter`, or `Method`) |
| `#...` | Universal selector pattern | Every `Selector` (`SelectorPattern.everything`) |

### 1.1 Exact 5-Way `SelectorKind` Partition

Telos defines five `SelectorKind` variants (`Getter`, `Setter`, `Method`, `SubscriptGet`, `SubscriptSet`), where `Method`, `SubscriptGet`, and `SubscriptSet` accept 0..255 slots. Consequently:

```text
{ #_, #_=(_), #_(...), #[...], #[...]=(_) }
```

is a **pairwise-disjoint, complete partition** of the universal `Selector` domain, as is `{ #_..., #[...]= }`.

---

## 2. `Symbol` vs Getter-`Selector` Disambiguation (`#name`)

Because `#name` is lexically identical for a `Symbol` literal and a getter `Selector` literal, semantic resolution uses the scrutinee domain:

1. Scrutinee space contains `Selector` (including static/site singleton types `Site::Sel`, `Arm::Sel`, `Sel: Selector`) and is disjoint from `Symbol` → `#name` resolves to the exact getter `Selector`.
2. Scrutinee space contains `Symbol` and is disjoint from `Selector` → `#name` resolves to the exact `Symbol`.
3. Scrutinee space admits **both** (`Any`, `Dynamic`, or `Symbol | Selector`) → bare `#name` is rejected (`pattern.ambiguous-symbol-or-selector`). Write `#name is Symbol` or `#name is Selector`.

Unambiguous selector spellings (`#render(_)`, `#name=(_)`, `#[_]`, `#render...`, `#name=`, `#_=(_)`, `#...`) always resolve directly as `Selector` / `SelectorPattern`. A literal `Symbol` whose text is `"..."` uses quoted symbol syntax `#"..."`.

---

## 3. Plain `Selector` Matching & Symbolic Coverage

When matching a runtime `Selector` scrutinee (outside a closed protocol surface):

- The universe of all `Selector`s is infinite.
- Usefulness, redundancy, and disjointness use symbolic `SelectorPattern` intersection and containment (`SelectorPattern::matches`, `SelectorDomain::intersects`, `SelectorPatternIntersection`).
  - Example: `#render(...)` followed by `#render(_)` marks `#render(_)` `Redundant`.
  - Example: `#_=(_)` followed by `#save...` leaves `#save...` `Useful` (covering `#save` getter and `#save(...)` methods while `#save=(_)` already matched the first arm).
- `SelectorPatternIntersection::Unrepresentable` conservatively maps to `Blocked` / uncovered, never `Empty`.
- Exhaustiveness requires `_`, `#...`, or a proven complete partition (`{#_..., #[...]=}` or `{#_, #_=(_), #_(...), #[...], #[...]=(_)}`).

---

## 4. Typed Interception & Static Selector Refinement (`CallSite<S>`)

When matching a static selector parameter or typed interception selector (`Site::Sel`, `Arm::Sel`, or `invocation.selector` where `invocation: Invocation<S, Site, Arm>`, `Site |= CallSite<S>`, `Arm |= Intercepted<S>`):

### 4.1 `ROOT-PROXY-LOCAL` Domain Exclusion

Per `docs/spec/lang/dispatch/surfaces.md` and `interception.md`, reserved `Any` root selectors (`#class`, `#toString`, `#==(_)`, `#!=(_)`, `#matches(_)`, `#send(_, with)`, `#doesNotUnderstand(_)`, `#methodFor(_)`) are answered locally on the proxy and **never enter `Intercept<S>::intercept`**.

- The effective match domain of `invocation.selector` in `Intercept<S>` is strictly `S`'s **extension entries**:
  - required exact entries;
  - optional exact entries (`flush?()`);
  - declared symbolic `RestMethod` `SelectorDomain`s.
- An arm matching a reserved root selector (e.g., `#toString`) inside `Intercept<S>` is diagnosed `Impossible`.

### 4.2 Exact Selector Refinement (Single-Arm vs Multi-Arm)

Matching `invocation.selector` (or `Site::Sel`) against an exact selector `#sel`:

1. **Applicability:** If `S` is a closed surface and `#sel` is not admitted by any extension entry or `RestMethod` domain of `S`, the arm is `Impossible`.
2. **Equality equation (`SEL-MATCH-REFINES`, `INT-SITE-ARM`):** Adds `Site::Sel == #sel` and `Arm::Sel == #sel` to `BranchProofEnvironment`.
3. **Single-arm entry reduction:** When `S` declares a single arm for `#sel`, dependent projections `Arm::Arguments` and `Arm::Result` reduce directly to that arm's parameter `Tuple` and return type.
4. **Multi-arm entry narrowing (`typed-dispatch.md` §5):** When `S` declares multiple overloaded arms for `#sel` (e.g., `format(_ n: Int) -> String` and `format(_ b: Bool) -> Int`), `#sel` narrows `Arm` to that selector's declared route set without collapsing distinct arms. Matching `invocation.arguments` inside the arm refines `Arm` further to the individual arm (`CALL-MATCH-PACK`, `ARM-MATCH-DECLARED`).

### 4.3 Selector-Pattern Subset Refinement (`S::Pick<P>`)

Matching `invocation.selector` against a selector pattern `P` (such as `#render(...)`, `#[...]=`, or `#_=(_)`):

1. Intersects `P` symbolically against the remaining uncovered `SelectorDomain`s of `S`.
2. If the intersection with all remaining domains is proven empty, the arm is `Impossible` or `Redundant`.
3. Inside the arm body, narrows the active site surface to **`S::Pick<P>`**. If `S::Pick<P>` contains a single exact selector, that arm also gains the exact selector equality `Site::Sel == #sel`.

### 4.4 Closed-Surface Exhaustiveness

- **Closed extension tail:** When `S` has no open tail (`...`) and no open row variable (`**R`), coverage tracks every uncovered exact entry (both required and optional) and every uncovered `RestMethod` `SelectorDomain` of `S`.
  - When every entry and rest domain is proven covered (`SelectorDomain::is_within_pattern` or exact match), `R_final == Never` — the `match` is **exhaustive with no wildcard needed**.
  - If a `RestMethod` domain is partially sliced by a pattern whose complement is `Unrepresentable`, coverage stays conservative and requires a subsequent covering pattern or `_`.
- **Open extension tail:** When `S` has an open tail (`...`, `**R`, or a generic surface parameter `S`), exhaustiveness requires `_`, `#...`, or a complete universal partition (`{#_..., #[...]=}` or the 5-kind partition).

---

## 5. Examples

```telos
protocol Store {
  get(_ key: String) -> Option<String>
  set(_ key: String, _ value: String) -> Unit
  delete(_ key: String) -> Bool
  count -> Int
  [_ key: String] -> Option<String>
  [_ key: String]=(_ value: String) -> Unit
}

// 1. Exhaustive closed-surface interception routing (no wildcard needed; Any base excluded by ROOT-PROXY-LOCAL)
class CachingStoreInterceptor(
  private cache: MutMap<String, String>,
)

impl Intercept<Store> for CachingStoreInterceptor {
  intercept<Site, Arm>(
    around invocation: Invocation<Store, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<Store>,
          Arm  |= Intercepted<Store>
  {
    match invocation.selector {
      // Single-arm entry: Arm::Arguments == (String,), Arm::Result == Option<String>
      #get(_) => {
        let (key,) = invocation.arguments
        match cache.get(key) {
          Some(hit) => Some(hit)
          None => {
            let loaded = invocation.proceed()
            if let Some(val) = loaded { cache[key] = val }
            loaded
          }
        }
      }

      #set(_, _) => {
        let (key, value) = invocation.arguments
        cache[key] = value
        invocation.proceed()
      }

      #delete(_) => {
        let (key,) = invocation.arguments
        cache.remove(key)
        invocation.proceed()
      }

      // Subscript accessor pattern covers both #[_] and #[_]=(_) of Store
      #[...]= => {
        if invocation.selector matches #[_]=(_) {
          cache.clear()
        }
        invocation.proceed()
      }

      #count => invocation.proceed()
    }
  }
}

// 2. Multi-arm entry refinement: selector narrows route set, arguments narrow exact arm
protocol Formatter {
  format(_ n: Int) -> String
  format(_ b: Bool) -> Int
}

class CustomFormatterInterceptor()

impl Intercept<Formatter> for CustomFormatterInterceptor {
  intercept<Site, Arm>(
    around invocation: Invocation<Formatter, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<Formatter>,
          Arm  |= Intercepted<Formatter>
  {
    match invocation.selector {
      #format(_) => {
        match invocation.arguments {
          (n is Int,)  => "int:\(n)"             // Arm::Result == String
          (b is Bool,) => if b then 1 else 0     // Arm::Result == Int
        }
      }
    }
  }
}

// 3. Generic mutation-auditing interceptor for ANY surface `S` using wildcard-base patterns
class WriteAuditInterceptor<S>(private log: Logger)

impl<S> Intercept<S> for WriteAuditInterceptor<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm  |= Intercepted<S>
  {
    match invocation.selector {
      // Matches every named setter (`x.foo = v`) AND every subscript setter (`x[k] = v`)
      #_=(_) | #[...]=(_) => {
        log.info("mutation: \(invocation.selector)")
        invocation.proceed()
      }

      // Still Useful: `#save=(_)` already matched arm 1, while `#save` getters & `#save(...)` methods reach here
      #save... | #delete... => {
        log.info("write op: \(invocation.selector)")
        invocation.proceed()
      }

      // Completes the exact 5-way partition of Selector alongside arm 1 — exhaustive for any S
      #_ | #_(...) | #[...] => invocation.proceed()
    }
  }
}
```
