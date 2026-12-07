"""Ensure the minimal facade does not pull optional infrastructure providers."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
FORBIDDEN_PACKAGES = {
    "axvora-auth",
    "axvora-messaging",
    "sqlx",
}


def main() -> int:
    result = subprocess.run(
        [
            "cargo",
            "tree",
            "-e",
            "normal",
            "-p",
            "axvora",
            "--no-default-features",
            "--prefix",
            "none",
        ],
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        sys.stderr.write(result.stderr)
        return result.returncode

    packages = {
        match.group(1)
        for line in result.stdout.splitlines()
        if (match := re.match(r"^([^\s]+) v", line))
    }
    included = sorted(FORBIDDEN_PACKAGES & packages)
    if included:
        print(
            "HTTP-only facade includes optional provider packages: "
            + ", ".join(included),
            file=sys.stderr,
        )
        return 1

    print("HTTP-only facade excludes SQLx, messaging, and auth providers")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
