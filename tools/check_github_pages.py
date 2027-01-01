#!/usr/bin/env python3
"""Lint GitHub Markdown image layout without network access or third-party packages.

Use 360px images in two-column galleries and 720px standalone images, except the full-width README logo. GitHub
scales these down on narrow screens. Keep natural aspect ratios (no height or
CSS overrides); paired local images must differ in rendered height by <=2px.
Remote release images in this repository are checked against local assets.
The legacy stone-door release image is the sole external, width-only exception.
This is source linting, not a guarantee about GitHub's browser rendering.
"""
from __future__ import annotations

import argparse
from html.parser import HTMLParser
from pathlib import Path
import re
import struct
from urllib.parse import unquote, urlparse

ROOT = Path(__file__).resolve().parents[1]
LEGACY_IMAGE = 'https://github.com/msmfai/marios-mask/releases/download/v0.9.0/brothers-mask-stone-door-wobble.png'
RAW_PREFIX = 'https://raw.githubusercontent.com/msmfai/marios-mask/main/'


class Images(HTMLParser):
    def __init__(self):
        super().__init__()
        self.images = []
        self.errors = []

    def handle_starttag(self, tag, attrs):
        if tag != 'img':
            return
        if len(dict(attrs)) != len(attrs):
            self.errors.append('duplicate image attributes')
        self.images.append(dict(attrs))


def dimensions(path: Path) -> tuple[int, int]:
    with path.open('rb') as stream:
        header = stream.read(24)
    if len(header) != 24 or header[:8] != b'\x89PNG\r\n\x1a\n' or header[12:16] != b'IHDR':
        raise ValueError('expected a PNG with an IHDR header')
    width, height = struct.unpack('>II', header[16:24])
    if not width or not height:
        raise ValueError('zero image dimension')
    return width, height


def lint_document(root: Path, filename: str, text: str) -> list[str]:
    errors = []
    def fail(line, message):
        errors.append(f'{filename}:{line}: {message}')
    in_fence = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith(('```', '~~~')):
            in_fence = not in_fence
        if in_fence:
            continue
        if re.search(r'!\[', line):
            fail(number, 'use <img> with an explicit width, not an unsized Markdown image')
        parser = Images()
        parser.feed(line)
        for error in parser.errors:
            fail(number, error)
        images = parser.images
        if '<img' in line.lower() and not images:
            fail(number, 'keep each complete image tag on one line')
        if not images:
            continue
        gallery = line.strip().startswith('|')
        if gallery and (len(images) != 2 or any(len(ImagesInCell(cell)) != 1 for cell in line.strip().strip('|').split('|'))):
            fail(number, 'gallery rows must have two cells with one image each')
        expected_width = 360 if gallery else 720
        heights = []
        for attrs in images:
            src = attrs.get('src') or ''
            if not (attrs.get('alt') or '').strip():
                fail(number, 'image needs descriptive alt text')
            logo = filename == 'README.md' and not gallery and src == 'assets/readme/marios-mask-full.png'
            display_width = '100%' if logo else str(expected_width)
            if attrs.get('width') != display_width:
                fail(number, f'image width must be {display_width} for this layout')
            if any(key in attrs for key in ('height', 'style', 'srcset')):
                fail(number, 'do not override natural aspect ratio or responsive sizing')
            if src == LEGACY_IMAGE:
                if gallery:
                    fail(number, 'external legacy image cannot be used in a size-checked gallery')
                continue
            local = src[len(RAW_PREFIX):] if src.startswith(RAW_PREFIX) else src
            if urlparse(local).scheme or local.startswith('//'):
                fail(number, 'image must be local or use this repository’s canonical raw URL')
                continue
            path = (root / unquote(local)).resolve()
            if not path.is_relative_to(root.resolve()) or not src or not path.is_file():
                fail(number, f'image file missing or outside repository: {src}')
                continue
            try:
                width, height = dimensions(path)
            except (ValueError, OSError) as exc:
                fail(number, f'{src}: {exc}')
                continue
            if path.stat().st_size > 3 * 1024 * 1024:
                fail(number, f'image exceeds the 3 MiB page budget: {src}')
            if width < expected_width:
                fail(number, f'image would be enlarged beyond its source resolution: {src}')
            heights.append(expected_width * height / width)
        if gallery and len(heights) == 2 and abs(heights[0] - heights[1]) > 2:
            fail(number, 'paired images have mismatched aspect ratios (>2px height difference)')
    return errors


def ImagesInCell(text):
    parser = Images()
    parser.feed(text)
    return parser.images


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=ROOT)
    args = parser.parse_args()
    errors = []
    for filename in ('README.md', 'RELEASE_NOTES.md'):
        errors.extend(lint_document(args.root, filename, (args.root / filename).read_text()))
    if errors:
        print('\n'.join(errors))
        return 1
    print('GitHub pages: image sizing, gallery proportions, alt text, asset paths and byte budgets pass')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
