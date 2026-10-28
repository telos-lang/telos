// area: classes
// spec: typing/type-tests.md §11, §35.4
// status: NEGATIVE
// A symbolic type parameter has no runtime witness here, so runtime membership cannot be decided.

class Probe {
  @class f<X>(_ o: Object) -> Bool { o is X }
}
System.print(Probe.f(3))
