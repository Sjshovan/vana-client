"""Run with python -m unittest discover -s scripts -p test_server_profile.py."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile


class Profiles(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.base = self.root / "base.zip"
        self.patch = self.root / "patch.zip"
        with zipfile.ZipFile(self.base, "w") as z:
            for path in ("VTABLE.DAT", "FTABLE.DAT", "FFXiMain.dll", "ROM/0/1.DAT"):
                z.writestr("SquareEnix/FINAL FANTASY XI/" + path, b"example")
        with zipfile.ZipFile(self.patch, "w") as z:
            z.writestr("SquareEnix/FINAL FANTASY XI/ROM/0/1.DAT", b"changed")

    def run_tool(self, *paths, url="https://files.example.org/game/"):
        return subprocess.run(
            [sys.executable, str(Path(__file__).with_name("server_profile.py")),
             "--name", "Local", "--host", "192.168.1.8", "--url", url, *paths],
            capture_output=True, text=True, check=False)

    def test_base_and_patch(self):
        result = self.run_tool(self.base, self.patch)
        self.assertEqual(result.returncode, 0, result.stderr)
        doc = json.loads(result.stdout)
        self.assertEqual(doc["server"], "192.168.1.8")
        base, patch = doc["archives"]
        self.assertEqual(base["sha256"], hashlib.sha256(self.base.read_bytes()).hexdigest())
        self.assertEqual(base["size"], self.base.stat().st_size)
        self.assertEqual([base["build"], patch["build"]], [1, 2])
        self.assertEqual(patch["url"], "https://files.example.org/game/patch.zip")

    def test_refuses_incomplete_base_unsafe_paths_and_private_urls(self):
        self.assertNotEqual(self.run_tool(self.patch).returncode, 0)
        self.assertNotEqual(self.run_tool(self.base, url="https://secret@example.org/files").returncode, 0)
        with zipfile.ZipFile(self.patch, "a") as z:
            z.writestr("../other.dat", b"wrong")
        self.assertNotEqual(self.run_tool(self.base, self.patch).returncode, 0)
