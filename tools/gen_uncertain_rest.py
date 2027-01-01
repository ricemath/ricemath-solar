"""Write checked central-difference uncertainty forms and fixed-seed Monte Carlo tests.

Usage: python3 -I tools/gen_uncertain_rest.py [--check]
The list tools/uncertain_rest.tsv supplies function, arguments and standard deviations.
"""

import asyncio
import pathlib
import re
import shutil
import sys
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEAD = "// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.\n"


def grouped(number: str) -> str:
    """Put underscores between groups of three digits."""
    return re.sub(r"^(-?)(\d{5,})(?=\.|$)", lambda m: m[1] + f"{int(m[2]):_}", number)


def signature(module: str, name: str) -> dict[str, Any]:
    """Read the arguments and scalar or array result of a public function."""
    path = ROOT / "src" / (module.replace("::", "/") + ".rs")
    m = re.search(
        r"\npub fn "
        + name
        + r"\s*(<[^>(]*>)?\s*\(([^)]*)\)\s*(?:->\s*([^{]+?))?\s*(?:where[^{]*)?\{",
        path.read_text(),
    )
    if not m:
        msg = f"{module}::{name}: signature not found in {path}"
        raise SystemExit(msg)
    params = [tuple(p.strip().split(":", 1)) for p in m[2].split(",") if p.strip()]
    result = re.sub(r"\s+", " ", m[3])
    inner = re.fullmatch(r"Result<\s*(.+?),\s*[\w:]+\s*>", result)
    value = inner[1] if inner else result
    count = re.fullmatch(r"\[(T|f64); (\d+)\]", value)
    if value not in ("T", "f64") and not count:
        msg = f"{module}::{name}: result {value} is not a real number or an array of them"
        raise SystemExit(msg)
    return {
        "module": module,
        "name": name,
        "params": [(a.strip(), b.strip()) for a, b in params],
        "fallible": bool(inner),
        "count": int(count[2]) if count else 0,
        "generic": "T" in (m[1] or ""),
        "scalar": "T" if "T" in (m[1] or "") else "f64",
    }


def wrapper(s: dict[str, Any], conf: dict[str, str], values: list[str], sds: list[str]) -> str:
    """Give the Rust text of one form."""
    real = [p for p, t in s["params"] if t == s["scalar"]]
    t = s["scalar"]
    path = f"crate::{s['module']}::{s['name']}"
    args = ", ".join(f"{p}: Measured<{t}>" if p in real else f"{p}: {ty}" for p, ty in s["params"])
    plain = ", ".join(f"{p}.value()" if p in real else p for p, _ in s["params"])
    inner = ", ".join(f"*{p}" if p in real else p for p, _ in s["params"])
    call64 = f"{path}{'::<f64>' if s['generic'] else ''}({inner})"
    body64 = f"{call64}.ok()" if s["fallible"] else f"Some({call64})"
    if not s["count"]:
        body64 += ".map(|r| [r])"
    f64 = (lambda e: f"{e}.to_f64()") if s["generic"] else (lambda e: e)
    names = ", ".join(f'"{p}"' for p in real)
    out_type = f"[Uncertain<{t}>; {s['count']}]" if s["count"] else f"Uncertain<{t}>"
    call = f"{path}({plain})" + ("?" if s["fallible"] else "")
    back = (lambda e: f"T::from_f64({e})") if s["generic"] else (lambda e: e)
    if s["count"]:
        end = (
            "    Ok(core::array::from_fn(|i| Uncertain { value: plain_result[i], "
            f"std_dev: {back('spread[i]')}, warning }}))\n"
        )
    else:
        end = (
            "    let [d] = spread;\n"
            f"    Ok(Uncertain {{ value: plain_result, std_dev: {back('d')}, warning }})\n"
        )
    example = ", ".join(f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=True))
    generic = f"<T: {conf['real']}>" if s["generic"] else ""
    first = "r[0]" if s["count"] else "r"
    return f"""
/// [`{s["name"]}`]({path}) for independent measured inputs.
///
/// Checked central differences give the first-order standard deviation. The value has the
/// exact bits of the plain result. Units and valid ranges are those of the plain function.
///
/// Precision: slopes are evaluated in f64; the standard deviation is rounded to the caller's type.
///
/// # Errors
/// Those of the plain function, or no single finite slope at an uncertain input.
///
/// # Usage
/// Pass measured inputs with independent standard deviations.
///
/// # Examples
/// ```
/// use {conf["crate"]}::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = {conf["crate"]}::uncertain_rest::{s["name"]}_u({example}).unwrap();
/// assert!({first}.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#{s["name"]}_u` (derived in this repository).
pub fn {s["name"]}_u{generic}({args}) -> Result<{out_type}, UncertainError> {{
    let plain_result = {call};
    let (spread, warning) = std_devs(
        |[{", ".join(real)}]: &[f64; {len(real)}]| {body64},
        &[{names}],
        &[{", ".join(f64(p + ".value()") for p in real)}],
        &[{", ".join(f64(p + ".std_dev()") for p in real)}],
    )?;
{end}}}
"""


TEST_HEAD = """//! Monte Carlo tests with a fixed seed.
use CRATE::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
/// Compare 4000 samples with the first-order result, within five percent.
fn check<const N: usize, const M: usize>(
    name: &str, x: [f64; N], u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M], got: [(f64, f64); M]
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) { *a += s * random.normal(); }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for ((got, sum), square) in got.iter().zip(sum).zip(square) {
        let spread = libm::sqrt((square - sum * sum / n) / (n - 1.0));
        assert!((got.1 - spread).abs() <= 0.05 * spread + 1e-300, "{name}: {} and {spread}", got.1);
    }
    for (got, centre) in got.iter().zip(centre) {
        assert_eq!(got.0.to_bits(), centre.to_bits(), "{name}: value");
    }
}
fn m(v: f64, s: f64) -> Measured<f64> { Measured::new(v, s).unwrap() }
"""


def test(s: dict[str, Any], conf: dict[str, str], values: list[str], sds: list[str]) -> str:
    """Give the Rust text of one test."""
    real = [i for i, (_, t) in enumerate(s["params"]) if t == s["scalar"]]
    crate = conf["crate"]
    names = {i: f"a{i}" for i in real}
    plain = ", ".join(f"*{names[i]}" if i in names else values[i] for i in range(len(values)))
    call = f"{crate}::{s['module']}::{s['name']}({plain})" + (".unwrap()" if s["fallible"] else "")
    form = (
        f"{crate}::uncertain_rest::{s['name']}_u("
        + ", ".join(f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=True))
        + ").unwrap()"
    )
    got = "r.map(|r| (r.value, r.std_dev))" if s["count"] else "[(r.value, r.std_dev)]"
    input_names = ", ".join(names[i] for i in real)
    input_values = ", ".join(values[i] for i in real)
    input_sds = ", ".join("0.0" if sds[i] == "-" else sds[i] for i in real)
    result = call if s["count"] else "[" + call + "]"
    return f"""
#[test]
fn {s["name"]}_u_agrees_with_monte_carlo() {{
    let r = {form};
    let f = |[{input_names}]: &[f64; {len(real)}]| {result};
    check("{s["name"]}", [{input_values}], [{input_sds}], f, {got});
}}
"""


async def formatted(rustfmt: str, body: str) -> str:
    """Format generated Rust with the resolved formatter executable."""
    proc = await asyncio.create_subprocess_exec(
        rustfmt,
        "--edition",
        "2024",
        "--emit",
        "stdout",
        stdin=asyncio.subprocess.PIPE,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await proc.communicate(body.encode())
    if proc.returncode:
        raise SystemExit(stderr.decode())
    return stdout.decode()


def main() -> int:
    """Write or check both files after rustfmt."""
    conf, src, tests = {"real": "Float", "error": "crate::uncertain::UncertainError"}, [], []
    for line in (ROOT / "tools/uncertain_rest.tsv").read_text().splitlines():
        if line.startswith("#set "):
            _, key, value = line.split(None, 2)
            conf[key] = value
        elif line.strip() and not line.startswith("#"):
            name, values, sds = line.replace("{crate}", conf["crate"]).split("\t")
            values, sds = ([grouped(p.strip()) for p in part.split(";")] for part in (values, sds))
            s = signature(*name.rsplit("::", 1))
            if not len(values) == len(sds) == len(s["params"]):
                msg = f"{name}: argument count mismatch"
                raise SystemExit(msg)
            src.append(wrapper(s, conf, values, sds))
            tests.append(test(s, conf, values, sds))
    uses = "".join(f"use {p};\n" for p in conf.get("use", "").split())
    text = {
        ROOT / "src/generated/uncertain_rest.rs": HEAD
        + "//! Forms with uncertainty generated from the plain functions.\n"
        + f"use crate::{conf['real']};\nuse crate::numeric_slope::std_devs;\n"
        + f"use {conf['error']};\n{uses}use crate::uncertain::{{Measured, Uncertain}};\n"
        + "pub use crate::uncertain_rest_hand::*;\n"
        + "".join(src),
        ROOT / "tests/uncertain_rest.rs": HEAD
        + TEST_HEAD.replace("CRATE", conf["crate"])
        + "".join(tests),
    }
    rustfmt = shutil.which("rustfmt")
    if rustfmt is None:
        msg = "rustfmt is required"
        raise SystemExit(msg)
    stale = []
    for path, body in text.items():
        final = asyncio.run(formatted(rustfmt, body))
        if path.exists() and path.read_text() == final:
            continue
        stale.append(path)
        if "--check" not in sys.argv:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(final)
    print(
        f"{len(src)} forms; "
        + (", ".join(str(p.relative_to(ROOT)) for p in stale) or "no file")
        + (" stale" if "--check" in sys.argv else " written")
    )
    return 1 if stale and "--check" in sys.argv else 0


if __name__ == "__main__":
    raise SystemExit(main())
