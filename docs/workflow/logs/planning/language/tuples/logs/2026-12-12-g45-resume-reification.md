# G4/G5 continuation: pack reification and parser parity

Base: 2419e4ca6, feat/const-data. Existing unstaged package mutations and unrelated optimization plans preserved. No commits or staging performed.

## Corrections

- `packages/telos-parser/src/lexer.telos`: e/E suffixes are not exponents unless followed by a digit or explicit sign. Self-hosted runtime suite 111/111.
- `telos-semantic/src/checker/associated.rs`: parameter classification traverses Tuple tails, fixed/open/concatenated positional and labeled packs, complete packs, and pack-derived forms. New classification unit passes.
- `telos-core/src/typing/environment.rs`: instantiate changed fixed positional, labeled and complete-pack children into runtime overlay products rather than dropping substitutions. Unchanged metadata references retained; missing required binding fails closed. New both-lanes reification unit passes.
- `telos-core/tests/core/modules/package_chain.rs`: preserved existing signed getter mutation and common-coordinate union cases; strengthened generic fixture with unique module bindings and direct retained Option specialization assertion.

## Qualification

- Workspace all-target check passes (15.53s final).
- Focused semantic integration: 18/18.
- Focused core: 10/11 with strengthened assertion; G5 package authority passes, as do signed/mandatory result, open receiver, and literal portable cases.
- Original generic/conditional package test (membership and output): passes after correction. Exact carrier regression: FAIL. `Probe.pick<Int>((7, "text"))` retains `Option<Int | String>` rather than `Option<Int>`; first comparison fails, Bool comparison not reached.
- Recovered Rust AST baseline: 459 pass / 2 fail / 1 ignored; two failures also reproduced on earlier baseline (defaulted value-property body and record-row-tail grammar).
- Automatic Universe artifact regeneration modified artifacts/universe.telosc; left intact.

## Next implementation boundary

The symbolic/dependent result remains a candidate; current mandatory publication and portable validation require a resolved scalar literal profile. Extend authenticated symbolic result obligations through semantic publication, artifact wire/import validation, executable recipe production and runtime substitution. Preserve native callable identity, receiver/key provenance, operation identity, caller environment and actual installed owner. Never derive payload authority from observed runtime values. Add source-free exact Int/Bool and miss/hostile mutation coverage; general open/concatenated pack instantiation remains unqualified. No G4/G5 gate certification.

Logs on local machine: /tmp/g45-resume-parity, /tmp/g45-resume-finalsem, /tmp/g45-resume-semunit, /tmp/g45-resume-packunit, /tmp/g45-resume-finalcore, /tmp/g45-resume-exact, /tmp/g45-resume-finalcheck.
