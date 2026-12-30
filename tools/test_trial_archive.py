import unittest

from check_trial_archive import audit


class ArchiveTests(unittest.TestCase):
    def setUp(self):
        self.rows = ["a experiment/test archive/1"]
        self.tag = "refs/tags/archive/1^{}"
        self.branch = "refs/heads/experiment/test"
        self.remote = {self.tag: "a", self.branch: "a", "refs/heads/main": "m"}

    def check(self, local=None, extra=()):
        return audit(self.rows, self.remote, local or {}, extra,
                     lambda roots: {"old"} if "a" in roots else set())

    def test_deleted_branch_still_recoverable(self):
        del self.remote[self.branch]
        self.assertFalse(self.check())

    def test_changed_missing_and_lightweight_tags(self):
        self.remote[self.tag] = "m"
        self.assertTrue(self.check())
        del self.remote[self.tag]
        self.assertTrue(self.check())
        self.remote[self.tag[:-3]] = "a"
        self.assertTrue(self.check())

    def test_local_and_remote_divergence(self):
        self.assertTrue(self.check({self.branch: "new"}))
        self.remote[self.branch] = "new"
        self.assertTrue(self.check({self.branch: "a"}))

    def test_unlisted_trials(self):
        ref = "refs/heads/experiment/new"
        self.assertTrue(self.check({ref: "new"}))
        self.remote[ref] = "new"
        self.assertTrue(self.check())

    def test_explicit_branches(self):
        self.assertTrue(self.check(extra=["typo"]))
        self.assertTrue(self.check({"refs/heads/fix": "new"}, ["fix"]))

    def test_reachable_tips(self):
        for tip in ("m", "a", "old"):
            self.assertFalse(self.check({self.branch: tip}))

    def test_duplicate_and_empty_index(self):
        self.rows *= 2
        self.assertTrue(self.check())
        self.rows.clear()
        self.assertTrue(self.check())


if __name__ == "__main__":
    unittest.main()
