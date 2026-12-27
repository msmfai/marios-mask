#!/usr/bin/env python3
"""Build the Pages patcher as one self-contained downloadable HTML file."""

from __future__ import annotations

import argparse
import base64
from html import escape
import json
import re
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
DEFAULT_OUTPUT = ROOT / "MariosMaskBuilder-web.html"


def require_replace(document: str, old: str, new: str, label: str) -> str:
    if document.count(old) != 1:
        raise SystemExit(f"web release: expected one {label}, found {document.count(old)}")
    return document.replace(old, new)


def version_label(version: str) -> str:
    channel = "Experimental" if "-experimental." in version else "Beta"
    return f'<p id="builder-version">{channel} {escape(version)}</p>'


def build(output: Path) -> None:
    html = (SITE / "index.html").read_text(encoding="utf-8")
    styles = (SITE / "styles.css").read_text(encoding="utf-8")
    hero = (SITE / "hero.png").read_bytes()
    controller = (SITE / "n64-controller.svg").read_bytes()
    main = (SITE / "patcher.js").read_text(encoding="utf-8")
    worker = (SITE / "patcher-worker.js").read_text(encoding="utf-8")
    loader = (SITE / "pkg/marios_mask_builder.js").read_text(encoding="utf-8")
    wasm = (SITE / "pkg/marios_mask_builder_bg.wasm").read_bytes()
    version = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
    html = require_replace(
        html, '<p id="builder-version"></p>', version_label(version), "version label"
    )

    loader = require_replace(
        loader,
        "        module_or_path = new URL('marios_mask_builder_bg.wasm', import.meta.url);",
        '        throw new Error("Embedded WASM was not supplied");',
        "generated WASM fallback URL",
    )
    # Chrome blocks module workers created from a blob on a file:// page.
    # The standalone worker has the whole loader and WASM in memory, so it
    # can use the synchronous binding on its own thread without any imports.
    loader = require_replace(
        loader, "export function build_marios_mask(", "function build_marios_mask(",
        "generated patcher export",
    )
    loader = require_replace(
        loader, "export { initSync, __wbg_init as default };", "",
        "generated initialization exports",
    )

    worker = require_replace(
        worker,
        'import init, { build_marios_mask } from "./pkg/marios_mask_builder.js";\n\n',
        "",
        "worker loader import",
    )
    encoded_wasm = base64.b64encode(wasm).decode("ascii")
    worker = require_replace(
        worker,
        "  await init();",
        "  const wasmBytes = Uint8Array.from(atob(\""
        + encoded_wasm
        + "\"), (character) => character.charCodeAt(0));\n"
        "  initSync({module: wasmBytes});",
        "WASM initialization call",
    )
    worker_source = '"use strict";\n' + loader + "\n" + worker

    stable_pattern = re.compile(
        r'const stableVersion = fetch\("stable\.json"\)\n'
        r"  \.then\(\(response\) => response\.json\(\)\)\n"
        r"  \.then\(\(stable\) => stable\.version\)\n"
        r'  \.catch\(\(\) => "latest"\);'
    )
    main, changes = stable_pattern.subn(
        f'const stableVersion = Promise.resolve("{version}");', main
    )
    if changes != 1:
        raise SystemExit(f"web release: expected one stable-version fetch, found {changes}")

    worker_setup = (
        "const standaloneWorkerSource = "
        + json.dumps(worker_source).replace("<", "\\u003c")
        + ";\n"
        "const standaloneWorkerUrl = URL.createObjectURL(\n"
        "  new Blob([standaloneWorkerSource], { type: \"text/javascript\" }),\n"
        ");\n"
        "const worker = new Worker(standaloneWorkerUrl);"
    )
    main = require_replace(
        main,
        'const worker = new Worker(new URL("patcher-worker.js", import.meta.url), { type: "module" });',
        worker_setup,
        "worker construction",
    )

    csp_pattern = re.compile(
        r'<meta\n\s+http-equiv="Content-Security-Policy"\n\s+content="[^"]+"\n\s+>'
    )
    standalone_csp = (
        '<meta http-equiv="Content-Security-Policy" '
        'content="default-src \'none\'; script-src \'unsafe-inline\' \'wasm-unsafe-eval\'; '
        "style-src 'unsafe-inline'; worker-src blob:; img-src data:; "
        "connect-src https://msmfai.github.io/marios-mask/stable.json https://github.com/msmfai/marios-mask/releases/download/ https://release-assets.githubusercontent.com/; "
        "object-src 'none'; base-uri 'none'; form-action 'none'\">"
    )
    html, changes = csp_pattern.subn(standalone_csp, html)
    if changes != 1:
        raise SystemExit(f"web release: expected one CSP declaration, found {changes}")
    hero_uri = "data:image/png;base64," + base64.b64encode(hero).decode("ascii")
    controller_uri = "data:image/svg+xml;base64," + base64.b64encode(controller).decode("ascii")
    html = require_replace(
        html,
        'src="hero.png"',
        f'src="{hero_uri}"',
        "hero image",
    )
    controller_image_count = html.count('src="n64-controller.svg"')
    if controller_image_count != 2:
        raise SystemExit(
            "web release: expected two controller images, found "
            f"{controller_image_count}"
        )
    html = html.replace('src="n64-controller.svg"', f'src="{controller_uri}"')
    html = require_replace(
        html,
        '    <link rel="stylesheet" href="styles.css">',
        "    <style>\n" + styles + "    </style>",
        "stylesheet link",
    )
    html = require_replace(
        html,
        '    <script src="patcher.js" type="module"></script>',
        "    <script type=\"module\">\n" + main + "    </script>",
        "patcher script",
    )
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(html, encoding="utf-8")
    print(f"web release: wrote {output} ({output.stat().st_size} bytes, v{version})")


def check(path: Path) -> None:
    document = path.read_text(encoding="utf-8")
    version = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
    after_title = document.partition("<h1>Mario's Mask</h1>")[2].lstrip()
    if document.count('id="builder-version"') != 1 or not after_title.startswith(version_label(version)):
        raise SystemExit("web release: expected the release version directly below the title")
    required = (
        "Marios-Mask-v",
        "standaloneWorkerSource",
        "new Worker(standaloneWorkerUrl);",
        "marios_mask_builder",
        "Build Mario's Mask",
        "wasm-unsafe-eval",
        "data:image/png;base64,",
        "data:image/svg+xml;base64,",
    )
    for marker in required:
        if marker not in document:
            raise SystemExit(f"web release: missing {marker!r}")
    forbidden = (
        'src="patcher.js"',
        'href="styles.css"',
        'fetch("stable.json")',
        'new URL("patcher-worker.js"',
        'marios_mask_builder_bg.wasm\'',
        'src="hero.png"',
        'src="n64-controller.svg"',
    )
    for marker in forbidden:
        if marker in document:
            raise SystemExit(f"web release: retained external dependency {marker!r}")
    if re.search(r'(?:src|href)="(?:https?:)?//', document):
        raise SystemExit("web release: retained an external asset URL")
    # Four games (Lite and Prerelease at 20 and 30 fps), each carrying the Super Mario 64 world,
    # make the embedded builder about 25 MiB (about 35 MiB as base64). GitHub Pages refuses files
    # over 100 MB; that is the only ceiling.
    if path.stat().st_size > 100_000_000:
        raise SystemExit("web release: standalone HTML exceeds GitHub Pages' 100 MB file limit")
    print(f"web release: PASS ({path.stat().st_size} bytes)")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument("--check", action="store_true")
    arguments = parser.parse_args()
    if arguments.check:
        check(arguments.output)
    else:
        build(arguments.output)
        check(arguments.output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
