"""Local protocol regression tests, no client or open world needed."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import save


class SaveTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.log = Path(folder.name) / "client.log"
        self.log.write_bytes(b"iceandfire:save 1 1 start\niceandfire:save 1 1 complete\n")

    def run_save(self, events=b"", reply=None, grace=0):
        def request(_):
            with self.log.open("ab") as f:
                f.write(events)
            return reply if reply is not None else {"error": save.NO_ANSWER}

        with patch.object(save, "request", side_effect=request) as issue:
            try:
                return save.save(None, self.log, grace=grace)
            finally:
                issue.assert_called_once()

    def test_direct_reply(self):
        self.assertEqual(self.run_save(reply={"ok": True}), {"ok": True, "late": False})

    def test_late_completion(self):
        def finish(_):
            with self.log.open("ab") as f:
                f.write(b"plete\r\n")

        with patch.object(save.time, "sleep", side_effect=finish):
            result = self.run_save(b"iceandfire:save 1 2 start\r\niceandfire:save 1 2 com", grace=1)
        self.assertEqual(result, {"ok": True, "late": True})

    def test_fail_closed(self):
        for events in (
            b"",
            b"iceandfire:save 1 2 complete\n",
            b"iceandfire:save 1 2 start\niceandfire:save 2 2 complete\n",
            b"iceandfire:save 1 2 start\niceandfire:save 1 3 complete\n",
            b"iceandfire:save 1 2 start\niceandfire:save 1 3 start\niceandfire:save 1 3 complete\n",
        ):
            with self.subTest(events=events), self.assertRaises(RuntimeError):
                self.run_save(events)
        with self.assertRaises(TimeoutError):
            self.run_save(b"iceandfire:save 1 2 start\n")
        with self.assertRaisesRegex(RuntimeError, "storage failed"):
            self.run_save(b"Ice and Fire could not save Myrmex colonies in overworld\n", {"ok": True})
        with self.assertRaisesRegex(RuntimeError, "disk full"):
            self.run_save(reply={"error": "disk full"})


if __name__ == "__main__":
    unittest.main()
