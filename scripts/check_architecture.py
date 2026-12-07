#!/usr/bin/env python3
"""Enforce AXVORA's documented workspace crate dependency boundaries."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path


def workspace_packages() -> dict[str, dict[str, object]]:
    result = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode:
        sys.stderr.write(result.stderr)
        raise SystemExit(result.returncode)
    metadata = json.loads(result.stdout)
    return {package["name"]: package for package in metadata["packages"]}


def main() -> int:
    packages = workspace_packages()
    violations: list[str] = []

    for package_name, package in packages.items():
        dependencies = {
            dependency["name"]
            for dependency in package["dependencies"]
            if dependency["kind"] is None
        }

        if package_name == "axvora-core":
            forbidden = sorted(name for name in dependencies if name.startswith("axvora-"))
            violations.extend(
                f"{package_name} must remain independent of framework/provider crates: {name}"
                for name in forbidden
            )

        if package_name == "axvora-host":
            forbidden = dependencies & {"axvora", "axvora-cli"}
            violations.extend(
                f"{package_name} must not depend on application entry points: {name}"
                for name in sorted(forbidden)
            )

        if package_name == "axvora-harness":
            # The harness must stay usable without any AXVORA runtime crate.
            forbidden = sorted(name for name in dependencies if name.startswith("axvora-"))
            violations.extend(
                f"{package_name} must remain independent of framework crates: {name}"
                for name in forbidden
            )

        is_service_crate = "services" in Path(str(package["manifest_path"])).parts
        if package_name.startswith("axvora-") and not is_service_crate and package_name not in {
            "axvora-host",
            "axvora-cli",
        }:
            forbidden = dependencies & {"axvora", "axvora-cli", "axvora-host"}
            violations.extend(
                f"{package_name} must not depend on facade, CLI, or host composition: {name}"
                for name in sorted(forbidden)
            )

        manifest_path = Path(str(package["manifest_path"]))
        if "examples" in manifest_path.parts:
            violations.extend(
                f"workspace package {name} must not depend on examples"
                for name in sorted(dependencies)
                if name in packages
                and "examples" in Path(str(packages[name]["manifest_path"])).parts
            )

    if violations:
        for violation in violations:
            print(f"architecture violation: {violation}", file=sys.stderr)
        return 1

    print(f"architecture boundaries valid for {len(packages)} workspace packages")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
