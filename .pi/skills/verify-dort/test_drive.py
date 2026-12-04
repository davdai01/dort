import argparse
import contextlib
import io
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import drive


class SmokeTests(unittest.TestCase):
    def setUp(self):
        stack = contextlib.ExitStack()
        self.addCleanup(stack.close)
        temp = Path(stack.enter_context(tempfile.TemporaryDirectory())).resolve()
        self.scratch = temp / "scratch"
        self.scratch.mkdir()
        stack.enter_context(patch.dict(os.environ, DORT_VERIFY_SCRATCH=str(self.scratch)))
        stack.enter_context(patch.object(drive, "STORE", temp / "runs"))
        stack.enter_context(patch.object(drive, "command_build"))
        stack.enter_context(patch.object(drive.subprocess, "run", side_effect=self.dort))
        stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
        stack.enter_context(contextlib.redirect_stderr(io.StringIO()))
        self.failure = None

    def dort(self, command, **kwargs):
        if command[1:3] == ["--yes", "init"]:
            Path(command[3]).mkdir()
        return subprocess.CompletedProcess(command, 2 if self.failure == command[1] else 0, "", "")

    def test_smoke_twice_leaves_an_existing_smoke_run_alone(self):
        drive.command_new(argparse.Namespace(name="smoke"))
        existing = drive.load("smoke")
        note = drive.evidence_dir("smoke") / "note"
        note.write_text("keep this run\n")

        drive.command_smoke(None)
        drive.command_smoke(None)

        self.assertEqual(drive.load("smoke"), existing)
        self.assertTrue(Path(existing["home"]).is_dir())
        self.assertEqual(note.read_text(), "keep this run\n")
        new_runs = [path.name for path in drive.STORE.iterdir() if path.name != "smoke"]
        self.assertEqual(len(new_runs), 2)
        for name in new_runs:
            self.assertFalse(Path(drive.load(name)["scratch"]).exists())
            self.assertEqual(len(list(drive.evidence_dir(name).glob("*.txt"))), 3)

    def test_smoke_cleans_allocated_scratch_if_saving_the_run_fails(self):
        with patch.object(drive, "save", side_effect=OSError("cannot write run record")):
            with self.assertRaises(OSError):
                drive.command_smoke(None)
        self.assertEqual(list(self.scratch.iterdir()), [])
        self.assertEqual(list(drive.STORE.iterdir()), [])

    def test_smoke_reports_a_cleanup_failure_without_marking_the_run_cleaned(self):
        def denied(_path, ignore_errors=False):
            if not ignore_errors:
                raise PermissionError("denied")

        with patch.object(drive.shutil, "rmtree", denied):
            with self.assertRaises(SystemExit) as exit_status:
                drive.command_smoke(None)
        self.assertEqual(exit_status.exception.code, 1)
        run, = drive.STORE.iterdir()
        data = drive.load(run.name)
        self.assertTrue(Path(data["home"]).is_dir())
        self.assertFalse(data.get("cleaned", False))
        self.assertEqual(len(list(drive.evidence_dir(run.name).glob("*.txt"))), 3)

    def test_smoke_cleans_its_scratch_after_doctor_failure(self):
        self.failure = "doctor"
        with self.assertRaises(SystemExit) as exit_status:
            drive.command_smoke(None)
        self.assertEqual(exit_status.exception.code, 1)
        self.assertEqual(list(self.scratch.iterdir()), [])
        run, = drive.STORE.iterdir()
        doctor, = drive.evidence_dir(run.name).glob("*-doctor.txt")
        self.assertIn("exit 2", doctor.read_text())


if __name__ == "__main__":
    unittest.main()
