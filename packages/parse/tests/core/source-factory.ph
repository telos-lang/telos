// Heap-lifetime fixture for the list-source snapshot suite. The native
// GC integration test in phalcom-core drives `SourceFactory` directly.
import parse_tests.support.test as Testing
from parse.core.cursor import Cursor
from parse.run import Parse
from parse.source.list_source import ListSource

data Token {
  Integer(_ value: Int)

  Text(_ value: String)
}

// Only the returned source escapes; the caller's List is no longer reachable.
// The String payload makes the Array -> Slice -> element tracing path observable
// after a collection cycle as well as through parser execution.
class SourceFactory {
  @class
  sourceWithHeapToken -> ListSource<Token> {
    let caller = List<Token>.new()
    caller.append(Token::Text("retained through ListSource Slice owner"))
    ListSource<Token>.new(caller)
  }

  // Invoked by the native integration test after collecting the caller List.
  @class
  verifyStrings(_ source: ListSource<String>) -> Bool {
    let cursor = Cursor.new(source, 0)
    Testing.Test.expect(cursor.current == Some("first heap token"), "post-GC cursor reads the first token")
    Testing.Test.expect(cursor.advance.current == Some("second heap token"), "post-GC cursor reads the second token")
    let first = ListSource<String>.satisfy("first") |value| { value == "first heap token" }
    let second = ListSource<String>.satisfy("second") |value| { value == "second heap token" }
    Testing.Test.expectEqual(Testing.Test.show(Parse.runAll(first.then(second), source)), "ok:second heap token")
    true
  }
}

export Token, SourceFactory
