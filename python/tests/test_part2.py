"""Given the part 2 API, verify its public entry points before native replay."""

import pytest
import ricemath_solar as solar


@pytest.mark.parametrize("name", ["schlick_iam", "sun_rise_transit_set", "table_iam"])
def test_part2_exports(name: str) -> None:
    """Given the package, when inspected, then part 2 functions are callable."""
    assert callable(getattr(solar, name))
