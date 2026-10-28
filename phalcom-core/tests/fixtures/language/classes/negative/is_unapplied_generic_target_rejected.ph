// area: classes
// spec: typing/type-tests.md §4.2, §35.1
// status: NEGATIVE
// The target must be a proper Type; an unapplied type constructor has kind (Type) -> Type.

class Probe {
  @class f(_ o: Object) -> Bool { o is List }
}
System.print(Probe.f(3))
