// area: classes
// spec: typing/type-tests.md §30; object-model.md §8
// status: PASS
// The metaclass-tower discriminator. A class is itself an object; its
// direct class is its own metaclass (not `Class` itself), but `Class` sits
// on the metaclass's superclass chain — so a class is a member of `Class`
// but its runtime class is not exactly `Class`.

class Point {}

class Probe {
  @class isClass(_ o: Object) -> Bool { o is Class }
}

System.print(Probe.isClass(Point))
System.print(Point.class === Class)
