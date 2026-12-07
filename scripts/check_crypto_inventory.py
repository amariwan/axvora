#!/usr/bin/env python3
"""Check crypto inventory shape and dependency versions against Cargo.lock."""

from __future__ import annotations

import json
import tomllib
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
INVENTORY_PATH = ROOT / "docs/security/crypto-inventory.json"
LOCK_PATH = ROOT / "Cargo.lock"
SCHEMA = "axvora.crypto-inventory/v1"
FORBIDDEN_KEYS = {
    "private_key",
    "secret_key",
    "key_material",
    "password",
    "credential",
    "token",
    "pin",
}


def fail(message: str) -> None:
    raise SystemExit(f"crypto inventory check failed: {message}")


def check_no_secrets(value: object, location: str = "inventory") -> None:
    if isinstance(value, dict):
        for key, child in value.items():
            if key.lower() in FORBIDDEN_KEYS:
                fail(f"forbidden secret field at {location}.{key}")
            check_no_secrets(child, f"{location}.{key}")
    elif isinstance(value, list):
        for index, child in enumerate(value):
            check_no_secrets(child, f"{location}[{index}]")


def main() -> None:
    inventory = json.loads(INVENTORY_PATH.read_text(encoding="utf-8"))
    if inventory.get("schema") != SCHEMA:
        fail("unsupported schema")
    entries = inventory.get("entries")
    dependencies = inventory.get("dependencies")
    if not isinstance(entries, list) or not entries:
        fail("entries must be a non-empty array")
    if not isinstance(dependencies, list) or not dependencies:
        fail("dependencies must be a non-empty array")
    ids = [entry.get("id") for entry in entries if isinstance(entry, dict)]
    if len(ids) != len(entries) or any(not item for item in ids) or len(ids) != len(set(ids)):
        fail("entry identifiers must be present and unique")
    for entry in entries:
        if not all(entry.get(key) for key in ("purpose", "algorithms", "protocols", "implementation", "implementation_version", "status", "components")):
            fail(f"entry {entry['id']} is incomplete")
        if entry.get("status") == "production_verified":
            fail("production_verified entries require a reviewed evidence extension, which this schema does not yet support")
    check_no_secrets(inventory)

    lock = tomllib.loads(LOCK_PATH.read_text(encoding="utf-8"))
    locked = {(package["name"], package["version"]) for package in lock.get("package", [])}
    expected = {(item.get("package"), item.get("version")) for item in dependencies if isinstance(item, dict)}
    if len(expected) != len(dependencies) or not expected.issubset(locked):
        missing = sorted(expected - locked)
        fail(f"dependency versions differ from Cargo.lock: {missing}")
    print(f"PASS crypto inventory: {len(entries)} entries, {len(expected)} locked dependencies, no secret fields")


if __name__ == "__main__":
    main()
