import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check_bundle


class BundleTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.parent = Path(temp.name)

    def bundle(self, files, entries=None):
        data = json.loads((check_bundle.SCHEMAS / "examples/distribution.json").read_bytes())
        data["inventory"] = entries if entries is not None else [
            {"path": name, "bytes": len(content), "digest": "sha256:" + hashlib.sha256(content).hexdigest()}
            for name, content in sorted(files.items())
        ]
        raw = (json.dumps(data) + "\n").encode()
        root = self.parent / hashlib.sha256(raw).hexdigest()
        root.mkdir()
        (root / "distribution.json").write_bytes(raw)
        for name, content in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        return root

    def test_extra_files_missing_roles_and_mismatched_content_are_rejected(self):
        root = self.bundle({"bin/meowy": b"tool"})
        with self.assertRaisesRegex(ValueError, "missing components"):
            check_bundle.validate(root)
        (root / "bin/meowy").write_bytes(b"edit")
        with self.assertRaisesRegex(ValueError, "digest mismatch"):
            check_bundle.validate(root)
        (root / "extra").write_bytes(b"")
        with self.assertRaisesRegex(ValueError, "inventory"):
            check_bundle.validate(root)

    def test_duplicate_json_and_symlinks_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "duplicate JSON"):
            check_bundle.record([("version", 1), ("version", 1)])
        root = self.bundle({})
        (root / "link").symlink_to("distribution.json")
        with self.assertRaisesRegex(ValueError, "file type"):
            check_bundle.validate(root)

    def test_unsorted_and_repeated_members_are_rejected(self):
        files = {"b": b"", "a": b""}
        a, b = [{"path": name, "bytes": 0, "digest": "sha256:" + hashlib.sha256(b"").hexdigest()}
                for name in ("a", "b")]
        for entries in ([a, a], [b, a]):
            with self.subTest(entries=entries), self.assertRaisesRegex(ValueError, "inventory"):
                check_bundle.validate(self.bundle(files, entries))

    def test_library_resolution_rejects_external_missing_and_unnamed_dependencies(self):
        root = self.parent
        (root / "lib").mkdir()
        local = root / "lib/tool.so"
        local.touch()
        for line in ["libc.so.6 => not found", f"lib.so => {local} (0x10)",
                     "/usr/lib/tool.so (0x20)", f"outside/tool.so => {local} (0x10)"]:
            with self.subTest(line=line), patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0, line)):
                with self.assertRaises(ValueError):
                    check_bundle.libraries(root, "meowy")
        valid = f"linux-vdso.so.1 (0x20)\ntool.so => {local} (0x1)\nlibc.so.6 => /lib/libc.so.6 (0x1)"
        with patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0, valid)):
            check_bundle.libraries(root, "meowy")


if __name__ == "__main__":
    unittest.main()
