"""Generic callable result mapping using a parameter specification.

Unlike dynamic mediation, the combinator retains the parameter list and
result index of an ordinary callable. Overload-family inference is qualified
separately, rather than assumed to work identically across checkers.
"""

from collections.abc import Callable

from aegis.domain import Pair


def replicate_callable[**P, R](
    primary: Callable[P, R], secondary: Callable[P, R]
) -> Callable[P, Pair[R]]:
    """Map a callable's result into a pair, evaluating primary before secondary."""

    def replicated(*args: P.args, **kwargs: P.kwargs) -> Pair[R]:
        return Pair(primary(*args, **kwargs), secondary(*args, **kwargs))

    return replicated
