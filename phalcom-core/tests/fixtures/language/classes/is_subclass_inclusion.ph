// area: classes
// spec: typing/type-tests.md §9, §30
// status: PASS
// Nominal membership is subclass-inclusive: a `Dog` is an `Animal`. Exact
// class identity (`value.class === C`) is not. The runtime test walks the
// class ancestry without dispatch, so it holds behind a wider static type.

class Animal {}
class Dog is Animal {}

class Probe {
  @class isAnimal(_ a: Object) -> Bool { a is Animal }
  @class isDog(_ a: Animal) -> Bool { a is Dog }
  @class notDog(_ a: Animal) -> Bool { a is not Dog }
}

let d = Dog.new()
System.print(Probe.isAnimal(d))
System.print(d.class === Animal)
System.print(Probe.isDog(d))
System.print(Probe.notDog(d))
System.print(Probe.isDog(Animal.new()))
System.print(d.class === Dog)
System.print(Probe.isAnimal(3))
