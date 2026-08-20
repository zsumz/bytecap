#!/usr/bin/env python3
"""Repository architecture and hygiene checks that do not require Rust."""

from __future__ import annotations

import re
import stat
import sys
import tomllib
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
CRATE = ROOT / "crates" / "bytecap"
MAX_IMPLEMENTATION_LINES = 300
MAX_FACADE_LINES = 120
MAX_RUST_WIDTH = 100


class Checks:
    def __init__(self) -> None:
        self.failures: list[str] = []

    def require(self, condition: bool, message: str) -> None:
        if not condition:
            self.failures.append(message)

    def finish(self) -> int:
        if self.failures:
            print("guardrails failed:", file=sys.stderr)
            for failure in self.failures:
                print(f"  - {failure}", file=sys.stderr)
            return 1
        print("guardrails passed")
        return 0


def relative(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def load_toml(path: Path) -> dict[str, Any]:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def required_files(checks: Checks) -> None:
    names = [
        ".github/actions/setup-rust/action.yml",
        ".github/workflows/ci.yml",
        ".github/workflows/security.yml",
        "Cargo.lock",
        "Cargo.toml",
        "LICENSE",
        "README.md",
        "bytecap-logo.svg",
        "crates/bytecap/Cargo.toml",
        "crates/bytecap/LICENSE",
        "crates/bytecap/src/io_contract.rs",
        "crates/bytecap/src/io_contract_test.rs",
        "crates/bytecap/src/lib.rs",
        "rust-toolchain.toml",
        "scripts/check",
        "scripts/guardrails.py",
        "scripts/package-check",
        "scripts/smoke-smoque",
        "smoke/package.smoke.mts",
        "zrail.lock",
        "zrail.toml",
    ]
    for name in names:
        checks.require((ROOT / name).is_file(), f"missing required file {name}")


def check_workspace(checks: Checks) -> None:
    manifest = load_toml(ROOT / "Cargo.toml")
    workspace = manifest.get("workspace", {})
    expected_package = {
        "version": "0.0.1",
        "edition": "2024",
        "rust-version": "1.96",
        "authors": ["zsumz <shawn@zsumz.com>"],
        "license": "Apache-2.0",
        "readme": "README.md",
        "repository": "https://github.com/zsumz/bytecap",
        "homepage": "https://github.com/zsumz/bytecap",
        "documentation": "https://docs.rs/bytecap",
    }
    checks.require(workspace.get("resolver") == "3", "workspace resolver must be 3")
    checks.require(workspace.get("members") == ["crates/bytecap"], "unexpected workspace members")
    checks.require(
        workspace.get("package") == expected_package,
        "workspace package metadata drift",
    )
    checks.require(
        workspace.get("dependencies")
        == {"tokio": {"version": "1.53.1", "default-features": False}},
        "workspace dependency policy drift",
    )
    rust_lints = workspace.get("lints", {}).get("rust", {})
    checks.require(rust_lints.get("unsafe_code") == "forbid", "unsafe code must remain forbidden")
    clippy = workspace.get("lints", {}).get("clippy", {})
    for lint in ["dbg_macro", "expect_used", "panic", "todo", "unimplemented", "unwrap_used"]:
        checks.require(clippy.get(lint) == "deny", f"Clippy lint {lint} must remain denied")

    crate = load_toml(CRATE / "Cargo.toml")
    package = crate.get("package", {})
    inherited = [
        "version",
        "edition",
        "rust-version",
        "authors",
        "license",
        "readme",
        "repository",
        "homepage",
        "documentation",
    ]
    checks.require(package.get("name") == "bytecap", "unexpected package name")
    checks.require(
        package.get("description")
        == "Byte-bounded I/O that rejects oversized inputs instead of truncating them.",
        "package description drift",
    )
    checks.require(
        package.get("keywords") == ["io", "bytes", "limit", "security", "tokio"],
        "package keyword drift",
    )
    checks.require(
        package.get("categories") == ["asynchronous", "network-programming", "filesystem"],
        "package category drift",
    )
    for key in inherited:
        checks.require(
            package.get(key) == {"workspace": True},
            f"package {key} must inherit from the workspace",
        )
    checks.require(
        package.get("metadata", {}).get("docs", {}).get("rs") == {"all-features": True},
        "docs.rs must build every feature",
    )
    checks.require(
        set(package) == {
            "name",
            "version",
            "edition",
            "rust-version",
            "authors",
            "license",
            "readme",
            "repository",
            "homepage",
            "documentation",
            "description",
            "keywords",
            "categories",
            "metadata",
        },
        "package manifest contains unexpected controls",
    )
    checks.require(
        crate.get("features") == {"default": [], "tokio": ["dep:tokio"]},
        "feature surface drift",
    )
    checks.require(
        crate.get("dependencies") == {"tokio": {"workspace": True, "optional": True}},
        "crate dependency policy drift",
    )
    checks.require(crate.get("lints") == {"workspace": True}, "crate lints must be inherited")
    checks.require(
        set(crate) == {"package", "features", "dependencies", "lints"},
        "crate manifest contains unexpected top-level tables",
    )


def check_lockfile(checks: Checks) -> None:
    lock = load_toml(ROOT / "Cargo.lock")
    checks.require(lock.get("version") == 4, "Cargo.lock format must remain version 4")
    packages = {package.get("name"): package for package in lock.get("package", [])}
    checks.require(
        set(packages) == {"bytecap", "pin-project-lite", "tokio"},
        "lockfile package set drift",
    )
    checks.require(packages.get("bytecap", {}).get("version") == "0.0.1", "root version drift")
    checks.require(
        packages.get("bytecap", {}).get("dependencies") == ["tokio"],
        "root lockfile dependency drift",
    )
    checks.require(packages.get("tokio", {}).get("version") == "1.53.1", "Tokio lock drift")
    checks.require(
        packages.get("pin-project-lite", {}).get("version") == "0.2.17",
        "pin-project-lite lock drift",
    )


def check_toolchain(checks: Checks) -> None:
    toolchain = load_toml(ROOT / "rust-toolchain.toml").get("toolchain", {})
    checks.require(toolchain.get("channel") == "1.97.1", "canonical toolchain drift")
    checks.require(toolchain.get("profile") == "minimal", "toolchain profile must remain minimal")
    checks.require(
        toolchain.get("components") == ["clippy", "rustfmt"],
        "toolchain component drift",
    )


def check_repository(checks: Checks) -> None:
    checks.require(not (ROOT / ".gitmodules").exists(), "Git submodules are not permitted")
    for path in ROOT.rglob(".git"):
        checks.require(path == ROOT / ".git", f"nested Git metadata: {relative(path)}")
    for path in ROOT.rglob("*"):
        if ".git" in path.parts:
            continue
        if path.is_symlink():
            try:
                path.resolve(strict=True).relative_to(ROOT)
            except (FileNotFoundError, ValueError):
                checks.require(False, f"symlink escapes or is broken: {relative(path)}")
    for name in [
        "scripts/check",
        "scripts/guardrails.py",
        "scripts/package-check",
        "scripts/smoke-smoque",
    ]:
        checks.require(
            bool((ROOT / name).stat().st_mode & stat.S_IXUSR),
            f"{name} must be executable",
        )
    for name in [".cargo/config", ".cargo/config.toml", ".cargo/audit.toml"]:
        checks.require(not (ROOT / name).exists(), f"repository-local Cargo config: {name}")
    checks.require(
        (ROOT / "LICENSE").read_bytes() == (CRATE / "LICENSE").read_bytes(),
        "crate and repository license files differ",
    )


def check_text(checks: Checks, path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    name = relative(path)
    checks.require(text.endswith("\n"), f"{name} must end with a newline")
    for number, line in enumerate(text.splitlines(), start=1):
        checks.require("\t" not in line, f"{name}:{number} contains a tab")
        checks.require(line == line.rstrip(), f"{name}:{number} has trailing whitespace")


def rust_files() -> list[Path]:
    return sorted(CRATE.rglob("*.rs"))


def check_rust(checks: Checks) -> None:
    forbidden = {
        r"\bunsafe\b": "unsafe code",
        r"\.unwrap\s*\(": "unwrap",
        r"\.expect\s*\(": "expect",
        r"\bpanic!\s*\(": "panic!",
        r"\btodo!\s*\(": "todo!",
        r"\bunimplemented!\s*\(": "unimplemented!",
        r"\bunreachable!\s*\(": "unreachable!",
        r"\bdbg!\s*\(": "dbg!",
        r"^\s*pub\s+use\s+.*::\*": "wildcard public re-export",
        r"#\s*\[\s*allow\s*\(": "lint suppression",
    }
    facade_item = re.compile(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:fn|struct|enum|trait|impl)\b",
        re.MULTILINE,
    )
    for path in rust_files():
        text = path.read_text(encoding="utf-8")
        name = relative(path)
        lines = text.splitlines()
        is_facade = path.name in {"lib.rs", "mod.rs", "tokio.rs"}
        maximum = MAX_FACADE_LINES if is_facade else MAX_IMPLEMENTATION_LINES
        checks.require(len(lines) <= maximum, f"{name} has {len(lines)} lines; maximum is {maximum}")
        checks.require(text.startswith("//!"), f"{name} must start with module documentation")
        for number, line in enumerate(lines, start=1):
            checks.require(
                len(line) <= MAX_RUST_WIDTH,
                f"{name}:{number} has {len(line)} columns; maximum is {MAX_RUST_WIDTH}",
            )
        for pattern, label in forbidden.items():
            checks.require(re.search(pattern, text, re.MULTILINE) is None, f"{name} contains {label}")
        if "#[test]" in text:
            checks.require(path.name.endswith("_test.rs"), f"tests must be sibling files: {name}")
        if is_facade:
            checks.require(not facade_item.search(text), f"facade contains implementation: {name}")


def check_modules(checks: Checks) -> None:
    facade = (CRATE / "src" / "lib.rs").read_text(encoding="utf-8")
    declarations = set(re.findall(r"^(?:pub )?mod ([a-zA-Z0-9_]+);$", facade, re.MULTILINE))
    expected = {
        path.stem
        for path in (CRATE / "src").glob("*.rs")
        if path.name != "lib.rs"
    }
    checks.require(declarations == expected, "lib.rs module declarations do not match source files")


def check_contract(checks: Checks) -> None:
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    library = (CRATE / "src" / "lib.rs").read_text(encoding="utf-8")
    checks.require(
        "Byte-bounded I/O that rejects oversized inputs instead of truncating them." in readme,
        "README tagline drift",
    )
    checks.require("proves the reader reported EOF" in readme, "README core promise drift")
    checks.require("## Contract" in readme, "README contract is missing")
    checks.require("one-byte" in readme, "overflow-probe contract is missing")
    checks.require(
        "pub use sync_io::{copy, read_to_end, read_to_string};" in library,
        "synchronous public API drift",
    )
    checks.require("pub mod tokio;" in library, "Tokio namespace drift")


def check_legacy_name(checks: Checks) -> None:
    legacy_package = "hard" + "-limit"
    legacy_crate = "hard" + "_limit"
    ignored = {".git", "__pycache__", "target"}
    for path in sorted(ROOT.rglob("*")):
        if not path.is_file() or not ignored.isdisjoint(path.parts):
            continue
        text = path.read_text(encoding="utf-8")
        checks.require(legacy_package not in text, f"legacy package name in {relative(path)}")
        checks.require(legacy_crate not in text, f"legacy crate name in {relative(path)}")


def main() -> int:
    checks = Checks()
    required_files(checks)
    check_workspace(checks)
    check_lockfile(checks)
    check_toolchain(checks)
    check_repository(checks)
    ignored = {".git", "__pycache__", "target"}
    for path in sorted(ROOT.rglob("*")):
        if path.is_file() and ignored.isdisjoint(path.parts):
            check_text(checks, path)
    check_rust(checks)
    check_modules(checks)
    check_contract(checks)
    check_legacy_name(checks)
    return checks.finish()


if __name__ == "__main__":
    raise SystemExit(main())
