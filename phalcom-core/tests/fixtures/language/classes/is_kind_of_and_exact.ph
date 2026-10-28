// area: classes
// spec: typing/type-tests.md §2.2, §30
// status: PASS
// `is` is semantic membership: `3` is an `Int`, and `Int <: Number`, so
// `3 is Number` holds. Exact runtime-class identity is `value.class === C`,
// not a second type-test operator. The explicit `.is(_)` / `.is!(_)` Object
// methods keep their ordinary behavior, including a non-class argument
// answering `false`.

System.print(3 is Number) // true
System.print(3.class === Number) // false
System.print(3 is Int) // true
System.print(3.class === Int) // true

System.print(3.is(Number)) // true
System.print(3.is!(Number)) // false
System.print(3.is(Int)) // true
System.print(3.is!(Int)) // true

System.print(3.is("str")) // false
System.print(3.is!("str")) // false
System.print(3.is(4)) // false
System.print(3.is!(4)) // false
