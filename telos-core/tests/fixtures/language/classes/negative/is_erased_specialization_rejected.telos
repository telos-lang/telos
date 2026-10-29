// area: classes
// spec: typing/type-tests.md §10.3, §35.5
// status: NEGATIVE
// A runtime-dependent test against an applied generic needs specialization evidence the value does not carry.

class Probe {
  @class f(_ o: Object) -> Bool { o is List<Int> }
}
System.print(Probe.f(3))
