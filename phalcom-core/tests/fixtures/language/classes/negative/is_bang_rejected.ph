// area: classes
// spec: typing/type-tests.md §3.5
// status: NEGATIVE
// `is!` is not a type-test operator; exact class identity is `value.class === C`.

System.print(3 is! Int)
