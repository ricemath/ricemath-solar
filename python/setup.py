"""Build the pyrmsolar platform wheel with the C library of capi/ inside."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
LIBRARY = {"darwin": "libricemath_solar_capi.dylib", "win32": "ricemath_solar_capi.dll"}.get(
    sys.platform, "libricemath_solar_capi.so"
)


def release_dir() -> Path:
    """Return the cargo release folder, honouring CARGO_BUILD_TARGET."""
    target = os.environ.get("CARGO_BUILD_TARGET")
    base = ROOT / "target"
    return (base / target if target else base) / "release"


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of pyrmsolar/_lib/."""

    def run(self) -> None:
        """Run the standard build, then add the C library."""
        super().run()
        cargo = shutil.which("cargo") or shutil.which("cargo", path=Path.home() / ".cargo" / "bin")
        if cargo is None:
            message = "cargo is not on PATH; install Rust to build the pyrmsolar wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [
                cargo,
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                manifest,
                "-p",
                "ricemath-solar-capi",
            ]
        )
        source = release_dir() / LIBRARY
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmsolar" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / LIBRARY)


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the bundled C library."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use the generic Python 3 and no-ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    # Keep build output in target/, out of the source folder.
    options={"build": {"build_base": str(ROOT / "target" / "pyrmsolar-build")}},
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
