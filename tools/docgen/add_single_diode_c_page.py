"""Add the single-diode sections to docs/c-api.md; example output comes from a real run."""

import asyncio
import locale
import pathlib
import shutil
import subprocess
import sys
import tempfile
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


ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
LIB = ROOT / "target/debug/libricemath_solar_capi.a"
ERR = (
    "- **Errors:** the function returns a non-zero code.\n  - Cause: "
    "an input breaks its stated rule, or a calculated result is not "
    "finite. The code has kind 1 (`invalid_input`) or 2 "
    "(`no_value`).\n  - Cause: a required pointer (`out`) is null. "
    "The code has kind 3 (`null_pointer`).\n  - Correct: read "
    "`detail->field` and `detail->reason`, then change that input to "
    "be inside the limits of the Inputs table. `out` is not written "
    "on an error.\n"
)
CIRC = [
    ("il", "A", "photocurrent", "at least 0"),
    ("i0", "A", "diode saturation current", "greater than 0"),
    ("a", "V", "modified ideality factor", "greater than 0"),
    ("rs", "ohm", "series resistance", "at least 0"),
    ("rsh", "ohm", "shunt resistance", "greater than 0, infinity allowed"),
]
SPECS = [
    (
        "desoto_parameters",
        (
            "Calculates the five circuit values of a solar module at the "
            "sunlight and cell temperature you give."
        ),
        [
            ("s", "W/m²", "effective irradiance", "at least 0"),
            ("t_cell", "°C", "cell temperature", "above -273.15"),
            (
                "alpha_sc",
                "A/K",
                "short-circuit current temperature coefficient",
                "any finite value",
            ),
            ("a_ref", "V", "ideality factor at 25 °C", "greater than 0"),
            ("il_ref", "A", "photocurrent at 1000 W/m² and 25 °C", "at least 0"),
            ("i0_ref", "A", "saturation current at reference", "greater than 0"),
            ("rsh_ref", "ohm", "shunt resistance at reference", "greater than 0, infinity allowed"),
            ("rs", "ohm", "series resistance", "at least 0"),
            ("eg_ref", "eV", "band gap at 25 °C", "greater than 0"),
            ("deg_dt", "1/K", "band gap temperature coefficient", "any finite value"),
        ],
        (
            "`rm_solar_desoto`, written to `out`. Fields: `il` (A), `i0` (A), "
            "`a` (V), `rs` (ohm), `rsh` (ohm)."
        ),
        (
            "rm_solar_desoto r; int32_t code = "
            "rm_solar_desoto_parameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, "
            "0.3, 1.121, -0.0002677, &r, NULL);"
        ),
        'printf("code %d il %.12g rsh %.12g\\n", (int)code, r.il, r.rsh);',
    ),
    (
        "current_at_voltage",
        "Calculates the current a solar module gives at a terminal voltage.",
        [("v", "V", "terminal voltage", "at least 0"), *CIRC],
        "`double`, written to `out`. Current in A.",
        (
            "double result = 0; int32_t code = "
            "rm_solar_current_at_voltage(30, 6, 1e-10, 1.8, 0.3, 300, "
            "&result, NULL);"
        ),
        'printf("code %d result %.12g\\n", (int)code, result);',
    ),
    (
        "voltage_at_current",
        "Calculates the voltage a solar module gives at a current.",
        [("i", "A", "current", "from 0 to `il`"), *CIRC],
        "`double`, written to `out`. Voltage in V.",
        (
            "double result = 0; int32_t code = rm_solar_voltage_at_current(3, "
            "6, 1e-10, 1.8, 0.3, 300, &result, NULL);"
        ),
        'printf("code %d result %.12g\\n", (int)code, result);',
    ),
    (
        "open_circuit_voltage",
        "Calculates the voltage of a solar module with no current.",
        CIRC,
        "`double`, written to `out`. Voltage in V.",
        (
            "double result = 0; int32_t code = "
            "rm_solar_open_circuit_voltage(6, 1e-10, 1.8, 0.3, 300, &result, "
            "NULL);"
        ),
        'printf("code %d result %.12g\\n", (int)code, result);',
    ),
    (
        "short_circuit_current",
        "Calculates the current of a solar module with no voltage.",
        CIRC,
        "`double`, written to `out`. Current in A.",
        (
            "double result = 0; int32_t code = "
            "rm_solar_short_circuit_current(6, 1e-10, 1.8, 0.3, 300, &result, "
            "NULL);"
        ),
        'printf("code %d result %.12g\\n", (int)code, result);',
    ),
    (
        "max_power_point",
        "Finds the voltage and current where a solar module gives the most power.",
        CIRC,
        (
            "`rm_solar_max_power`, written to `out`. Fields: `v_mp` (V), "
            "`i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V), `fill_factor` "
            "(no unit)."
        ),
        (
            "rm_solar_max_power r; int32_t code = rm_solar_max_power_point(6, "
            "1e-10, 1.8, 0.3, 300, &r, NULL);"
        ),
        (
            'printf("code %d v_mp %.12g i_mp %.12g p_mp %.12g\\n", (int)code, '
            "r.v_mp, r.i_mp, r.p_mp);"
        ),
    ),
]


def decl(name: str) -> str:
    """Return the header declaration of a function."""
    for line in (ROOT / "capi/include/ricemath_solar.h").read_text().splitlines():
        if line.startswith(f"int32_t rm_solar_{name}("):
            return line
    raise SystemExit(name)


def run(setup: str, show: str) -> str:
    """Build and run an example, and return its output."""
    with tempfile.TemporaryDirectory() as d:
        src = pathlib.Path(d, "e.c")
        src.write_text(
            f'#include <stdio.h>\n#include "ricemath_solar.h"\nint main(void) '
            f"{{\n{setup}\n{show}\nreturn 0;\n}}\n"
        )
        exe = pathlib.Path(d, "e")
        asyncio.run(
            run_command(
                args=[
                    shutil.which("cc") or sys.exit("cc is required"),
                    "-std=c99",
                    "-I",
                    str(ROOT / "capi/include"),
                    str(src),
                    str(LIB),
                    "-ldl",
                    "-lpthread",
                    "-lm",
                    "-o",
                    str(exe),
                ],
                check=True,
            )
        )
        return asyncio.run(
            run_command(args=[str(exe)], capture_output=True, text=True, check=True)
        ).stdout.strip()


def section(spec: tuple) -> str:
    """Build the page section of one function."""
    name, plain, rows, result, setup, show = spec
    table = "".join(f"  | `{n}` | `double` | {u} | {m} | {lim} |\n" for n, u, m, lim in rows)
    out = run(setup, show)
    body = setup.replace("; ", ";\n").replace("{ ", "{\n") + "\n" + show + "\n"
    return (
        f"### `{name}`\n\n- **In plain words:** {plain}\n\n- **Call:**\n\n "
        f" ```c\n  {decl(name)}\n  ```\n\n"
        f"- **Single precision:** `rm_solar_{name}_f32` has the same "
        f"arguments, with `float` in place of `double`. Only the number "
        f"type changes.\n"
        f"- **Inputs:**\n\n  | Name | C type | Unit | Meaning | Limits |\n "
        f" |---|---|---|---|---|\n{table}\n"
        f"- **Result:** {result}\n{ERR}"
        "- **Example:** the block is the body of `main`. Add `#include "
        '<stdio.h>` and `#include "ricemath_solar.h"` before it.\n\n'
        f"```c\n{body}```\n\n```text\n{out}\n```\n\n- **Method:** Solves "
        f"the single-diode circuit equation.\n\n"
    )


def main() -> None:
    """Insert the sections before the Errors heading."""
    page = ROOT / "docs/c-api.md"
    text = page.read_text(encoding="utf-8")
    if "### `desoto_parameters`" in text:
        sys.exit("already present")
    marker = "## Errors\n"
    text = text.replace(marker, "".join(section(s) for s in SPECS) + marker, 1)
    page.write_text(text, encoding="utf-8")


main()
