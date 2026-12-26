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
- The same call can fill statistics of the results (Rust, C, Python, R, MATLAB, Fortran, Go, Java, JavaScript and C#; Ada, Perl, COBOL and Excel
  list the statistics as missing); see
  [Statistics in the same call](#statistics-in-the-same-call).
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

## Statistics in the same call

With a very large table you often want only an answer about the results, for example the
smallest, largest and mean cell temperature of a year (8760 hours, or 525600 minutes, for each
site). The call can give that answer in the same pass, and the result columns need not be stored.
`call_batch` and `call_array` take these optional keywords; the library does the calculation, never
a Python loop:

- `summary=True`: count, failed, mean, standard deviation, smallest and largest with their row.
- `limits=[...]`: the rows below and at or above each limit.
- `histogram=(low, high, bins)`: the count of each bin, and the rows below and above.
- `groups=[...]`: a group number for each row; each group has its own summary.
- `values=False` (`call_array`): statistics only; no result array is made. With `call_batch` give
  an empty list for the outputs.
- `first_row=N`: the number of the first row of this call in the whole file. Give the object of the
  earlier chunk as `statistics=` and the statistics continue over the chunks with whole-file row
  numbers. `merge` joins the objects of parts that ran in different threads.

### Statistics in R, MATLAB and Fortran

These three languages take the statistics as optional arguments of the bulk call that they have
already. The library calculates them in the same pass, never a loop in the slow language. They offer
`summary`, `limits`, `histogram`, `first_row` and `values` (not `groups` in this part), and a merge
function that joins the statistics of two parts. A call with none of them is as before.

- R: named arguments `bulk_call(name, inputs, summary = TRUE, limits = c(25, 40), histogram = c(20, 60, 8))`;
  the result list has the field `stats`; `bulk_stats_merge(a, b)` joins two.
- MATLAB: name-value arguments `[v, s, st] = ricemath_solar_bulk(name, a1, ..., 'Summary', true)`;
  `ricemath_solar_bulk_merge(a, b)` joins two.
- Fortran: the optional argument `stats` of `rm_solar_bulk_column`, prepared by
  `rm_solar_stats_setup`; `rm_solar_stats_merge(dst, src, status)` joins two.

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row
is counted and left out. A percentile from a histogram is a range between two bin edges. The method
and its sources are those of the Rust `call_batch_stats` (see the "Sources" line of the function in
`docs/pages/functions.md`). This example has one failed row. It prints `2 1 0 2`: the count of good
rows, the failed rows, the row of the largest value and the row of the smallest value. Then it
continues over a second chunk that starts at row 3:

<!-- example: statistics -->
```python
from array import array
import pyrmathsolar as p

const = [array("d", [20.0]), array("d", [45.0])]
ghi = array("d", [800.0, -1.0, 400.0])
status = array("i", [0] * 3)
s = p.call_batch("ross_temperature", [ghi, *const], [], status, summary=True)
print(s.summary.count, s.summary.failed, s.summary.max_row, s.summary.min_row)
assert (s.summary.count, s.summary.failed, s.summary.max_row, s.summary.min_row) == (2, 1, 0, 2)
more = array("d", [900.0])
p.call_batch("ross_temperature", [more, *const], [], array("i", [0]),
             summary=True, first_row=3, statistics=s)
assert (s.summary.count, s.summary.failed, s.summary.max_row) == (3, 1, 3)
```

## NumPy and pandas

`call_array(name, inputs)` takes lists, NumPy arrays and pandas columns and gives
`(results, status)`; with a statistics keyword it gives `(results, status, statistics)`. Install the extra with `pip install 'pyrmathsolar[numpy]'`. Without NumPy, the
call gives an `ImportError` that names the extra.

## Other languages

Each language below makes one call for a whole column. The function table, the status codes and
the rule for an input of length 1 are the same as in Rust, C and Python. A bad row has `NaN`
(`NA` in R), and the other rows are computed. Ada, Perl, COBOL and Excel do not have the bulk call
yet; their pages list it as missing.

### R

`bulk_call(name, inputs)` takes a list of numeric columns and gives a list with `value` and `status`.
One call goes to the C library.

```r
r <- bulk_call("ross_temperature", list(c(800, -1, 400), 20, 45))
# r$status is c(0, 1, 0); r$value[2] is NA
```

### MATLAB

`ricemath_solar_bulk(name, a1, a2, ...)` gives `[value, status]`. One call goes to the C library.

```matlab
[v, s] = ricemath_solar_bulk('ross_temperature', [800; -1; 400], 20, 45);
% s is [0; 1; 0]; v(2) is NaN
```

### Go

`BulkCall(name, inputs, out, status)` is in the pure Go package (40 of the 48 functions). The
subpackage `solarcgo` has the same call with all 48 functions and one C call for the column.

```go
out, status := make([]float64, 3), make([]int32, 3)
err := solarcgo.BulkCall("ross_temperature", [][]float64{{800, -1, 400}, {20}, {45}}, out, status)
```

Go has no optional parameters, so the statistics have a second function in `solarcgo`:
`BulkCallStats(name, inputs, out, status, &BulkStatsOptions{...})`. `BulkCall` does not change. The
options value has the fields `Summary`, `Limits`, `Histogram`, `Groups`, `GroupIDs` and `FirstRow`. The
result has the named fields `Summary`, `Limits`, `Histogram` and `Groups`. The C library calculates them
in the same pass. `MergeBulkStats(dst, src)` joins the statistics of two parts. An options value that asks
for nothing gives the result of `BulkCall`.

```go
st, err := solarcgo.BulkCallStats("ross_temperature", cols, out, status,
	&solarcgo.BulkStatsOptions{Summary: true, Limits: []float64{40}})
fmt.Println(st.Summary.Count, st.Summary.Mean, st.Limits[0].Below)
```

### JavaScript (WebAssembly)

`module.bulk(name, inputs)` takes `Float64Array` columns (or any array of numbers) and gives
`{values: Float64Array, status: Int32Array}`. The call into the WebAssembly module for the
calculation is made one time for the whole column. An unknown name, a function without a bulk form
or a wrong length throws a `SolarError` with the status `BAD_CALL`.

```js
const {values, status} = module.bulk("ross_temperature", [Float64Array.of(800, -1, 400), [20], [45]]);
// status is Int32Array [0, 1, 0]; values[1] is NaN
```

For statistics, give an options object as the third argument:
`module.bulk(name, inputs, {summary, limits, histogram, groups, groupIds, firstRow})`. A call with no
options object is as before, and an options object that asks for nothing gives the same result. The result
has a field `stats` with the named fields `summary`, `limits`, `histogram` and `groups`. The WebAssembly
module calculates them in the same pass. `module.mergeStats(first, second)` joins the statistics of two parts,
and `module.freeStats(stats)` frees the module memory of a result. The statistics describe the results of the
formula only.

```js
const r = module.bulk("ross_temperature", [ghi, [20], [45]], {summary: true, limits: [40]});
console.log(r.stats.summary.count, r.stats.summary.mean, r.stats.limits[0].below);
```

### Java

`Bulk.call(name, inputs, out, status)` makes one call of the C library for the column.

```java
double[] out = new double[3];
int[] status = new int[3];
Bulk.call("ross_temperature", new double[][] {{800, -1, 400}, {20}, {45}}, out, status);
```

Java has no optional parameters, so the statistics have a second method:
`Bulk.callStats(name, inputs, out, status, options)`. `Bulk.call` does not change. The options value is a
`Bulk.StatsOptions` (`summary`, `limits`, histogram edges and bins, `groups`, `groupIds`, `firstRow`;
`StatsOptions.none()` asks for nothing and gives the result of `Bulk.call`). The result is a `Bulk.Stats`
with the named fields `summary()`, `limits()`, `histogramCounts()` and `groups()`. The C library calculates
them in the same pass. `Bulk.merge(first, second)` joins the statistics of two parts.

```java
Bulk.Stats st = Bulk.callStats("ross_temperature", cols, out, status,
    new Bulk.StatsOptions(true, new double[] {40}, 0, 0, 0, 0, null, 0));
long count = st.summary().count();
```

### C#

`Bulk.Call(name, inputs, output, status)` makes one call of the C library for the column.

```csharp
var output = new double[3];
var status = new int[3];
Bulk.Call("ross_temperature", [[800, -1, 400], [20], [45]], output, status);
```

The same call has optional named parameters for statistics: `summary`, `limits`, `histogram`, `groups`,
`groupIds` and `firstRow`. A call with none of them is as before. With one of them, the call gives a
`BulkStats` with the named fields `Summary`, `Limits`, `Histogram` and `Groups`; the C library calculates them
in the same pass. `Bulk.Merge(first, second)` joins the statistics of two parts.

```csharp
var st = Bulk.Call("ross_temperature", [[800, -1, 400], [20], [45]], output, status, summary: true, limits: [40.0]);
Console.WriteLine($"{st!.Summary!.Count} {st.Summary.Mean} {st.Limits[0].Below}");
```

### Fortran

`rm_solar_bulk_column` of the module `ricemath_solar_bulk` makes one call of the C library.

```fortran
use ricemath_solar_bulk
call rm_solar_bulk_column('ross_temperature', cols, out, codes, status)
```

See the page of each language for the full argument list.
