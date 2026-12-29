"""Small offline tests for brain_lanes resource isolation and failure handling."""
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch

import brain_lanes as runner


class FakeProcess:
    pid = 424242

    def __init__(self, *args, **kwargs):
        self.returncode = None

    def poll(self):
        return self.returncode

    def terminate(self):
        self.returncode = 0

    def wait(self, timeout=None):
        self.returncode = 0
        return 0


class LaneTests(unittest.TestCase):
    def test_lane_uses_private_copy_and_leaves_frozen_input_untouched(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "frozen.words"
            source.write_bytes(b"frozen weights")
            source_bytes = source.read_bytes()

            def hear(port, path, body=None):
                if path == "/state":
                    return b"{}"
                self.assertEqual(path, "/hear")
                return b'{"reply":{"drafts":[]}}'

            with patch.object(runner, "PROGRAM", Path("/bin/true")), \
                    patch.object(runner, "ENGINE", Path(tmp)), \
                    patch.object(runner.subprocess, "Popen", FakeProcess), \
                    patch.object(runner, "wait_ready", return_value=(12345, 0.01)), \
                    patch.object(runner, "request", side_effect=hear), \
                    patch.object(runner, "rss_kib", return_value=12):
                result = runner.lane(0, source, ["Private synthetic remark."])
            self.assertEqual(source.read_bytes(), source_bytes)
            self.assertTrue(result["source_unchanged"])
            self.assertTrue(result["private_weights"])
            self.assertEqual(result["hear_count"], 1)
            self.assertIsNone(result["failure"])

    def test_lane_failure_is_reported_without_aborting_other_lanes(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "frozen.words"
            source.write_bytes(b"weights")
            with patch.object(runner, "PROGRAM", Path("/bin/true")), \
                    patch.object(runner, "ENGINE", Path(tmp)), \
                    patch.object(runner, "lane", side_effect=[RuntimeError("private detail"),
                                                                {"lane": 1, "failure": None,
                                                                 "replies": ["same"],
                                                                 "source_unchanged": True,
                                                                 "private_weights": True,
                                                                 "port": 12345}]):
                result = runner.run(source, lanes=2, turns=1, jobs=1)
            self.assertEqual(result["failures"], 1)
            self.assertEqual(result["results"][0]["failure"], "RuntimeError")
            self.assertEqual(result["results"][1]["failure"], None)
            self.assertFalse(result["isolation"])

    def test_timeout_reaps_child_and_discards_private_state(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "one.words"
            source.write_bytes(b"weights")
            source.with_suffix(".mind").write_bytes(b"unrelated")
            proc = FakeProcess()
            with patch.object(runner.subprocess, "Popen", return_value=proc) as launch, \
                    patch.object(runner, "START_TIMEOUT", 0):
                with self.assertRaises(TimeoutError):
                    runner.lane(0, source, ["input"])
            command = launch.call_args.args[0]
            self.assertEqual(command[-2:], ["--port", "0"])
            self.assertFalse(Path(command[1]).parent.exists())
            self.assertEqual(proc.poll(), 0)
            self.assertEqual(source.with_suffix(".mind").read_bytes(), b"unrelated")

    def test_failed_start_never_contacts_a_listener(self):
        proc = FakeProcess()
        proc.returncode = 1
        with patch.object(runner, "request") as request:
            with self.assertRaisesRegex(RuntimeError, "server_exit"):
                runner.wait_ready(proc, Path("unused"))
            request.assert_not_called()

    def test_queue_bounds_concurrency_and_detects_different_replies(self):
        workers = set()
        barrier = threading.Barrier(2, timeout=5)

        def simulate(index, source, turns):
            workers.add(threading.get_ident())
            barrier.wait()
            return dict(lane=index, failure=None, replies=[str(index)], port=10000+index,
                        source_unchanged=True, private_weights=True)

        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "frozen.words"
            source.write_bytes(b"weights")
            with patch.object(runner, "PROGRAM", Path("/bin/true")), \
                    patch.object(runner, "ENGINE", Path(tmp)), \
                    patch.object(runner, "lane", side_effect=simulate):
                result = runner.run(source, lanes=8, turns=2, jobs=2)
        self.assertEqual(len(workers), 2)
        self.assertEqual(result["failures"], 0)
        self.assertTrue(result["isolation"])
        self.assertFalse(result["deterministic"])

    def test_seeded_sequence_is_repeatable_and_has_requested_length(self):
        self.assertEqual(runner.synthetic_sequence(4), runner.synthetic_sequence(4))
        self.assertEqual(len(runner.synthetic_sequence(4)), 4)


if __name__ == "__main__":
    unittest.main()
