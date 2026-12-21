# `universe.feature`

This package defines `OffBehavior<R>`, the policy used when a feature flag is
disabled. `Raise` reports the disabled feature, `Fallback` invokes an
alternative selector, and `Skip` returns a supplied default value.

```telos
from universe.feature import OffBehavior
```
