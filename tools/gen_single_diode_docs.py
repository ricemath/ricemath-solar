"""Add the single-diode sections to docs/perl.md from docs/pages/functions.md (run once)."""

import asyncio
import locale
import os
import pathlib
import re
import shutil
import subprocess
import sys
from pathlib import Path


async def run_command(
    args: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: str | Path | None = None,
    capture_output: bool = False,
    text: bool = False,
    check: bool = False,
    timeout: float | None = None,
) -> subprocess.CompletedProcess:
    """Run an explicit argument vector without a shell and collect its result."""
    process = await asyncio.create_subprocess_exec(
        *args,
        env=env,
        cwd=cwd,
        stdout=asyncio.subprocess.PIPE if capture_output else None,
        stderr=asyncio.subprocess.PIPE if capture_output else None,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout)
    except TimeoutError as error:
        process.kill()
        stdout, stderr = await process.communicate()
        raise subprocess.TimeoutExpired(args, timeout, stdout, stderr) from error
    if text:
        stdout = stdout.decode(locale.getpreferredencoding(False)) if stdout is not None else None
        stderr = stderr.decode(locale.getpreferredencoding(False)) if stderr is not None else None
    result = subprocess.CompletedProcess(args, process.returncode, stdout, stderr)
    if check:
        result.check_returncode()
    return result


ROOT = pathlib.Path(__file__).resolve().parent.parent
EXAMPLES = {
    "desoto_parameters": (
        "1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677",
        ("il", "rsh"),
    ),
    "current_at_voltage": ("30, 6, 1e-10, 1.8, 0.3, 300", None),
    "voltage_at_current": ("3, 6, 1e-10, 1.8, 0.3, 300", None),
    "open_circuit_voltage": ("6, 1e-10, 1.8, 0.3, 300", None),
    "short_circuit_current": ("6, 1e-10, 1.8, 0.3, 300", None),
    "max_power_point": ("6, 1e-10, 1.8, 0.3, 300", ("v_mp", "i_mp", "p_mp", "fill_factor")),
}


def catalog() -> dict[str, dict[str, str]]:
    """Read each single-diode section of the catalog into fields."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    out = {}
    for name in EXAMPLES:
        found = re.search(rf"^### {name}\n(.*?)(?=^### |^## )", text, re.MULTILINE | re.DOTALL)
        body = found.group(1) if found else ""
        fields = {
            m[1]: m[2].strip()
            for m in re.finditer(r"\*\*([^*:]+):\*\*\s*(.*?)(?=\n\*\*|\Z)", body, re.DOTALL)
        }
        out[name] = fields
    return out


def run(code: str) -> str:
    """Run a Perl example and return its output."""
    done = asyncio.run(
        run_command(
            args=[
                shutil.which("perl") or sys.exit("perl is required"),
                f"-I{ROOT}/perl/lib",
                "-e",
                code,
            ],
            capture_output=True,
            text=True,
            check=True,
        )
    )
    return done.stdout


def section(name: str, fields: dict[str, str]) -> str:
    """One Perl page section."""
    args, keys = EXAMPLES[name]
    inputs = []
    for x in fields["Inputs"].splitlines():
        if x.startswith("- "):
            parsed = re.match(r"- `(\w+)`: (.*)", x)
            if parsed is None:
                continue
            n, rest = parsed.groups()
            parts = [q.strip() for q in rest.split(";")]
            parts += ["no limit"] * (3 - len(parts))
            inputs.append((n, *parts[:3]))
    table = "".join(
        f"| `{n}` | Number | {u} | {m} | {lim.rstrip('.')}. |\n" for n, u, m, lim in inputs
    )
    names = ", ".join("$" + n for n, *_ in inputs)
    mod = "Math::RiceMath::Solar"
    if keys:
        show = "".join(f'printf "{k}: %.6f\\n", $result->{{{k}}};\n' for k in keys)
    else:
        show = 'printf "result: %.6f\\n", $result;\n'
    code = (
        f"use 5.020;\nuse strict;\nuse warnings;\nuse {mod} ();\n\nmy "
        f"$result = {mod}::{name}({args});\n{show}"
    )
    out = run(code)
    result = re.sub(r"`(\w+)` \(([^)]*)\)", r"`\1` (\2)", fields["Result"])
    return (
        f"### `{name}`\n\n- **In plain words:** "
        f"{fields['In plain words']}\n\n- **Call:**\n\n  ```perl\n"
        f"  my $result = {mod}::{name}( {names} );\n  ```\n\n"
        f"  `{name}_f32` takes the same arguments, rounds them to single "
        f"precision and returns single-precision numbers.\n"
        f"- **Inputs:** Perl numbers, in this order. Use `9**9**9` for an "
        f"infinite shunt resistance.\n\n"
        f"| Name | Type | Unit | Meaning | Limits "
        f"|\n|---|---|---|---|---|\n{table}\n"
        f"- **Result:** {result} A record result is a hash reference with "
        f"those keys.\n"
        f"- **Errors:** {fields['It fails when']} Perl throws an "
        f"`InvalidInput` error object for a bad input. Its `field` method "
        f"names the input to correct. Perl throws a `NoValue` error object "
        f"when the inputs are valid but no finite result exists. See "
        f"Errors for the full class names.\n"
        f"- **Example:**\n\n```perl\n{code}```\n\n```text\n{out}```\n\n- "
        f"**Method:** {fields['Method']}\n\n"
    )


def perl() -> None:
    """Insert the sections before the Measured inputs heading."""
    path = ROOT / "docs/perl.md"
    text = path.read_text(encoding="utf-8")
    cat = catalog()
    new = "".join(section(n, cat[n]) for n in EXAMPLES)
    index = "".join(f"- [`{n}`](#{n})\n" for n in EXAMPLES)
    anchor = "- [`analytic_sun_position`](#analytic_sun_position)\n"
    assert anchor in text
    text = text.replace(anchor, anchor + index, 1)
    marker = "## Measured inputs"
    head, tail = text.split(marker, 1)
    path.write_text(head.rstrip() + "\n\n" + new + marker + tail, encoding="utf-8")


def py_section(name: str, fields: dict[str, str]) -> str:
    """One section of python/README.md."""
    args, keys = EXAMPLES[name]
    rows, names = "", []
    for x in fields["Inputs"].splitlines():
        parsed = re.match(r"- `(\w+)`: (.*)", x)
        if parsed is None:
            continue
        n, rest = parsed.groups()
        parts = [q.strip() for q in rest.split(";")]
        parts += ["no limit"] * (3 - len(parts))
        names.append(n)
        rows += f"| `{n}` | `float` | {parts[0]} | {parts[1]} | {parts[2].rstrip('.')}. |\n"
    call = ", ".join(f"{n}: float" for n in names)
    ret = "MaxPowerPoint" if name == "max_power_point" else "DesotoParameters" if keys else "float"
    show = "".join(f"print(result.{k})\n" for k in keys) if keys else "print(result)\n"
    code = f"import pyrmathsolar as solar\n\nresult = solar.{name}({args})\n{show}"
    done = asyncio.run(
        run_command(
            args=[sys.executable, "-c", code],
            capture_output=True,
            text=True,
            check=True,
            env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        )
    )
    result = fields["Result"]
    return (
        f"### `{name}`\n\n**In plain words:** {fields['In plain words']}\n\n"
        f"**Call:** `def {name}({call}) -> {ret}: ...`\n\n"
        f"**32-bit form:** `{name}_f32` takes the same arguments. It gives "
        f"a 32-bit result as a Python `float`.\n\n"
        f"**Inputs:**\n\n| Name | Type | Unit | Meaning | Limits "
        f"|\n|---|---|---|---|---|\n{rows}\n"
        f"**Result:** `{ret}`. {result}\n\n"
        "**Errors:**\n\n"
        "- `InvalidInputError` (also a `ValueError`): an input is NaN, "
        "infinite or outside its limits. "
        "Read `error.name` to find the input, then correct it.\n"
        "- `NoValueError` (also an `ArithmeticError`): the inputs are "
        "valid, but the result is not a finite number. "
        "Change the inputs.\n\n"
        f"**Example:**\n\n```python\n{code}```\n\nOutput:\n\n```text\n{done.stdout}```\n\n"
        f"**Method:** {fields['Method']}\n\n"
    )


def python() -> None:
    """Add the sections to python/README.md and rows to docs/python.md."""
    cat = catalog()
    path = ROOT / "python/README.md"
    text = path.read_text(encoding="utf-8")
    anchor = "- [`haurwitz_ghi`](#haurwitz_ghi)\n"
    assert anchor in text
    text = text.replace(anchor, anchor + "".join(f"- [`{n}`](#{n})\n" for n in EXAMPLES), 1)
    marker = "### `ineichen_perez`\n"
    head, tail = text.split(marker, 1)
    new = "".join(py_section(n, cat[n]) for n in EXAMPLES)
    path.write_text(head + new + marker + tail, encoding="utf-8")
    doc = ROOT / "docs/python.md"
    text = doc.read_text(encoding="utf-8")
    anchor = "| `haurwitz_ghi_f32` | `rm_solar_haurwitz_ghi_f32` | `(zenith) → float` |\n"
    sig = {
        "desoto_parameters": (
            "(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)",
            "DesotoParameters",
        ),
        "current_at_voltage": ("(v, il, i0, a, rs, rsh)", "float"),
        "voltage_at_current": ("(i, il, i0, a, rs, rsh)", "float"),
        "open_circuit_voltage": ("(il, i0, a, rs, rsh)", "float"),
        "short_circuit_current": ("(il, i0, a, rs, rsh)", "float"),
        "max_power_point": ("(il, i0, a, rs, rsh)", "MaxPowerPoint"),
    }
    rows = ""
    for n, (a, r) in sig.items():
        for suffix in ("", "_f32"):
            rows += f"| `{n}{suffix}` | `rm_solar_{n}{suffix}` | `{a} → {r}` |\n"
    assert anchor in text
    doc.write_text(text.replace(anchor, anchor + rows, 1), encoding="utf-8")


if __name__ == "__main__":
    {"perl": perl, "python": python}[sys.argv[1]]()
