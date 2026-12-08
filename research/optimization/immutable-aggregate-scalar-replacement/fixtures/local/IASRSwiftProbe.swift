public struct Point {
    public let x: Int
    public let y: Int
    public init(_ x: Int, _ y: Int) { self.x = x; self.y = y }
}
public struct Outer {
    public let point: Point
    public let z: Int
    public init(_ point: Point, _ z: Int) { self.point = point; self.z = z }
}
public final class Ref {
    public let n: Int
    public init(_ n: Int) { self.n = n }
}
public struct RefPair {
    public let a: Ref
    public let b: Ref
    public init(_ a: Ref, _ b: Ref) { self.a = a; self.b = b }
}
@inline(never)
public func produce(_ x: Int, _ y: Int) -> Point { Point(x, y) }
public func local(_ x: Int, _ y: Int) -> Int {
    let p = Point(x, y)
    return p.x &+ p.y
}
public func nested(_ x: Int, _ y: Int, _ z: Int) -> Int {
    let p = Outer(Point(x, y), z)
    return p.point.y &+ p.z
}
public func join(_ flag: Bool, _ x: Int, _ y: Int) -> Int {
    let p = flag ? Point(x, y) : Point(y, x)
    return p.x
}
public func loop(_ count: Int, _ x: Int, _ y: Int) -> Int {
    var p = Point(x, y)
    var i = 0
    while i < count {
        p = Point(p.x &+ p.y, p.y &+ 1)
        i &+= 1
    }
    return p.x
}
public func consume(_ x: Int, _ y: Int) -> Int {
    let p = produce(x, y)
    return p.x &+ p.y
}
public func borrowedField(_ a: Ref, _ b: Ref) -> Int {
    let pair = RefPair(a, b)
    return pair.a.n
}
public func ownedField(_ a: Ref, _ b: Ref) -> Ref {
    let pair = RefPair(a, b)
    return pair.a
}
@inline(never)
public func opaque(_ p: Point) -> Point { p }
public func boundary(_ x: Int, _ y: Int) -> Int {
    opaque(Point(x, y)).x
}
