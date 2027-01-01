#!/usr/bin/env python3
"""Regression fixtures for GitHub page layout failures."""
import struct
import tempfile
import unittest
from pathlib import Path
from check_github_pages import lint_document


class PageLintTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.png('a.png', 960, 720)
        self.png('b.png', 1400, 1050)

    def png(self, name, width, height):
        (self.root / name).write_bytes(b'\x89PNG\r\n\x1a\n' + struct.pack('>I', 13) + b'IHDR' + struct.pack('>II', width, height))

    def errors(self, text):
        return lint_document(self.root, 'README.md', text)

    def image(self, src='a.png', width=360):
        return f'<img src="{src}" alt="Gameplay screenshot" width="{width}">'

    def test_full_width_is_for_the_readme_logo_only(self):
        logo = 'assets/readme/marios-mask-full.png'
        (self.root / logo).parent.mkdir(parents=True)
        self.png(logo, 1000, 1027)
        self.assertEqual(self.errors(self.image(logo, '100%')), [])
        self.assertTrue(self.errors(self.image(logo, 720)))
        self.assertTrue(self.errors(self.image('a.png', '100%')))

    def test_matching_ratios_with_different_source_dimensions(self):
        self.assertEqual(self.errors(f'| {self.image()} | {self.image("b.png")} |'), [])

    def test_mismatched_ratios(self):
        self.png('b.png', 1280, 720)
        self.assertIn('mismatched aspect ratios', '\n'.join(self.errors(f'| {self.image()} | {self.image("b.png")} |')))

    def test_unsized_markdown_and_wrong_width(self):
        for text in ('![Picture](a.png)', self.image(width=400)):
            with self.subTest(text=text):
                self.assertTrue(self.errors(text))

    def test_missing_alt_missing_asset_and_distortion(self):
        for text in (self.image(width=720).replace('Gameplay screenshot', ''),
                     self.image('missing.png', 720),
                     self.image(width=720).replace('>', ' height="100">')):
            with self.subTest(text=text):
                self.assertTrue(self.errors(text))

    def test_raw_release_url_resolves_to_local_asset(self):
        self.assertEqual(self.errors(self.image('https://raw.githubusercontent.com/msmfai/marios-mask/main/a.png', 720)), [])

    def test_unknown_remote_and_outside_path(self):
        for src in ('https://example.com/a.png', '../outside.png'):
            self.assertTrue(self.errors(self.image(src, 720)))

    def test_gallery_cell_count(self):
        self.assertTrue(self.errors(f'| {self.image()} |'))
        self.assertTrue(self.errors(f'| {self.image()}{self.image()} | empty |'))

    def test_bad_png_and_upscaling(self):
        (self.root / 'a.png').write_bytes(b'broken')
        self.assertTrue(self.errors(self.image(width=720)))
        self.png('a.png', 320, 240)
        self.assertTrue(self.errors(self.image(width=720)))

    def test_byte_budget(self):
        with (self.root / 'a.png').open('ab') as stream:
            stream.write(bytes(3 * 1024 * 1024))
        self.assertTrue(self.errors(self.image(width=720)))


if __name__ == '__main__':
    unittest.main()
