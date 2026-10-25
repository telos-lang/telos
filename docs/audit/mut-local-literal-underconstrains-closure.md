# An unannotated `let mut` integer local that is assigned in a nested block under-constrains its closure

**Status:** open. Worked around in `packages/parse/tests/clients/dsl-test.ph` by annotating the locals.

## Symptom

A generic call whose closure argument ends in such a local gets no call specialization. The program then fails at run time with `internal error: no active conformance target for requirement ... Source.size`, because the callee's frame has an empty conformance environment. No diagnostic is shown.

## Minimal reproducer

```
import parse_tests.support.test as Testing
from parse.run import Parse
from parse.source.text_source import TextSource
from parse.text import Text

let g1 = Text.asciiDigit.many1.map |bytes| {
  let mut i = 0
  if i < 0 { i = 1 }
  i
}
System.print(Testing.Test.show(Parse.runAll(g1, TextSource.new("12"))))
```

Annotating the local (`let mut i: Int = 0`) makes it pass. A straight-line `i = i + 1` and an `if` that does not assign also pass, so the trigger is an assignment inside a nested block.

## Where it shows

`check_call` in `phalcom-semantic/src/checker/call.rs` reports `Underconstrained` for the `map` call, so `publish_call_specialization` is never reached and `call_environment_recipes` has no entry for the enclosing generic calls.

## Not yet done

The checker should default the literal when the flow join of the assignment settles, or give the nested-block assignment the local's declared type.
