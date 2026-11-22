```telos
//! fib.telos
fn module(_ n: Int) -> Int =
    if n <= 1 then n else fib(n - 1) + fib(n - 2)

fn module(0) = 0
fn module(1) = 1
```

```telos
//! main.telos
import fib
fib(20)
```