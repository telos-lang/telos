// area: classes
// spec: typing/type-tests.md §29.2
// status: PASS
// Overriding the ordinary `is(_)` method changes only explicit `.is(_)`
// sends. The `is` / `is not` type test is compiler-owned membership and
// ignores the override, so flow refinement stays sound.

class Drawable {}

class Shape {
  is(_ cls: Dynamic) -> Bool {
    (cls == Drawable).ifTrue || { return true }
    return super.is(cls)
  }
}

class Probe {
  @class drawable(_ o: Object) -> Bool { o is Drawable }
  @class notDrawable(_ o: Object) -> Bool { o is not Drawable }
}

let s = Shape.new()
System.print(Probe.drawable(s))
System.print(Probe.notDrawable(s))
System.print(s.is(Drawable))
System.print(s.is(Shape))
