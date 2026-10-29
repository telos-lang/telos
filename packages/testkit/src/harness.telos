from .suite import Suite

/// Runs explicitly registered suites and reports each case to `archon test`.
///
/// Every case produces one record line: a `##archon-test` marker followed by
/// tab-separated kind (`pass`, `fail`, `skip`), suite, case, and message.
/// Anything the cases print themselves is ordinary program output.
class Harness {
  mut _suites: List<Suite>

  /// Creates a harness with nothing registered.
  @constructor
  new() {
    _suites = List<Suite>.new()
  }

  /// Registers a suite; suites run in registration order.
  register(_ suite: Suite) -> Unit {
    _suites.append(suite)
  }

  /// Runs every registered case once, in order, and reports each.
  run -> Unit {
    let mut suiteIndex = 0
    while suiteIndex < _suites.size {
      let suite = _suites[suiteIndex]
      let mut caseIndex = 0
      while caseIndex < suite.size {
        self.runCase(suite, caseIndex)
        caseIndex = caseIndex + 1
      }
      suiteIndex = suiteIndex + 1
    }
  }

  private runCase(_ suite: Suite, _ index: Int) -> Unit {
    let name = suite.nameAt(index)
    let skipReason = suite.skipReasonAt(index)
    if skipReason != "" {
      self.report("skip", suite, name, skipReason)
      return
    }
    let mut failure = ""
    let mut failed = false
    try {
      suite.bodyAt(index).call()
    } catch error {
      failed = true
      failure = error.message
    }
    if failed {
      self.report("fail", suite, name, failure)
    } else {
      self.report("pass", suite, name, "")
    }
  }

  private report(_ kind: String, _ suite: Suite, _ name: String, _ message: String) -> Unit {
    System.print("##archon-test\t" + kind + "\t" + suite.name + "\t" + name + "\t" + message)
  }
}

export Harness
