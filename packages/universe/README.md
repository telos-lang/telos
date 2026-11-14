# Universe

`universe` is Telos's canonical builtin package. Its manifest names the
package and namespace `universe`; authored source is under [`src/`](src/).

The root module exposes core values and re-exports selected APIs from its
package modules. Import a type from the module that owns it:

```telos
from universe.collection import List, Map
from universe.iteration import Iter, Iterate
from universe.text import StringBuilder
from universe.time.calendar import Date
```

[`docs/README.md`](docs/README.md) indexes package documentation and the
source map. The canonical identity and ownership rules are specified in
[`docs/specs/universe.md`](../../docs/specs/universe.md).
