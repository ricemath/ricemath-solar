# Solar for excel-xll

The user guide is [docs/excel-xll.md](../docs/excel-xll.md).

## Bulk interface boundary

`function_id`: The C identifier selects a native bulk dispatch entry. This XLL registers named, typed worksheet functions rather than a generic bulk dispatcher; a numeric C identifier is not a callable Excel function reference.

`call_stats`: The C call requires pointer arrays and a mutable rm_solar_bulk_stats record containing histogram and group pointers. XLOPER12 worksheet arguments contain values or cell ranges, with no ownership contract for a persistent native accumulator.

`stats_merge`: The C merge mutates a pointer-backed statistics record containing opaque running-summary state. XLOPER12 worksheet values have no native accumulator ownership or pointer representation; displayed summary cells are insufficient merge state.

## Version

`SOLAR.VERSION()` returns the C library version text, with no inputs.
