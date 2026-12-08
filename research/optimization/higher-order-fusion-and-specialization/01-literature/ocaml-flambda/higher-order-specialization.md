# Higher-order specialization

[Inlining_decision.specialise](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inlining_decision.ml#L301-L475) selects a recursive function with useful approximations for invariant parameters by default. Gates: not classic mode, not self call, allowed annotation, within size threshold, closed group, recursive, nonempty invariant facts, useful argument approximation. Explicit Always_specialise can bypass several ordinary gates when useful approximations exist, but classic/self-call checks precede it. The ordinary nonrecursive route is inlining, not this particular recursive specialization path.

[Inlining_transforms](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inlining_transforms.ml#L182-L319) maintains renaming state for old/new outside variables, free vars, params, function IDs and projection-bearing specialized args. register_arguments registers known useful invariant params and their aliases; preserves existing specializations. [add_function and specialisable_call](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inlining_transforms.ml#L376-L443) require existing specializations to be available and at least one new specialized param; rewrite a call to copied function only where argument facts satisfy the new specialization. Deeper copying/traversal and closure dependencies still need audit.

Example (original illustrative OCaml):
```ocaml
let rec sum_map f acc = function
  | [] -> acc
  | x :: xs -> sum_map f (acc + f x) xs
let sum_inc xs = sum_map (fun x -> x + 1) 0 xs
```
The callback remains invariant along the recursive call. A duplicated local function specialized to that callback can invoke increment directly; after simplification it may eliminate the function object entirely. If f changes on recursion, this invariant fails. No output from Flambda-enabled compiler obtained for this example.

Specialization trial constructs candidate, simplifies, estimates benefit and may perform another simplification with subfunctions before accepting. Rejecting the trial retains original direct candidate. This is not whole-program monomorphization or unrestricted closure elimination.

Telos should first audit T0070/T0022 and optimization facts, then design bounded known-callback summaries. Separate callback code identity from runtime capture contents: a specialized worker should usually receive captures as arguments rather than clone code for every captured value. Track origin/recursion and enforce finite budgets. Exact specialization can benefit arbitrary higher-order Telos functions, including collection combinators, but it does not itself fuse eager collections or authorize changed callback ordering.
