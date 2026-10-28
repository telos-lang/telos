// area: classes
// spec: typing/type-tests.md §17.2
// status: NEGATIVE
// `Dynamic` is a checking boundary, not a set of values, so it is not a membership target.

class Probe {
  @class f(_ o: Object) -> Bool { o is Dynamic }
}
System.print(Probe.f(3))
