// area: classes
// spec: typing/type-tests.md §3.4
// status: PASS
// `is not` is a negation flag on the compiler-owned type test, not a `.not`
// wrap over an `is` send. The explicit `.is(_)` / `.is!(_)` forms remain
// ordinary Object methods; their negation is an ordinary `.not` send.

System.print(3 is not Number) // false
System.print(3 is not Int) // false
System.print(3 is not String) // true

System.print(3.is(Number).not) // false
System.print(3.is!(Number).not) // true
System.print(3.is(Int).not) // false
System.print(3.is!(Int).not) // false

System.print(3.is("str").not) // true
System.print(3.is!("str").not) // true
System.print(3.is(4).not) // true
System.print(3.is!(4).not) // true
