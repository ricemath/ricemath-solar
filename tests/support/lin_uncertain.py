"""A small offline caller type: first-order uncertain numbers on independent atoms."""

import math
from collections.abc import Callable
from typing import Self


def _nominal(o: "float | Lin") -> float:
    """Return the nominal of a value, or the number itself."""
    return o.nominal if isinstance(o, Lin) else o


class Lin:
    """Nominal plus linear terms on independent atoms; std_dev and covariance follow."""

    def __init__(
        self,
        nominal: float,
        terms: dict | None = None,
        *,
        covariant: bool = True,
    ) -> None:
        """Build a value from a nominal and a map of atom to (coefficient, sigma)."""
        self.nominal = float(nominal)
        self.terms = dict(terms or {})
        self.covariant = covariant

    @classmethod
    def atom(cls, nominal: float, sigma: float, *, covariant: bool = True) -> Self:
        """Build an independent atom with the given standard deviation."""
        out = cls(nominal, covariant=covariant)
        out.terms = {id(out): (1.0, sigma)}
        return out

    @property
    def std_dev(self) -> float:
        """Standard deviation of the linear form."""
        return math.sqrt(sum((c * s) ** 2 for c, s in self.terms.values()))

    def _combine(self, other: object, nominal: float, kb: float) -> "Lin":
        terms = dict(self.terms)
        for k, (c, s) in getattr(other, "terms", {}).items():
            terms[k] = (terms.get(k, (0.0, s))[0] + c * kb, s)
        return Lin(nominal, terms, covariant=self.covariant)

    def __add__(self, o: "float | Lin") -> "Lin":
        """Add a number or another value."""
        return self._combine(o, self.nominal + _nominal(o), 1.0)

    __radd__ = __add__

    def __sub__(self, o: "float | Lin") -> "Lin":
        """Subtract a number or another value."""
        return self._combine(o, self.nominal - _nominal(o), -1.0)

    def __rsub__(self, o: "float | Lin") -> "Lin":
        """Subtract this value from a number."""
        return (self * -1.0) + o

    def __mul__(self, k: float) -> "Lin":
        """Scale by a plain number."""
        terms = {a: (c * k, s) for a, (c, s) in self.terms.items()}
        return Lin(self.nominal * k, terms, covariant=self.covariant)

    __rmul__ = __mul__

    def __getattr__(self, name: str) -> Callable[["Lin"], float]:
        """Expose covariance only on covariant instances, so hasattr tells the types apart."""
        if name == "covariance" and self.__dict__.get("covariant", True):
            return self._covariance
        raise AttributeError(name)

    def _covariance(self, other: "Lin") -> float:
        return sum(
            c * other.terms[k][0] * s * s for k, (c, s) in self.terms.items() if k in other.terms
        )
