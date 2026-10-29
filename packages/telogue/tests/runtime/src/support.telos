//! Assertion helpers shared by the runtime conformance modules.

/// Minimal assertions used by the standalone runtime fixture modules.
class Test {
  /// Raises a fixture failure when the condition is false.
  @class
  expect(_ condition: Bool, _ message: String) {
    if not condition {
      throw Error.new("test failure: \(message)")
    }
    ()
  }

  /// Raises a fixture failure including both unequal values.
  @class
  expectEqual(_ actual: Object, _ expected: Object) {
    if actual != expected {
      throw Error.new("test failure: expected \(expected), got \(actual)")
    }
    ()
  }

  /// Prints the completion marker for one fixture module.
  @class
  pass(_ name: String) {
    System.print("ok: \(name)")
    ()
  }
}

export Test
