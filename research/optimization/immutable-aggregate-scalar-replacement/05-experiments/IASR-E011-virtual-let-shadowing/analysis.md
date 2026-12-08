# E011 source analysis

## Semantic/planner order

ProductPlanner::visit_statement handles Statement::Let by visiting the initializer before creating/inserting the candidate binding.

This makes reads in the initializer refer to the prior lexical environment.

## Compiler order

The virtual code path in compile_statement reserves the virtual head with the source name before compiling the initializer.

resolve_local searches live locals from innermost/latest to outer slots by source symbol.

Because nested shadowing is legal, the new inner slot wins the lookup.

At this point ActiveVirtualProduct has not yet been inserted for the new head. A nested projection can therefore fall through to canonical aggregate projection against an uninitialized/nil head leaf, while a scalar name reference can read the wrong slot directly.

## Existing remediation precedent

setup_pattern_frame reserves future visible locals under synthetic scratch names. commit_pattern_frame later mutates Local.name and local_names to the source symbol only after successful pattern evaluation.

A virtual let can use the same metadata promotion approach:

    reserve private leaf region
    compile initializer into it
    promote head Local.name/local_names to source symbol
    publish ActiveVirtualProduct

No runtime move is required if the private destination already contains the final leaves.

## Broader consequence

This publication discipline should become the common primitive for T0147 product joins too. It is not merely a branch feature; it fixes the current direct-constructor virtual binding path.
