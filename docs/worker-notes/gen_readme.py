"""Build README.md and the tested example copies. Run from the repository root."""
import json, pathlib, re, sys
sys.path.insert(0, "docs/worker-notes")
sys.path.insert(0, "tools")
import check_pages as cp
from sigs import sigs
from ex_data import EX, FL

BASE = cp.BASE
SIG = sigs()
OLD = pathlib.Path("docs/worker-notes/old_README.md").read_text()
CAT = pathlib.Path("docs/pages/functions.md").read_text()
OUT = {}
if pathlib.Path("docs/worker-notes/outputs.json").exists():
    OUT = {int(k): v for k, v in json.loads(pathlib.Path("docs/worker-notes/outputs.json").read_text()).items()}


def absolute(text):
    return re.sub(r"\]\((?!https?://|#)([^)]+)\)", lambda m: "](" + BASE + m[1] + ")", text)


old_sections = {m[1]: m[2] for m in re.finditer(r"^## ([^\n]+)\n(.*?)(?=^## |\Z)", OLD, re.M | re.S)}
table = old_sections["Find a function by quantity"]
root_names = re.findall(r"^\| `(\w+)` \|", table, re.M)
index_text = re.sub(r"^\| `(\w+)` \|", lambda m: f"| [`{m[1]}`](#{m[1]}) |", table, flags=re.M)
index_text = absolute(index_text.replace("This table lists every function that [the crate root](src/lib.rs) re-exports.",
                                         "This table lists every function that [the crate root](src/lib.rs) re-exports and links each name to its section."))
module_text = absolute(old_sections["Reach the other functions by module path"].replace(
    "See [PLAN.md](PLAN.md) and [spec/](spec/) for their\nunits, ranges and citations.",
    "Each one has its own section below."))
errors_text = absolute(old_sections["Errors"])
number_text = absolute(old_sections["Number types"])
guides = absolute(old_sections["What you can calculate"])

intro = CAT.split("## In plain words\n", 1)[1].split("## Words to know", 1)[0].strip()
cat_secs = {cp.normal(n): (n, b) for n, b in cp.sections(CAT)}
order = [n for n, _ in cp.sections(CAT)]


def fields(body):
    parts = re.split(r"\*\*(Inputs|Result|It fails when|Method):\*\*", body)
    d = {parts[i]: parts[i + 1].strip() for i in range(1, len(parts) - 1, 2)}
    d["plain"] = cp.plain(body)
    return d


def params(sig):
    inner = sig.split("(", 1)[1].rsplit(")", 1)[0] if "(" in sig else ""
    if sig.startswith("pub fn") and "<" in sig.split("(")[0]:
        inner = sig.split(")", 1)[0].split("(", 1)[1] if False else inner
    out = {}
    for p in [x.strip() for x in inner.split(", ") if x.strip()]:
        if ":" in p:
            n, t = p.split(":", 1)
            out[n.strip()] = t.strip()
        else:
            out[p] = "Self"
    return out


def tname(t):
    t = t.replace("T", "`f32` or `f64`") if t == "T" else f"`{t}`"
    return t.replace("`Self`", "`f32` or `f64`")


def inputs_table(name, f, sig):
    pt = params(sig.rstrip(";"))
    text = f["Inputs"]
    items = re.findall(r"^- `(\w+)`: (.*)$", text, re.M)
    if not items:
        items = re.findall(r"`(\w+)`: (.*?)(?=; `|\Z)", text.replace("\n", " "))
    rows = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for n, rest in items:
        parts = [p.strip() for p in rest.split("; ")]
        unit = parts[0]
        meaning = parts[1] if len(parts) > 1 else parts[0]
        limits = "; ".join(parts[2:]) if len(parts) > 2 else "see the meaning"
        ty = tname(pt.get(n, "T"))
        rows.append(f"| `{n}` | {ty} | {unit.rstrip('.')} | {meaning.rstrip('.')} | {limits.rstrip('.')} |")
    return "\n".join(rows)


FIELD_TABLES = {
 "spa_geocentric": "`Geocentric` has these `f64` fields. Angles are in degrees, `radius_vector` is in AU and `equation_of_time` is in minutes: " + ", ".join(
   f"`{x}`" for x in "heliocentric_longitude heliocentric_latitude radius_vector nutation_longitude nutation_obliquity true_obliquity apparent_longitude apparent_sidereal_time right_ascension declination equation_of_time".split()) + ".",
 "spa_topocentric": "`Site` has these `f64` fields: `latitude` (degrees north), `longitude` (degrees east), `elevation` (m), `pressure` (millibar), `temperature` (°C) and `atmospheric_refraction` (degrees). `Site::default()` gives sea level, 0 °C and zero refraction.\n\n`Topocentric` has these `f64` fields, all in degrees: `hour_angle`, `right_ascension`, `declination`, `elevation_uncorrected`, `elevation`, `zenith` and `azimuth`.",
 "sun_rise_transit_set": "`SunTimes` has three `f64` fields: `transit`, `sunrise` and `sunset`. The Result line above gives their unit.",
 "ineichen_perez": "`Components<T>` has three fields of type `T`: `ghi`, `dni` and `dhi`. All are in W/m².",
}

examples = []  # (key, code lines)
imports_root = set(root_names)
allfn = set(SIG)


def build_code(name, extra, body):
    text = "\n".join(body)
    used = [n for n in sorted(allfn) if SIG[n][0] != "Float" and re.search(rf"\b{n}\(", text)]
    root = [n for n in used if n in imports_root]
    mods = {}
    for n in used:
        if n not in imports_root:
            mods.setdefault(SIG[n][0], []).append(n)
    head = ["Error"] + sorted(extra) + root
    lines = ["use ricemath_solar::{" + ", ".join(head) + "};"]
    for m, ns in sorted(mods.items()):
        lines.append(f"use ricemath_solar::{m}::" + (ns[0] if len(ns) == 1 else "{" + ", ".join(sorted(ns)) + "}") + ";")
    return lines + [x for b in body for x in b.split("\n")] + ["Ok::<(), Error>(())"]


QUICK = ["use ricemath_solar::{Error, Site, julian_day, solar_position};",
         "let site = Site {", "    latitude: 39.742_476,", "    longitude: -105.1786,", "    pressure: 820.0,",
         "    ..Site::default()", "};",
         "let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;",
         "let sun = solar_position(jd, 67.0, &site)?;",
         'println!("Zenith: {:.3} deg, azimuth: {:.3} deg", sun.zenith, sun.azimuth);',
         "Ok::<(), Error>(())"]
QERR = ["use ricemath_solar::{Error, julian_day};",
        "match julian_day(2003, 13, 1.0) {",
        '    Ok(jd) => println!("Julian day: {jd}"),',
        '    Err(error) => println!("Error: {error}"),', "}", "Ok::<(), Error>(())"]


def formatted(name, code):
    m = re.search(r"    fn ex_%s\(\) -> Result<\(\), Error> \{\n(.*?)\n    \}\n" % re.escape(name),
                  pathlib.Path("tests/doc_examples.rs").read_text(), re.S)
    return [l[8:] if l.strip() else "" for l in m[1].split("\n")] if m else code


def block(code, idx):
    return "```rust\n" + "\n".join(code) + "\n```\n\nPrinted result:\n\n```text\n" + OUT.get(idx, "PENDING\n") + "```"


def func_section(name, f, sig, idx, code):
    generic = "<T" in sig
    is_float = sig.startswith("fn ")
    s = [f"### `{name}`", "", f"- **In plain words:** {f['plain']}", "",
         "- **Call:**", "", "```rust,ignore", sig, "```", ""]
    s.append("- **Inputs:**" + ("" if not generic else " `T` is `f32` or `f64`. The result has the same type as the inputs."))
    s += ["", inputs_table(name, f, sig), ""]
    s.append(f"- **Result:** {tname(sig.split('->')[-1].strip()) if '->' in sig else 'nothing'}. {f['Result']}")
    if name in FIELD_TABLES:
        s += ["", FIELD_TABLES[name]]
    s.append("")
    if is_float:
        s.append("- **Errors:** None. This function returns the value, not a `Result`. " + f["It fails when"])
    else:
        s.append("- **Errors:**")
        s.append("  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. "
                 "`name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.")
        fails = f["It fails when"]
        std = fails.startswith("An input breaks its stated rule")
        s.append("  - `Error::NoValue { reason }`: " + ("the inputs are valid but the result is not finite. Use less extreme inputs."
                 if std else fails + " Change the inputs so that the condition does not hold."))
    s += ["", "- **Example:**", "", block(code, idx), "", f"- **Method:** {f['Method']}", ""]
    return "\n".join(s)


QUICK = formatted("quick_start", QUICK)
QERR = formatted("quick_start_error", QERR)
examples.append(("quick_start", QUICK))
examples.append(("quick_start_error", QERR))
funcs = []
for n in order:
    if n not in SIG or SIG[n][0] == "Float":
        continue
    extra, body = EX[n]
    code = formatted(n, build_code(n, extra, body))
    examples.append((n, code))
    funcs.append((n, code))
float_names = [n for n in order if n in SIG and SIG[n][0] == "Float"]
for n in float_names:
    code = formatted(n, ["use ricemath_solar::{Error, Float};", f'println!("{{}}", {FL[n]});', "Ok::<(), Error>(())"])
    examples.append((n, code))
    funcs.append((n, code))

sections = []
for k, (n, code) in enumerate(funcs):
    idx = k + 2
    nm, body = cat_secs[cp.normal(n)]
    sections.append(func_section(n, fields(body), SIG[n][1], idx, code))

# ---- tested copies
rs = ["// BEGIN README EXAMPLES", "mod readme_examples {",
      "    //! Tested copies of the README examples. Each prints through a shared buffer.", "",
      "    use core::cell::RefCell;", "    use core::fmt::Write as _;", "    use ricemath_solar::Error;", "",
      "    thread_local! {", "        static OUT: RefCell<String> = const { RefCell::new(String::new()) };", "    }", "",
      "    /// Appends a line to the buffer, as `println!` does for the README text.",
      "    macro_rules! println {", "        ($($arg:tt)*) => {{",
      "            OUT.with(|out| writeln!(out.borrow_mut(), $($arg)*).unwrap());", "        }};", "    }", ""]
names = []
for k, (n, code) in enumerate(examples):
    fn = "ex_" + n
    names.append(fn)
    rs.append(f"    /// README example for `{n}`.")
    rs.append(f"    fn {fn}() -> Result<(), Error> {{")
    rs += ["        " + l if l else "" for l in code]
    rs += ["    }", ""]
rs += ["    /// Type of one example function.", "    type Example = fn() -> Result<(), Error>;", "",
       "    /// Every example, in README order.", "    const EXAMPLES: &[Example] = &["]
rs += [f"        {n}," for n in names] + ["    ];", ""]
rs += '''    /// Given the README examples, when each runs, then its printed text equals the block after it.
    #[test]
    fn readme_examples_print_their_results() {
        let readme = include_str!("../README.md");
        let source: String = include_str!("doc_examples.rs").split_whitespace().collect();
        let mut shown = Vec::new();
        for block in readme.split("```rust\\n").skip(1) {
            let (code, rest) = block.split_once("```\\n").unwrap();
            let rest = rest.trim_start().strip_prefix("Printed result:").unwrap();
            let rest = rest.trim_start().strip_prefix("```text\\n").unwrap();
            shown.push((code, rest.split_once("```").unwrap().0));
        }
        assert_eq!(shown.len(), EXAMPLES.len());
        let mut failures = String::new();
        for (i, ((code, expected), run)) in shown.iter().zip(EXAMPLES).enumerate() {
            let flat: String = code.split_whitespace().collect();
            if !source.contains(&flat) {
                writeln!(failures, "@@{i} code differs @@end").unwrap();
            }
            OUT.with(|out| out.borrow_mut().clear());
            let result = run();
            let actual = OUT.with(|out| out.borrow().clone());
            if result.is_err() || actual != *expected {
                writeln!(failures, "@@{i}\\n{actual}@@end {result:?}").unwrap();
            }
        }
        assert!(failures.is_empty(), "{failures}");
    }
}
// END README EXAMPLES
'''.splitlines()
t = pathlib.Path("tests/doc_examples.rs").read_text()
block_text = "\n".join(rs) + "\n"
if "// BEGIN README EXAMPLES" in t:
    t = re.sub(r"// BEGIN README EXAMPLES.*// END README EXAMPLES\n", lambda m: block_text, t, flags=re.S)
else:
    t = t.rstrip("\n") + "\n\n" + block_text
pathlib.Path("tests/doc_examples.rs").write_text(t)

# ---- release notes, accuracy
rep = json.load(open("docs/validation-report.json"))
w64 = max(r["worst"] for r in rep if r["type"] == "f64")
w32 = max(r["worst"] for r in rep if r["type"] == "f32")
n64 = sum(r["rows"] for r in rep if r["type"] == "f64"); e64 = sum(r["error_rows"] for r in rep if r["type"] == "f64")
n32 = sum(r["rows"] for r in rep if r["type"] == "f32"); e32 = sum(r["error_rows"] for r in rep if r["type"] == "f32")
accuracy = f"""## Accuracy

The authors compared the 25 root functions with independent calculations. The [validation report]({BASE}docs/validation-report.json) has the results.
It has {n64} `f64` rows ({e64} of them check errors) and {n32} `f32` rows ({e32} of them check errors).

- Each function was compared with the mpmath library at 70 digits of precision.
- Some functions were also compared with a second form of the formula, with higher precision, or with the SPA values of the fluids Python package.
- Each function was also checked for known properties, such as limits and symmetry.

The report gives each error as a multiple of `eps × scale`. Here `eps` is the smallest step of the number type and `scale` is the size of the result.
It is not an error in degrees and not a general bound on relative error.
The largest value is {w64:.2f} for `f64` and {w32:.2f} for `f32`.
The [specs]({BASE}spec/) give the bound that each function has to meet."""
sources = f"""## Sources

The methods come from published papers and reports:

- Solar position: Reda and Andreas (2004).
- Air mass: Kasten and Young (1989).
- Extraterrestrial irradiance: Spencer (1971).
- Clear sky: Haurwitz (1945) and Ineichen and Perez (2002).
- Splitting sunlight: Erbs, Klein and Duffie (1982), Boland, Ridley and Brown (2008), and Orgill and Hollands (1977).
- Tilted panels: Hay and Davies (1980).
- Light entry losses: Martin and Ruiz (2001), the Fresnel equations and the Beer–Lambert law.
- Temperature: King, Boyson and Kratochvil (2004), Faiman (2008) and the PVsyst documentation.

The code is new. No upstream code was ported. The authors recorded for each source whether they read its text. For most sources they did not.
[PROVENANCE.md]({BASE}PROVENANCE.md) lists each source, what it is used for and whether it was read."""
release = f"""## Release notes

Newest first. [CHANGELOG.md]({BASE}CHANGELOG.md) has the full list for all languages.

### Unreleased

- More Rust functions are available through their module paths. They calculate sunrise and sunset, simple Sun directions, daily sunlight energy, tracker movement and shade between panel rows.
- More models split sunlight into direct and scattered parts. New helpers combine measured sunlight parts or calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.

### Rust 0.1.1 — 2026-12-08

- Available on crates.io as `ricemath-solar` 0.1.1.

### Rust 0.1.0 — 2026-12-08

The first release has 25 functions at the crate root:

- Convert dates and Unix time with `julian_day` and `unix_to_julian_day`.
- Find the Sun position with `spa_geocentric`, `spa_topocentric` and `solar_position`.
- Calculate panel alignment, air path and sunlight outside the atmosphere with `cos_angle_of_incidence`, `relative_air_mass`, `absolute_air_mass` and `extraterrestrial_irradiance`.
- Estimate clear-sky sunlight with `haurwitz_ghi` and `ineichen_perez`.
- Split sunlight into direct and scattered light with `clearness_index`, `erbs_diffuse_fraction` and `erbs`.
- Calculate sunlight on a sloped panel with `isotropic_sky_diffuse`, `ground_diffuse`, `beam_component` and `hay_davies_sky_diffuse`.
- Estimate light entry losses with `ashrae_iam`, `martin_ruiz_iam` and `physical_iam`.
- Estimate panel and cell temperature with `sandia_module_temperature`, `sandia_cell_temperature`, `faiman_temperature` and `pvsyst_temperature`.

Sun position and time use `f64`. The other functions accept `f32` or `f64`. Errors identify invalid inputs or a result that has no finite value.
The library can run without the Rust standard library. It allocates no memory."""

fl_index = "The number methods of the `Float` trait have sections at the end of this list: " + ", ".join(f"[`{n}`](#{n})" for n in float_names) + "."
readme = f"""# ricemath-solar
{cp.LANGUAGES}

{intro}

- `no_std` when you disable the default `std` feature.
- No allocation. Transcendental functions use `libm`.
- No unsafe code in the Rust crate.
- Most functions accept `f32` or `f64`.
- Every function returns `Result<_, Error>`.

Angles are in degrees, irradiance is in W/m² and temperature is in °C.
The methods are Reda and Andreas SPA, Haurwitz, Ineichen and Perez, Erbs, Hay-Davies, ASHRAE,
Martin and Ruiz, Sandia, Faiman and PVsyst.

## Install

```sh
cargo add ricemath-solar
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-solar = "0.1"
```

- The crate needs Rust 1.85 or newer (edition 2024).
- It runs on every platform that Rust supports. Results are the same on all of them, because all math goes through `libm`.
- For `no_std`, add `default-features = false` to the dependency entry.

Import what you use:

```rust,ignore
use ricemath_solar::{{Error, Site, julian_day, solar_position}};
```

## Quick start

This program calculates the solar zenith and azimuth at a site. Give the local pressure in millibar (hPa).
The other site fields use defaults: sea-level elevation, 0 °C and zero atmospheric refraction.
The block is a test body. In an application, put it in a function that returns `Result<(), Error>`.

{block(QUICK, 0)}

This program shows an error. Month 13 does not exist, so the call returns `Error::InvalidInput`.

{block(QERR, 1)}

{guides.strip()}

## Functions

{index_text.strip()}

{fl_index}

### Reach the other functions by module path

{module_text.split(chr(10), 1)[1].strip()}

{chr(10).join(sections)}
## Errors

{errors_text.strip()}

## Number types

{number_text.strip()}

{accuracy}

{sources}

{release}

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

{cp.FOOTER}
"""
readme = readme.replace("### Reach the other functions by module path\n\n", "### Reach the other functions by module path\n\n", 1)
pathlib.Path("README.md").write_text(readme)
print(len(examples), "examples")
