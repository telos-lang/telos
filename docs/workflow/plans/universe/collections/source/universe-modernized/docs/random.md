# `universe.random`

This package provides the `Generator` protocol, the reproducible
`Xoshiro256PlusPlus` generator, and sampling distributions including
`UniformInt` and `Bernoulli`. `SecureRandom` obtains random bytes from the host
operating system and reports entropy failures through `EntropyError`.

```telos
from universe.random import Generator, Xoshiro256PlusPlus, UniformInt, SecureRandom
```
