"""Build hook: compile the C library of capi/ and put it into the wheel as pyrmode/_lib/."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_ode_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_ode_capi.dylib"
    return "libricemath_ode_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo for the C library, then copy it into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files and add the shared C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmode wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        command = [cargo, "build", "--release", "--locked", "--manifest-path", manifest]
        command.extend(["-p", "ricemath-ode-capi"])
        self.spawn(command)
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not make {source}"
            raise FileNotFoundError(message)
        target = Path(self.build_lib) / "pyrmode" / "_lib"
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target / library_name())


class BinaryDistribution(Distribution):
    """Mark the wheel as platform-specific: it holds a native library."""

    def has_ext_modules(self) -> bool:
        """Return True, so that the wheel tag names the platform."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI, only the platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
