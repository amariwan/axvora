#!/usr/bin/env python3
"""Run RustSec with only live, explicitly registered temporary exceptions."""

from __future__ import annotations

import datetime as dt
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
REGISTER = ROOT / "docs/engineering/quality-system.md"
DENY = ROOT / "deny.toml"
ID_RE = re.compile(r"RUSTSEC-\d{4}-\d{4}")


def registered_exceptions() -> dict[str, tuple[dt.date, str]]:
    exceptions: dict[str, tuple[dt.date, str]] = {}
    for line in REGISTER.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|") or "RUSTSEC-" not in line:
            continue
        columns = [cell.strip() for cell in line.strip("|").split("|")]
        if len(columns) != 5:
            raise ValueError(f"Malformed RustSec exception row: {line}")
        ids = ID_RE.findall(columns[0])
        if not ids:
            raise ValueError(f"No RustSec ID in exception row: {line}")
        owner, expires, remediation = columns[2], columns[3], columns[4]
        if not columns[1] or not owner or not remediation:
            raise ValueError(f"Exception needs reason, owner, and remediation: {line}")
        expiry = dt.date.fromisoformat(expires)
        if expiry < dt.datetime.now(dt.timezone.utc).date():
            raise ValueError(f"Expired RustSec exception: {', '.join(ids)} ({expiry})")
        for advisory_id in ids:
            if advisory_id in exceptions:
                raise ValueError(f"Duplicate RustSec exception: {advisory_id}")
            exceptions[advisory_id] = (expiry, owner)
    return exceptions


def live_advisories() -> tuple[set[str], dict[str, object]]:
    result = subprocess.run(
        ["cargo", "audit", "--json"],
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode > 1:
        raise RuntimeError(f"cargo audit failed before completing the scan: {result.stderr}")
    try:
        report = json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError(f"cargo audit did not return JSON: {result.stderr}") from error

    findings = {
        item["advisory"]["id"]
        for item in report.get("vulnerabilities", {}).get("list", [])
    }
    for warnings in report.get("warnings", {}).values():
        findings.update(item["advisory"]["id"] for item in warnings)
    return findings, report


def main() -> int:
    try:
        exceptions = registered_exceptions()
        deny = tomllib.loads(DENY.read_text(encoding="utf-8"))
        ignored = set(deny.get("advisories", {}).get("ignore", []))
        if ignored != set(exceptions):
            missing = sorted(set(exceptions) - ignored)
            unregistered = sorted(ignored - set(exceptions))
            raise ValueError(
                f"deny.toml/register mismatch; missing={missing}, unregistered={unregistered}"
            )

        findings, _ = live_advisories()
        if findings != set(exceptions):
            new = sorted(findings - set(exceptions))
            stale = sorted(set(exceptions) - findings)
            raise ValueError(f"RustSec register is stale; new={new}, resolved={stale}")

        if exceptions:
            print(
                f"RustSec: {len(findings)} live advisories explicitly registered; "
                f"all exceptions expire by {max(expiry for expiry, _ in exceptions.values())}."
            )
        else:
            print("RustSec: no live advisories and no active exceptions.")
        audit_args = ["cargo", "audit"]
        for advisory_id in sorted(findings):
            audit_args.extend(["--ignore", advisory_id])
        subprocess.run(audit_args, cwd=ROOT, check=True)
        subprocess.run(["cargo", "deny", "check"], cwd=ROOT, check=True)
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError) as error:
        print(f"Security gate failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
