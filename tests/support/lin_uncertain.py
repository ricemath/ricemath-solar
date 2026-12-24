"""A small offline caller type: first-order uncertain numbers on independent atoms."""

import math


class Lin:
    """Nominal plus linear terms on independent atoms; std_dev and covariance follow."""

    def __init__(self, nominal, terms=None, covariant=True):
        self.nominal = float(nominal)
        self.terms = dict(terms or {})
        self.covariant = covariant

    @classmethod
    def atom(cls, nominal, sigma, covariant=True):
        out = cls(nominal, covariant=covariant)
        out.terms = {id(out): (1.0, sigma)}
        return out

    @property
    def std_dev(self):
        return math.sqrt(sum((c * s) ** 2 for c, s in self.terms.values()))

    def _combine(self, other, nominal, kb):
        terms = dict(self.terms)
        for k, (c, s) in getattr(other, "terms", {}).items():
            terms[k] = (terms.get(k, (0.0, s))[0] + c * kb, s)
        return Lin(nominal, terms, self.covariant)

    def __add__(self, o):
        return self._combine(o, self.nominal + getattr(o, "nominal", o), 1.0)

    __radd__ = __add__

    def __sub__(self, o):
        return self._combine(o, self.nominal - getattr(o, "nominal", o), -1.0)

    def __rsub__(self, o):
        return (self * -1.0) + o

    def __mul__(self, k):
        terms = {a: (c * k, s) for a, (c, s) in self.terms.items()}
        return Lin(self.nominal * k, terms, self.covariant)

    __rmul__ = __mul__

    def __getattr__(self, name):
        # covariance exists only on covariant instances, so hasattr tells the caller type apart
        if name == "covariance" and self.__dict__.get("covariant", True):
            return self._covariance
        raise AttributeError(name)

    def _covariance(self, other):
        return sum(
            c * other.terms[k][0] * s * s for k, (c, s) in self.terms.items() if k in other.terms
        )
