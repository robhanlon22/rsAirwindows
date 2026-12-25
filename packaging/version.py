"""Stamp a disposable checkout for native packaging or a source release."""

import subprocess
from pathlib import Path


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def stamp():
    if git("rev-parse", "--is-shallow-repository") != "false":
        raise SystemExit("Release numbering requires full Git history")
    number = int(git("rev-list", "--first-parent", "--count", "HEAD"))
    if not 0 < number <= 65535:
        raise SystemExit("Release number exceeds the Audio Unit major version field")
    version = f"{number}.0.0"

    # Only path packages inherit the workspace version. Leave registry and
    # Git dependencies untouched, even if they also happen to use 0.0.0.
    manifest = Path("Cargo.toml")
    lock = Path("Cargo.lock")
    guide = Path("INSTALL.txt")
    marker = 'version = "0.0.0"'
    replacement = f'version = "{version}"'
    cargo = manifest.read_text(encoding="utf-8")
    packages = lock.read_text(encoding="utf-8").split("[[package]]")
    instructions = guide.read_text(encoding="utf-8").splitlines(keepends=True)
    if cargo.count(marker) != 1 or instructions[0] != "rsAirwindows 0.0.0\n":
        raise SystemExit("Expected an unstamped checkout")
    for i, package in enumerate(packages):
        if i and "\nsource = " not in package:
            if marker not in package:
                raise SystemExit("Expected all local packages to use the workspace version")
            packages[i] = package.replace(marker, replacement, 1)
    heading = f"rsAirwindows {version}"
    instructions[:2] = [heading + "\n", "=" * len(heading) + "\n"]
    manifest.write_text(cargo.replace(marker, replacement), encoding="utf-8")
    lock.write_text("[[package]]".join(packages), encoding="utf-8")
    guide.write_text("".join(instructions), encoding="utf-8")
    return version


if __name__ == "__main__":
    print(stamp())
