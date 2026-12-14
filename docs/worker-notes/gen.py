import os, sys, re, json, pathlib
os.environ["RICEMATH_SOLAR_LIB"] = os.path.abspath("target/release/libricemath_solar_capi.so")
sys.path.insert(0, 'python'); sys.path.insert(0, 'tools')
import pyrmathsolar as p
import check_pages as cp

BASE = cp.BASE
cat = pathlib.Path('docs/pages/functions.md').read_text()
old = pathlib.Path('docs/perl.md').read_text()
solar_pm = pathlib.Path('perl/lib/Math/RiceMath/Solar.pm').read_text()
exportable = set(re.findall(r'^(\w+) rm_solar_', solar_pm.split('our @EXPORT_PART3')[0], re.M))

fl_start = cat.index('## Number operations (`Float`)')
fn_part = cat[:fl_start] + '\n## end\n'
float_names = [m[1] for m in re.finditer(r'^### (\w+)\n', cat[fl_start:], re.M)]
intro = cat.split('## In plain words\n', 1)[1].split('## Words to know', 1)[0].strip()
words = '\n'.join(l.replace('as `f32` or `f64`', 'in single precision (32 bits) or double precision (64 bits)') for l l in cat.split('## Words to know\n', 1)[1].strip().split('\n\n', 1)[0].split('\n'))

SITE = "{ latitude => 40, longitude => -105, elevation => 1600, pressure => 835, temperature => 15, atmospheric_refraction => 0.5667 }"
pysite = p.Site(latitude=40, longitude=-105, elevation=1600, pressure=835, temperature=15, atmospheric_refraction=0.5667)
EX = {
 'cos_angle_of_incidence': '20, 180, 30, 170', 'relative_air_mass': '30', 'absolute_air_mass': '1.15, 101325',
 'extraterrestrial_irradiance': '172, 1367', 'haurwitz_ghi': '30', 'ineichen_perez': '30, 1.15, 3, 100, 1367',
 'clearness_index': '800, 30, 1367', 'erbs_diffuse_fraction': '0.5', 'erbs': '800, 30, 1367',
 'sandia_module_temperature': '800, 20, 2, -3.47, -0.0594', 'sandia_cell_temperature': '800, 20, 2, -3.47, -0.0594, 3',
 'faiman_temperature': '800, 20, 2, 25, 6.84', 'pvsyst_temperature': '800, 20, 2, 29, 0, 0.15, 0.9',
 'ross_temperature': '800, 20, 45', 'noct_simple_temperature': '800, 20, 45, 0.15, 0.9',
 'generic_linear_temperature': '800, 20, 2, 25, 6.84, 0.15, 0.9', 'boland_diffuse_fraction': '0.5, 8.6, 6.1',
 'boland': '800, 30, 1367, 8.6, 6.1', 'orgill_hollands_diffuse_fraction': '0.5', 'orgill_hollands': '800, 30, 1367',
 'closure_dni': '800, 100, 30', 'closure_ghi': '700, 100, 30', 'closure_dhi': '800, 700, 30',
 'clearsky_index': '600, 800, 2', 'tracker_ideal_rotation': '40, 100, 0, 180', 'profile_angle': '40, 100, 180',
 'masking_angle': '20, 0.4, 0.5', 'row_shaded_fraction': '30, 20, 0.4', 'masked_sky_view_factor': '20, 10',
 'tracker_rotation': '40, 100, 0, 180, 60, 0.4, 1', 'tracker_surface': '25, 0, 180', 'schlick_iam': '45',
 'ashrae_iam': '45, 0.05', 'martin_ruiz_iam': '45, 0.16', 'physical_iam': '45, 1.526, 4, 0.002',
 'sapm_iam': '45, [1, -0.002, 0.0003, -0.00001, 2e-7, -1e-9]', 'table_iam': '45, [0, 30, 60, 90], [1, 0.98, 0.9, 0]',
 'spa_geocentric': '$jd, 69', 'spa_topocentric': '$geo, $site', 'solar_position': '$jd, 69, $site',
 'sun_rise_transit_set': '$jd0, 69, $site', 'hour_angle': '18, -105, 1.7', 'analytic_sun_position': '40, 23.4, 15',
 'sunset_hour_angle': '40, 23.4', 'daily_extraterrestrial_horizontal': '40, 23.4, 1367', 'julian_day': '2024, 6, 21.5',
 'unix_to_julian_day': '1718971200', 'isotropic_sky_diffuse': '20, 100', 'ground_diffuse': '20, 800, 0.2',
 'beam_component': '20, 180, 30, 170, 700', 'hay_davies_sky_diffuse': '20, 180, 30, 170, 700, 100, 1367',
 'reindl_sky_diffuse': '20, 180, 30, 170, 700, 800, 100, 1367', 'klucher_sky_diffuse': '20, 180, 30, 170, 800, 100',
 'king_sky_diffuse': '20, 30, 800, 100',
}
jd = p.julian_day(2024, 6, 21.5); jd0 = p.julian_day(2024, 6, 21)
geo = p.spa_geocentric(jd, 69)

def pyval(name, args):
    a = args.replace('$jd0', repr(jd0)).replace('$jd', repr(jd))
    a = a.replace('$geo', 'geo').replace('$site', 'site')
    return eval(f'p.{name}({a})', {'p': p, 'geo': geo, 'site': pysite})

def fmt(v):
    return '%.6f' % v

def example(name):
    args = EX[name]
    qual = name if name in exportable else f'Math::RiceMath::Solar::{name}'
    imp = f'use Math::RiceMath::Solar qw({name});\n' if name in exportable else 'use Math::RiceMath::Solar ();\n'
    setup = ''
    if '$site' in args:
        setup += f'my $site = {SITE};\n'
    if '$jd0' in args:
        setup += 'my $jd0 = Math::RiceMath::Solar::julian_day( 2024, 6, 21 );\n'
    elif '$jd' in args:
        setup += 'my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );\n'
    if '$geo' in args:
        setup += 'my $geo = Math::RiceMath::Solar::spa_geocentric( $jd, 69 );\n'
    if '$jd' in args and '$jd0' not in args and name == 'spa_topocentric':
        pass
    r = pyval(name, args)
    if hasattr(r, '__dataclass_fields__'):
        fields = list(r.__dataclass_fields__)
        code = f'my $result = {qual}({args});\n' + ''.join(
            f'printf "{f}: %.6f\\n", $result->{{{f}}};\n' for f in fields)
        out = ''.join(f'{f}: {fmt(getattr(r, f))}\n' for f in fields)
    else:
        code = f'my $result = {qual}({args});\nprintf "%.6f\\n", $result;\n'
        out = fmt(r) + '\n'
    if name == 'spa_topocentric':
        setup = setup.replace('my $geo', 'my $geo')
    pre = 'use 5.020;\nuse strict;\nuse warnings;\n' + imp
    if name == 'spa_topocentric':
        setup = ('my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );\n' + setup.replace(
            'my $geo', 'my $geo') ) if '$jd' not in setup else setup
        # order: site, jd, geo
    return pre + '\n' + setup + code, out

def parse(body):
    d = {}
    for key in ('Inputs', 'Result', 'It fails when', 'Method'):
        m = re.search(r'\*\*' + key + r':\*\*(.*?)(?=\n\*\*(?:Inputs|Result|It fails when|Method|Example)|\Z)', body, re.S)
        d[key] = m[1].strip() if m else ''
    return d

def input_table(text, perl_name):
    rows = []
    for l in text.split('\n'):
        m = re.match(r'(\s*)- `(\w+)`:\s*(.*)', l)
        if not m:
            continue
        nested = bool(m[1])
        parts = [x.strip() for x in m[3].split(';')]
        unit = parts[0]
        meaning = parts[1] if len(parts) > 2 else ''
        limits = '; '.join(parts[2:]) if len(parts) > 2 else ('; '.join(parts[1:]))
        if len(parts) == 2:
            meaning, limits = parts[1], ''
        name = m[2]
        typ = 'Number'
        if name == 'site':
            typ = 'Hash reference'
        elif name == 'geocentric':
            typ = 'Hash reference'
        elif name in ('b', 'angles', 'values') and perl_name in ('sapm_iam', 'table_iam'):
            typ = 'Array reference of numbers'
        elif name == 'backtrack':
            typ = 'Number (0 or 1)'
        elif name in ('year', 'month') and perl_name == 'julian_day':
            typ = 'Integer'
        if nested:
            name = 'site.' + name if perl_name != 'spa_topocentric' or True else name
            typ = 'Number'
        rows.append((name, typ, unit, meaning, limits))
    return rows

def esc(s):
    return s.replace('|', '\\|')

def perl_result(name, res):
    return res

index = []
secs = []
for m in re.finditer(r'^### (\w+)\n(.*?)(?=^#{1,3} )', fn_part, re.M | re.S):
    name, body = m[1], m[2]
    plain = cp.plain(body)
    d = parse(body)
    f32 = name not in ('spa_geocentric', 'spa_topocentric', 'solar_position', 'sun_rise_transit_set',
                       'julian_day', 'unix_to_julian_day')
    qual = name if name in exportable else f'Math::RiceMath::Solar::{name}'
    argnames = re.findall(r'^\s*- `(\w+)`', d['Inputs'], re.M)
    if name in ('spa_topocentric', 'solar_position', 'sun_rise_transit_set'):
        argnames = [a for a in argnames if a not in ('latitude', 'longitude', 'elevation', 'pressure', 'temperature', 'atmospheric_refraction')]
    call = f'my $result = {qual}( ' + ', '.join('$' + a for a in argnames) + ' );'
    callf = f'`{name}_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.' if f32 else f'`{name}` has no single-precision call: it works in double precision only.'
    rows = input_table(d['Inputs'], name)
    table = '| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n' + '\n'.join(
        '| ' + ' | '.join('`%s`' % r[0] if i == 0 else esc(r[i]) for i in range(5)) + ' |' for r in rows)
    code, out = example(name)
    sec = f"""### `{name}`

- **In plain words:** {plain}

- **Call:**

  ```perl
  {call}
  ```

  {callf}
- **Inputs:** Perl numbers, in this order.

{table}

- **Result:** {d['Result']}
- **Errors:** {d['It fails when']} Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
{code}```

```text
{out}```

- **Method:** {d['Method']}
"""
    secs.append(sec)
    index.append(name)

# result type remark
perl_names = set(index)
omitted = ', '.join(float_names)
idx = '\n'.join(f'- [`{n}`](#{n.replace("_", "_")})' + ('' if n in exportable else ' (call it by its full name)') for n in index)
idx = '\n'.join(f'- [`{n}`](#{n})' for n in index)

rep = json.load(open('docs/validation-report.json'))
w64 = max(r['worst'] for r in rep if r['type'] == 'f64'); w32 = max(r['worst'] for r in rep if r['type'] == 'f32')
n64 = sum(r['rows'] for r in rep if r['type'] == 'f64'); n32 = sum(r['rows'] for r in rep if r['type'] == 'f32')
names64 = sorted({r['name'] for r in rep})

tech = old.split('## Why this route', 1)[1]
tech = '## Why this route' + tech
tech = re.sub(r'^## ', '### ', tech, flags=re.M)
# drop the old example (now in Quick start)
tech = tech.split('### Example')[0].rstrip() + '\n'
tech = tech.replace('](c-api.md)', '](' + BASE + 'docs/c-api.md)').replace('](../spec/)', '](' + BASE + 'spec/)')
tech = tech.replace('### API', '### Argument and result notes')

example_pl = pathlib.Path('perl/examples/example.pl').read_text()
exp_out = old.split('<!-- expected output of perl/examples/example.pl -->\n\n```text\n', 1)[1].split('```', 1)[0]

page = f"""# Math::RiceMath::Solar, for Perl
{cp.LANGUAGES}

{intro}

`Math::RiceMath::Solar` gives these calculations to Perl. The Rust core does the work. The Perl module calls it through a shared C library.

## Install

This module is in this repository only. It is not on CPAN. Build it from a checkout.

- **Needs:** Perl 5.20 or later, and the CPAN module FFI::Platypus 2.00 or later. The tests also need Test2::V0.
- **Platforms:** Linux and macOS. The Windows loader is not supported.
- **Build the C library** from the repository root:

```sh
cargo build --release -p ricemath-solar-capi
```

- **Run a program** with `-Iperl/lib`, so that Perl finds the module:

```sh
perl -Iperl/lib perl/examples/example.pl
```

- **Choose another library file.** The loader looks for `target/release/libricemath_solar_capi.so` on Linux and `target/release/libricemath_solar_capi.dylib` on macOS. To use another file, set `RICEMATH_SOLAR_LIB` to its absolute path before the first call.
- **Import line:** `use Math::RiceMath::Solar qw(erbs);`. The module exports nothing by default. Some functions are not exportable. Call them by their full name, for example `Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 )`. Each section below shows the right form.

## Quick start

This program gets five results. Then it makes one bad call and catches the error:

```perl
{example_pl}```

<!-- expected output of perl/examples/example.pl -->

```text
{exp_out}```

This shorter program shows only the error. A zenith of -1 degrees is not valid:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(relative_air_mass);

my $ok = eval {{ relative_air_mass(-1); 1 }};
if ( !$ok ) {{
    my $error = $@;
    printf "%s (%s)\\n", $error->field, $error->kind_name;
}}
```

```text
zenith (invalid_input)
```

## Functions

Every function takes positional arguments. Angles are in degrees. Irradiance is in W/m². Temperatures are in °C. Wind speed is in m/s. Heights are in metres. A function that returns several values returns a hash reference.

Most functions also have a single-precision call with the suffix `_f32`. It rounds the inputs to single precision (32-bit numbers) and gives a result that Perl shows as an ordinary number. Time and solar position functions work in double precision only.

Not in this language: {omitted}

The Perl module has no call for the number operations above. Use the operators and functions of Perl instead.

### Words to know

{words}

### Index

{idx}

{chr(10).join(secs)}
## Errors

When a call fails, the module throws an error object. Its class is a subclass of `Math::RiceMath::Solar::Error`:

- `Math::RiceMath::Solar::Error::InvalidInput`: an input breaks its rule.
- `Math::RiceMath::Solar::Error::NoValue`: the inputs are valid, but no finite result exists.
- `Math::RiceMath::Solar::Error::NullPointer`, `Panic` and `UnknownError`: faults inside the library. They are rare.
- `Math::RiceMath::Solar::Error::LibraryNotFound`: the shared library is missing. Its message names the default path and the `RICEMATH_SOLAR_LIB` setting.

Each native error object has these methods:

- `status`: the C code. The kind is in the low byte.
- `kind`, `kind_name`: the kind as a number and as text, for example `invalid_input` or `no_value`.
- `field`: the name of the input that failed. For a site, it names the field inside the site.
- `reason`: the cause, in words.
- `position`: the zero-based index of the argument, or `undef`.
- `expected`, `found`, `index`, `expected_value`, `found_value`: details. Each gives `undef` when the library has no such detail.

`LibraryNotFound` has a message but no native details. A wrong count of arguments or a wrong container type can raise an ordinary Perl error with no native details.

To catch an error, use `eval`. Copy `$@` at once. Check the class with `isa`. Throw again any error that you do not expect:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(masking_angle);

my $value = eval {{ masking_angle( 20, 2, 0.5 ) }};
if ( !defined $value ) {{
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Solar::Error');
    printf "%s, %s\\n", $error->kind_name, $error->field;
}}
else {{
    printf "%.6f\\n", $value;
}}
```

```text
invalid_input, gcr
```

## Number types

- A number you pass is a Perl number. The module sends it to the library as a double-precision number (64 bits).
- A `_f32` call rounds each input to a single-precision number (32 bits). Its results are single-precision values, shown as Perl numbers.
- A result that has several values is a hash reference. Its keys are the field names that each section gives.
- `backtrack` in `tracker_rotation` is a number: 0 means false and any other value means true.
- A site is a hash reference with six keys: `latitude`, `longitude`, `elevation`, `pressure`, `temperature` and `atmospheric_refraction`. A geocentric value is the hash reference that `spa_geocentric` returns.
- `sapm_iam` takes an array reference of six numbers. `table_iam` takes two array references of the same length.

## Accuracy

The Rust core does all calculations. The Perl results keep the exact bits of the C library results, including the `_f32` calls. A replay test checks this against native results.

The validation report of the core compares {n64} double-precision rows and {n32} single-precision rows with reference values. The references come from independent calculations, for example the mpmath library at 70 digits. The report covers 25 functions. It gives the error of each row as a multiple of the machine epsilon (the size of the smallest relative step of the number type) times the size of the values. The largest such error is {w64:.4g} for double precision and {w32:.4g} for single precision. This is not an error in degrees. It is not one bound for all inputs. Read the [validation report]({BASE}docs/validation-report.json).

## Release notes

Newest first. These notes list only what a Perl user can see.

- **Unreleased:** Perl users can build `Math::RiceMath::Solar` from a checkout. It has no package-registry release. It gives the Sun position, sunrise and sunset, clear-sky, split and combine, sloped panel, light entry loss and panel temperature functions that this page lists.

The full list of changes is in the [CHANGELOG]({BASE}CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

## Technical notes

{tech}
{cp.FOOTER}
"""
pathlib.Path('docs/perl.md').write_text(page)
print(len(page))
try:
    p.masking_angle( 20, 2, 0.5 ); print('NOERR')
except Exception as e:
    print(type(e), getattr(e,'field',None), getattr(e,'kind',None))
