import gzip
import json
import unittest

from check import inspect, payload, PRIVATE
from sanitize import sanitize


class PrivacyTests(unittest.TestCase):
    def test_identifiers(self):
        home = b'C:' + b'\\\\Users\\\\' + b'Example'
        for data in (home, b'/home' + b'/Example', b'DESKTOP-' + b'1234567',
                     b'instances/' + b'0' * 32, b'GHp_' + b'x' * 36, b'PLAYER123'):
            with self.assertRaises(SystemExit):
                inspect(payload(gzip.compress(data)), [b'player123'], 'test')
        inspect(b'%LOCALAPPDATA%/example', [], 'test')

    def test_sensitive_filenames(self):
        for path in (b'capture.DMP', b'docs/packets.bin', b'.env', b'private.zip'):
            self.assertRegex(path, PRIVATE)
        self.assertNotRegex(b'notes.md', PRIVATE)

    def test_sanitize_nested_paths_and_overlapping_names(self):
        source = json.dumps({'profile': 'C:' + '\\Users\\Example\\test', 'world': 'PLAYER123'})
        result = sanitize(source.encode(), {'player': 'user', 'player123': 'world'})
        self.assertEqual(json.loads(result), {'profile': '<HOME>\\test', 'world': 'world'})
