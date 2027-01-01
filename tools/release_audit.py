#!/usr/bin/env python3
"""Audit the complete public history for the patcher and project-site boundary."""

from __future__ import annotations

import argparse
import hashlib
import subprocess
import sys
from pathlib import Path


ALLOWED_TOP_LEVEL = {
    ".github",
    ".gitignore",
    "android",
    "assets",
    "LICENSE",
    "PROVENANCE.md",
    "README.md",
    "RELEASE_NOTES.md",
    "VERSION",
    "packaging",
    "patcher",
    "site",
    "tools",
}
FORBIDDEN_SUFFIXES = {
    ".7z", ".a", ".aif", ".aiff", ".bin", ".bps", ".dll", ".dylib", ".elf",
    ".exe", ".gz", ".iso", ".jpg", ".jpeg", ".mid", ".midi", ".mm2p", ".n64",
    ".o", ".png", ".rar", ".rom", ".sav", ".so", ".tar", ".v64", ".wav",
    ".xdelta", ".zip", ".z64",
}
FORBIDDEN_ROOTS = {
    "app", "assets", "build", "docs", "extracted", "out", "patches", "src",
    "state", "test", "toolchain",
}
# One transparent recipe per ROM the release offers: Lite and Prerelease at 20 and 30 fps.
RECIPES = {
    "lite-20": "patcher/recipe/lite-20.mmrecipe",
    "lite-30": "patcher/recipe/lite-30.mmrecipe",
    "prerelease-20": "patcher/recipe/prerelease-20.mmrecipe",
    "prerelease-30": "patcher/recipe/prerelease-30.mmrecipe",
}
EXPECTED_RECIPE_SHA256 = {
    "lite-20": "e4d7a85c96aab3dffb0c5899c90e4722d545c0f79c48ba77b0f6902bc6c95592",
    "lite-30": "8c55295fde953b553c33d9030931dbe53b3560be015344afcd90f74d8dd19bf5",
    "prerelease-20": "66a7a7f3d4371de50cbe7115a61e6c000416ed6d8a6c8a5c4ca892f03f4ad68d",
    "prerelease-30": "e41d8de7148ae8f7cb91c001606f08739dfb7e9181bb6aecacca619bbeb95bd0",
}
REVIEWED_MEDIA_SHA256 = {
    "assets/readme/marios-mask-full.png": (
        "dde612ffd8bd36a9d97f1c3b1c2a4016e613f88cc4f531035b22cf2d3619c33f",
    ),
    "assets/readme/bridge.png": (
        "4af82068f4c089eb880b9cc5e171b74114c424e902b5019184de344217ce6ae3",
    ),
    "assets/readme/features.png": (
        "8312049a388b7ce9b746b611d6a118e39d8e5f69230af7cafa94098d9a5d421e",
    ),
    "assets/readme/king-bob-omb.png": (
        "49f7fe5db4ed8be7bde70dde9f659d72e7aa88d6ea230f5d4d33782432c9dfba",
    ),
    "assets/readme/lulu.png": (
        "18a55d4152be03b985bba32e3451d23f64ddeab992a57e607cb1fea50a4fb380",
    ),
    "assets/readme/marios-mask.png": (
        "e9841c085424aaa5dfd14d8138dea473a797459224a59f47d6dfffcb40203492",
        "dde612ffd8bd36a9d97f1c3b1c2a4016e613f88cc4f531035b22cf2d3619c33f",
    ),
    "site/readme-screenshots/link-lethal-lava-land.png": (
        "ae42f95a231a8baa4217418ed19c60104cd5d7cb56e3ccfbd49907da457b0f10",
    ),
    "site/readme-screenshots/link-whomps-fortress.png": (
        "f0ee2e3a313a09354c8d2636ea77fac6d1c8e3964621b9f1d7d67d51c54f72c0",
    ),
    "site/readme-screenshots/zora-jolly-roger-bay.png": (
        "61de7cadd93e3d390de242edf551da3dafe9af320186b10047e8ad0db20806e1",
    ),
    "assets/juno-logo.png": (
        "771286cb1173c678d0d6cbaac45653e66d732c92cbc66bb977c8850c6b1e2c95",
    ),
    # Reviewed public-page presentation screenshot; pin every replacement.
    "site/hero.png": (
        "a9f21543124d61b09840bf05fffe78e8261399d87ae8f8e1c496fc511337c315",
        "e459880a0305c977c0e1cae562b1bb82f157e0f4b6bcc769c3b94ab86f5f7353",
    ),
    "site/readme-screenshots/brothers-mask-inventory.png": (
        "8f2333e07fd11a9a56f9cdb039073a4f05028512f34cd1bfd73d3213c6864bd1",
    ),
    "site/readme-screenshots/mario-bomb.png": (
        "5e9d30f61173a861f9d079e1ff035e43a0692d64f5345b3333ac2613528f219a",
    ),
    "site/readme-screenshots/mario-swimming.png": (
        "dd469a2fc9ce08c6306236a1d5ab398e7d66be2dfcd7f5d496eef2cbffe7f45c",
    ),
}
REQUIRED = {
    ".github/workflows/android-release.yml",
    ".github/workflows/binary-release.yml",
    ".github/workflows/project-pages.yml",
    ".github/workflows/release-audit.yml",
    ".gitignore",
    "LICENSE",
    "PROVENANCE.md",
    "README.md",
    "RELEASE_NOTES.md",
    "VERSION",
    "packaging/audit_binary_package.py",
    "packaging/audit_android_package.py",
    "packaging/macos/Info.plist",
    "patcher/Cargo.lock",
    "patcher/Cargo.toml",
    "patcher/recipe/FORMAT.md",
    "patcher/recipe/REPORT.md",
    *RECIPES.values(),
    "patcher/build.rs",
    "patcher/src/bin/recipe_tool.rs",
    "patcher/src/derived.rs",
    "patcher/src/lib.rs",
    "patcher/src/oot_common.rs",
    "patcher/src/variants.rs",
    "patcher/vendor/crunch64/Cargo.toml",
    "patcher/vendor/crunch64/LICENSE",
    "patcher/src/oot.rs",
    "patcher/src/main.rs",
    "patcher/src/recipe.rs",
    "patcher/src/android.rs",
    "patcher/src/web.rs",
    "android/README.md",
    "android/app/build.gradle",
    "android/app/src/main/AndroidManifest.xml",
    "android/app/src/main/java/io/github/msmfai/mariosmask/MainActivity.java",
    "android/build.gradle",
    "android/gradle.properties",
    "android/settings.gradle",
    "assets/juno-logo.png",
    "site/README.md",
    "site/hero.png",
    "site/index.html",
    "site/patcher-worker.js",
    "site/patcher.js",
    "site/speedruns.html",
    "site/speedruns.js",
    "site/speedruns.json",
    "site/stable.json",
    "site/styles.css",
    "tools/check_project_site.py",
    "tools/release_audit.py",
}
N64_MAGICS = {
    bytes.fromhex("80371240"),
    bytes.fromhex("37804012"),
    bytes.fromhex("40123780"),
}
RECIPE_LAYOUTS = {
    b"MMRECP01": (116, 112, {0, 1, 3}),
    b"MMRECP02": (148, 144, {0, 1, 3, 4}),
    b"MMRECP03": (148, 144, {0, 1, 3, 4}),
}
# Every ROM carries the Super Mario 64 world, which the builder compresses after rebuilding the
# uncompressed image; its recipes are about 20-22 MiB.
MAX_RECIPE_BYTES = 32 * 1024 * 1024
MAX_OUTPUT_BYTES = 128 * 1024 * 1024
MAX_COMMANDS = 8_000_000


def git(tree: Path, *arguments: str, binary: bool = False) -> bytes | str:
    result = subprocess.run(
        ["git", "-C", str(tree), *arguments],
        check=True,
        capture_output=True,
    ).stdout
    return result if binary else result.decode("utf-8")


def forbidden_path(name: str) -> str | None:
    path = Path(name)
    if not path.parts:
        return "empty path"
    if name in REVIEWED_MEDIA_SHA256:
        return None
    if path.parts[0] not in ALLOWED_TOP_LEVEL:
        return "outside the standalone-patcher boundary"
    if path.parts[0] in FORBIDDEN_ROOTS:
        return "private development/source root"
    if path.suffix.lower() in FORBIDDEN_SUFFIXES:
        return f"forbidden binary/media extension {path.suffix}"
    if any(part in {".work", "target", "__pycache__"} for part in path.parts):
        return "generated or private-input directory"
    return None


def parse_recipe(data: bytes) -> str | None:
    if len(data) > MAX_RECIPE_BYTES:
        return f"transparent recipe exceeds {MAX_RECIPE_BYTES} bytes"
    layout = RECIPE_LAYOUTS.get(data[:8])
    if layout is None:
        return "unsupported transparent recipe header"
    header_size, command_count_offset, copy_opcodes = layout
    if len(data) < header_size:
        return "unsupported transparent recipe header"
    output_size = int.from_bytes(data[8:16], "little")
    command_count = int.from_bytes(
        data[command_count_offset:command_count_offset + 4], "little"
    )
    if output_size > MAX_OUTPUT_BYTES:
        return "declared output exceeds size limit"
    if command_count > MAX_COMMANDS:
        return "declared command count exceeds limit"

    cursor = header_size
    produced = 0
    for index in range(command_count):
        if cursor >= len(data):
            return f"command {index} is truncated"
        opcode = data[cursor]
        cursor += 1
        if opcode in copy_opcodes:
            if cursor + 8 > len(data):
                return f"command {index} is truncated"
            offset = int.from_bytes(data[cursor:cursor + 4], "little")
            length = int.from_bytes(data[cursor + 4:cursor + 8], "little")
            cursor += 8
            if length == 0:
                return f"command {index} has zero length"
            if opcode == 3 and offset >= produced:
                return f"command {index} references unwritten output"
        elif opcode == 2:
            if cursor + 4 > len(data):
                return f"command {index} is truncated"
            length = int.from_bytes(data[cursor:cursor + 4], "little")
            cursor += 4
            if length == 0 or cursor + length > len(data):
                return f"literal command {index} is empty or truncated"
            cursor += length
        else:
            return f"command {index} has unknown opcode {opcode}"
        produced += length
        if produced > output_size:
            return f"command {index} exceeds the declared output size"

    if produced != output_size:
        return f"commands produce {produced} bytes, expected {output_size}"
    if cursor != len(data):
        return "recipe has trailing bytes"
    return None


def inspect_blob(name: str, data: bytes) -> str | None:
    expected_media = REVIEWED_MEDIA_SHA256.get(name)
    if expected_media is not None:
        digest = hashlib.sha256(data).hexdigest()
        if digest not in expected_media:
            return f"reviewed media SHA-256 changed to {digest}"
        return None
    if name.endswith(".mmrecipe"):
        return parse_recipe(data)
    if data.startswith(bytes.fromhex("28b52ffd")):
        return "opaque Zstandard payload"
    if data[:4] in N64_MAGICS:
        return "N64 ROM header"
    if b"\0" in data:
        return "unexpected binary payload"
    try:
        data.decode("utf-8")
    except UnicodeDecodeError:
        return "non-UTF-8 payload"
    return None


def current_files(tree: Path) -> list[str]:
    return [name for name in git(tree, "ls-files", "-z").split("\0") if name]


def historical_blobs(tree: Path) -> list[tuple[str, str]]:
    lines = git(tree, "rev-list", "--objects", "--all").splitlines()
    result: list[tuple[str, str]] = []
    for line in lines:
        if " " not in line:
            continue
        object_id, name = line.split(" ", 1)
        if git(tree, "cat-file", "-t", object_id).strip() == "blob":
            result.append((object_id, name))
    return result


def audit(tree: Path) -> list[str]:
    failures: list[str] = []
    for required in sorted(REQUIRED):
        if not (tree / required).is_file():
            failures.append(f"{required}: required file is missing")

    # Every previously reviewed presentation blob remains valid history, but
    # the final digest in each tuple is the only version allowed in HEAD.
    for name, reviewed_digests in REVIEWED_MEDIA_SHA256.items():
        current_media = tree / name
        if current_media.is_file():
            digest = hashlib.sha256(current_media.read_bytes()).hexdigest()
            if digest != reviewed_digests[-1]:
                failures.append(
                    f"{name}: current SHA-256 {digest} does not match "
                    f"reviewed HEAD pin {reviewed_digests[-1]}"
                )

    seen: set[str] = set()
    for object_id, name in historical_blobs(tree):
        reason = forbidden_path(name)
        if reason:
            failures.append(f"history contains {name}: {reason}")
            continue
        if object_id in seen:
            continue
        seen.add(object_id)
        data = git(tree, "cat-file", "blob", object_id, binary=True)
        reason = inspect_blob(name, data)
        if reason:
            failures.append(f"history blob {name}: {reason}")

    for variant, recipe in RECIPES.items():
        current_recipe = tree / recipe
        if not current_recipe.is_file():
            continue
        digest = hashlib.sha256(current_recipe.read_bytes()).hexdigest()
        print(f"transparent recipe {variant} SHA-256: {digest}")
        if digest != EXPECTED_RECIPE_SHA256[variant]:
            failures.append(
                f"{recipe}: SHA-256 {digest} does not match the reviewed release pin"
            )
    for name in current_files(tree):
        if name.endswith(".mmrecipe") and name not in RECIPES.values():
            failures.append(f"{name}: recipe is not one of the pinned release variants")
    return failures


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tree", type=Path, default=Path.cwd())
    tree = parser.parse_args().tree.resolve()
    failures = audit(tree)
    if failures:
        print("Public-history audit failed:", file=sys.stderr)
        for failure in failures:
            print(f"  - {failure}", file=sys.stderr)
        return 1
    print("Public-history audit passed: every reachable ref is distribution-only")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
