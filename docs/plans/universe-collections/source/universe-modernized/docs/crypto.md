# `universe.crypto`

The package exports `SHA1`, a source-authored SHA-1 implementation. It does
not contain the deterministic or operating-system random generators; those
are in [`universe.random`](random.md).

```telos
from universe.crypto import SHA1
```

SHA-1 is useful for compatibility formats such as UUID version 5. It is not a
general collision-resistant security primitive.
