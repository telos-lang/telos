/// A named group of explicitly registered test cases.
///
/// Registration only records the case; nothing runs until a `Harness` that
/// has this suite registered is run.
class Suite {
  _name: String
  mut _names: List<String>
  mut _bodies: List<() -> Unit>
  mut _skips: List<String>

  /// Creates an empty suite.
  @constructor
  new(_ name: String) {
    _name = name
    _names = List<String>.new()
    _bodies = List<() -> Unit>.new()
    _skips = List<String>.new()
  }

  /// The suite name used in reports.
  name -> String { _name }

  /// The number of registered cases, skipped ones included.
  size -> Int { _names.size }

  /// Registers a case; its body fails by raising an error.
  case(_ name: String, _ body: () -> Unit) -> Unit {
    _names.append(name)
    _bodies.append(body)
    _skips.append("")
  }

  /// Registers a case that is reported as skipped and never run.
  skip(_ name: String, reason: String) -> Unit {
    _names.append(name)
    _bodies.append(|| { })
    _skips.append(reason)
  }

  /// The name of the case at `index`.
  nameAt(_ index: Int) -> String { _names[index] }

  /// The body of the case at `index`.
  bodyAt(_ index: Int) -> () -> Unit { _bodies[index] }

  /// The skip reason of the case at `index`, empty when it runs.
  skipReasonAt(_ index: Int) -> String { _skips[index] }
}

export Suite
