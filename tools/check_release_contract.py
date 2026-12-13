#!/usr/bin/env python3
"""Check the coupled version and recipe pins for a public release."""

from __future__ import annotations

import hashlib
import json
import plistlib
import re
from pathlib import Path

import release_audit


ROOT = Path(__file__).resolve().parent.parent


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def package_version(document: str, header: str, name: str | None = None) -> str:
    for block in re.split(r"(?=^\[\[?[^\n]+\]\]?\s*$)", document, flags=re.MULTILINE):
        lines = block.splitlines()
        if not lines or lines[0].strip() != header:
            continue
        if name is not None and not re.search(
            rf'^name\s*=\s*"{re.escape(name)}"\s*$', block, flags=re.MULTILINE
        ):
            continue
        match = re.search(r'^version\s*=\s*"([^"]+)"\s*$', block, flags=re.MULTILINE)
        require(match is not None, f"{header} version is missing")
        return match.group(1)
    raise AssertionError(f"{header} package {name or ''} is missing".rstrip())


def main() -> int:
    version = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
    cargo_version = package_version(
        (ROOT / "patcher/Cargo.toml").read_text(encoding="utf-8"), "[package]"
    )
    lock_version = package_version(
        (ROOT / "patcher/Cargo.lock").read_text(encoding="utf-8"),
        "[[package]]",
        "marios-mask-builder",
    )
    notes = (ROOT / "RELEASE_NOTES.md").read_text(encoding="utf-8")
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    report = (ROOT / "patcher/recipe/REPORT.md").read_text(encoding="utf-8")
    library = (ROOT / "patcher/src/lib.rs").read_text(encoding="utf-8")
    android_build = (ROOT / "android/app/build.gradle").read_text(encoding="utf-8")
    android_manifest = (ROOT / "android/app/src/main/AndroidManifest.xml").read_text(
        encoding="utf-8"
    )
    release_workflow = (ROOT / ".github/workflows/binary-release.yml").read_text(
        encoding="utf-8"
    )
    android_workflow = (ROOT / ".github/workflows/android-release.yml").read_text(
        encoding="utf-8"
    )
    stable = json.loads((ROOT / "site/stable.json").read_text(encoding="utf-8"))
    with (ROOT / "packaging/macos/Info.plist").open("rb") as handle:
        macos = plistlib.load(handle)
    variants = (ROOT / "patcher/src/variants.rs").read_text(encoding="utf-8")

    require(version == cargo_version, "VERSION and Cargo.toml disagree")
    require(version == lock_version, "VERSION and Cargo.lock disagree")
    require(not version.endswith("-dev"), "release version still has the -dev suffix")
    require(
        macos["CFBundleVersion"] == version,
        "VERSION and macOS CFBundleVersion disagree",
    )
    require(
        macos["CFBundleShortVersionString"] == version,
        "VERSION and macOS CFBundleShortVersionString disagree",
    )
    # Stable releases are "Beta X.Y.Z"; experimental releases carry an
    # "-experimental.DATE.COMMIT" VERSION and their own title.
    channel = "Experimental" if "-experimental." in version else "Beta"
    require(
        notes.startswith(f"# Mario's Mask {channel} {version}\n"),
        "release notes title does not match VERSION",
    )
    require(
        'rootProject.file("../VERSION")' in android_build
        and "versionName releaseVersion" in android_build,
        "Android versionName is not derived from VERSION",
    )
    permissions = re.findall(r'<uses-permission\s+android:name="([^"]+)"', android_manifest)
    require(
        android_manifest.count("<uses-permission") == len(permissions)
        and permissions == ["android.permission.INTERNET"],
        "Android builder must use the document picker; its only permission is INTERNET "
        "(for the update check)",
    )
    android_asset = "MariosMaskBuilder-android.apk"
    # Release notes list only what changed; the downloads are in the README.
    require(android_asset in readme, "README omits the Android APK")
    require(android_asset in release_workflow, "tag workflow omits the Android APK")
    require(android_asset in android_workflow, "Android workflow uses the wrong asset name")
    require(stable["assets"].get("android") == android_asset, "site Android asset disagrees")

    for variant, path in release_audit.RECIPES.items():
        recipe = (ROOT / path).read_bytes()
        digest = hashlib.sha256(recipe).hexdigest()
        require(
            digest == release_audit.EXPECTED_RECIPE_SHA256[variant],
            f"{variant} recipe SHA-256 does not match release_audit.py",
        )
        require(recipe[:8] == b"MMRECP03", f"{variant} recipe header is invalid")
        image_sha256 = recipe[112:144].hex()
        require(image_sha256 in report, f"{variant} image SHA-256 is missing from REPORT.md")
        require(f'"../recipe/{variant}.mmrecipe' not in variants, "recipes must be embedded from OUT_DIR")
        require(f'name: "{variant}",' in variants, f"{variant} is missing from variants.rs")
    output_sha1 = re.findall(r'output_sha1: "([0-9a-f]{40})"', variants)
    require(len(output_sha1) == len(release_audit.RECIPES), "variants.rs output SHA-1 pins are incomplete")
    for digest in output_sha1:
        require(digest in report, f"output SHA-1 {digest} is missing from REPORT.md")
    require("OUTPUT_SHA1" not in library, "lib.rs still pins a single output")

    print(f"release contract OK: v{version}, {len(output_sha1)} variants")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
