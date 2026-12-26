# Calculate a large table with one bulk call

Use a bulk call when you have a table with many rows and want one call, not one call for each row.
A typical use is sun position, irradiance and cell temperature for each time step: one year has
8760 hours, or 525600 minutes, for each site.

In Rust the call is `ricemath_solar::bulk::call_batch`. In C it is `rm_solar_bulk_call`. In Python
it is `call_batch(function, inputs, outputs, row_status)` for any buffer, and
`call_array(name, inputs)` for lists, NumPy arrays and pandas columns. The Python loop costs far
more than the formula: see [the benchmarks](../benchmarks.md) for the measured numbers of this
project.

## Facts

- A bulk call has no formula of its own. Each row uses the plain function of the same name.
  The sources of that function are on its "Sources" line in [the function reference](../pages/functions.md).
- An input of length 1 is used for every row. All other inputs have one value for each row.
- A bad row does not stop the call. Its results are `NaN` and its status is not 0.
- A caller can cut the rows into parts and calculate them on many threads.
- NumPy is an optional extra, and only `call_array` needs it. `call_batch` works with `array.array`.

## Status codes

| Code | Meaning |
|---|---|
| 0 | the row has a value |
| 1 | an input of the row is not valid |
| 2 | the inputs are valid but there is no value |
| 3 | any other kind of error (kept for a later version) |

## Examples

The gate runs each example below (`tests/test_bdd_bulk_docs.py`). Each one needs the C library
(`RICEMATH_SOLAR_LIB`) and stops with an error if a check fails.

### One column

Cell temperature (Ross) for a column of irradiance values:

<!-- example: one-column -->
```python
from array import array
import pyrmathsolar as p

ghi = array("d", [800.0, 600.0, 400.0])
out, status = array("d", [0.0] * 3), array("i", [0] * 3)
p.call_batch("ross_temperature", [ghi, array("d", [20.0] * 3), array("d", [45.0] * 3)], [out], status)
assert list(status) == [0, 0, 0]
assert out[0] == p.ross_temperature(800.0, 20.0, 45.0)
```

### One constant input

An input of length 1 is used for every row, so the air temperature and the rating are given once:

<!-- example: constant-input -->
```python
from array import array
import pyrmathsolar as p

ghi = array("d", [800.0, 600.0, 400.0])
out, status = array("d", [0.0] * 3), array("i", [0] * 3)
p.call_batch("ross_temperature", [ghi, array("d", [20.0]), array("d", [45.0])], [out], status)
assert [out[r] for r in range(3)] == [p.ross_temperature(g, 20.0, 45.0) for g in ghi]
```

### Failed rows

A bad row has `NaN` and a status that is not 0. The other rows are not changed:

<!-- example: failed-rows -->
```python
import math
from array import array
import pyrmathsolar as p

ghi = array("d", [800.0, -1.0, 400.0])
out, status = array("d", [0.0] * 3), array("i", [9] * 3)
p.call_batch("ross_temperature", [ghi, array("d", [20.0]), array("d", [45.0])], [out], status)
assert list(status) == [0, 1, 0]
assert math.isnan(out[1])
assert out[2] == p.ross_temperature(400.0, 20.0, 45.0)
```

### Chunks of a large file

Read a large file in parts, call one part at a time and keep the memory small. This example makes
its own small data file in a temporary directory:

<!-- example: large-file-chunks -->
```python
import tempfile
from array import array
from pathlib import Path
import pyrmathsolar as p

rows, chunk = 1000, 256
values = array("d", [100.0 + r % 900 for r in range(rows)])
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / "ghi.bin"
    path.write_bytes(values.tobytes())
    joined = array("d")
    with path.open("rb") as file:
        while True:
            part = array("d")
            try:
                part.fromfile(file, chunk)
            except EOFError:
                pass  # the last part is shorter
            if not part:
                break
            out, status = array("d", [0.0] * len(part)), array("i", [0] * len(part))
            cols = [part, array("d", [20.0]), array("d", [45.0])]
            p.call_batch("ross_temperature", cols, [out], status)
            joined.extend(out)
assert len(joined) == rows
assert joined[999] == p.ross_temperature(values[999], 20.0, 45.0)
```

### Threads

Cut the rows into parts and give each part to a thread. The lock of the interpreter is released
during the call, so the parts run at the same time. Each row depends only on its own inputs, so the
joined result is equal to one call:

<!-- example: threads -->
```python
from array import array
from concurrent.futures import ThreadPoolExecutor
import pyrmathsolar as p

rows = 1000
ghi = array("d", [100.0 + r % 900 for r in range(rows)])
const = [array("d", [20.0]), array("d", [45.0])]

def run(part):
    out, status = array("d", [0.0] * len(part)), array("i", [0] * len(part))
    p.call_batch("ross_temperature", [part, *const], [out], status)
    return list(out)

whole = run(ghi)
with ThreadPoolExecutor(max_workers=4) as pool:
    parts = list(pool.map(run, [ghi[i : i + 250] for i in range(0, rows, 250)]))
assert [v for part in parts for v in part] == whole
```

## NumPy and pandas

`call_array(name, inputs)` takes lists, NumPy arrays and pandas columns and gives
`(results, status)`. Install the extra with `pip install 'pyrmathsolar[numpy]'`. Without NumPy, the
call gives an `ImportError` that names the extra.
