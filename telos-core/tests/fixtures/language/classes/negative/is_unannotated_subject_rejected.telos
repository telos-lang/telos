// area: classes
// spec: typing/type-tests.md §4.1, §35.2
// status: NEGATIVE
// A type test is not an inference escape hatch: the subject needs a completed static type.

class Probe {
  @class f(o) -> Bool { o is Int }
}
System.print(Probe.f(3))
