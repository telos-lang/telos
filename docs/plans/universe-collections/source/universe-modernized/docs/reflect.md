# `universe.reflect`

This package contains reflection descriptors and query products for module,
package, and project identity; exports and metadata; dependency edges and
phases; type and callable signatures; structural products and sums; and
dynamic dispatch routes.

`TypingContext`, `TypingResult`, `TypeDescriptor`, and the route and metadata
descriptors are source-authored products. The package describes program
entities; their canonical identity remains tied to their owning declarations.

```telos
from universe.reflect import TypingContext, TypingResult, TypeDescriptor
```
