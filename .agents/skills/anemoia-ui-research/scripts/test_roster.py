"""Check that dispatch and solo continuity respond to the right method changes."""

import unittest
from pathlib import Path
from shutil import copytree
from tempfile import TemporaryDirectory
from unittest.mock import patch

import roster


class Catalog(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name).resolve()
        base = root / ".agents/skills"
        skill = base / roster.SKILL.name
        for name in [
            roster.SKILL.name,
            "anemoia-playtest-evidence",
            *(roster.project_name(r[2]) for r in roster.ROLES),
        ]:
            copytree(roster.SKILL.parent / name, base / name)
        self.calvin = root / "test-user" / roster.CALVIN
        (self.calvin / "references").mkdir(parents=True)
        (self.calvin / "SKILL.md").write_text(
            "---\nname: calvin-game-designer\n---\nTest", encoding="utf-8"
        )
        temp = patch.multiple(roster, ROOT=root, SKILL=skill, CALVIN_DIR=self.calvin)
        temp.start()
        self.addCleanup(temp.stop)
        self.index = skill / "references/roles.md"
        self.first = roster.ROLES[0][2]
        self.second = roster.ROLES[1][2]

    def test_evidence_changes_restart_mira_without_invalidating_solo_study(self):
        initial = roster.method_digest()
        specialist = roster.specialist_digest(self.first)
        path = roster.SKILL.parent / "anemoia-playtest-evidence/scripts/Show-Evidence.ps1"
        with path.open("a", encoding="utf-8") as script:
            script.write("\n# Revised annotation procedure\n")
        self.assertNotEqual(initial, roster.method_digest())
        self.assertEqual(specialist, roster.specialist_digest(self.first))

    def test_calvin_is_a_single_external_assignment_with_local_notes(self):
        numbered = roster.catalog(self.index)
        self.assertEqual(numbered[6], ("07", "Game Designer (Calvin)", roster.CALVIN))
        self.assertNotIn(roster.SYSTEMS, {name for _, _, name in numbered})
        readings = roster.paths(roster.CALVIN)
        self.assertEqual(readings["skill"], self.calvin / "SKILL.md")
        self.assertEqual(readings["project"].parent.name, roster.SYSTEMS)
        initial = roster.method_digest()
        solo = roster.specialist_digest(roster.CALVIN)
        self.assertEqual(solo, roster.specialist_digest(roster.SYSTEMS))
        other = roster.specialist_digest(self.first)
        (self.calvin / "references" / "systems.md").write_text(
            "Check ties", encoding="utf-8"
        )
        self.assertNotEqual(initial, roster.method_digest())
        self.assertNotEqual(solo, roster.specialist_digest(roster.CALVIN))
        self.assertEqual(other, roster.specialist_digest(self.first))
        with TemporaryDirectory() as folder:
            relocated = copytree(self.calvin, Path(folder) / "skills" / roster.CALVIN)
            after = roster.method_digest()
            with patch.object(roster, "CALVIN_DIR", relocated):
                self.assertEqual(after, roster.method_digest())

    def test_an_unrelated_file_cannot_supply_calvin(self):
        (self.calvin / "SKILL.md").write_text(
            "---\nname: other\n---\n", encoding="utf-8"
        )
        self.assertNotIn("skill", roster.paths(roster.CALVIN))
        self.assertTrue(roster.paths(self.first)["skill"].is_file())

    def test_missing_or_misdirected_role_never_falls_back_to_a_neighbor(self):
        rows = self.index.read_text(encoding="utf-8")
        self.index.write_text(rows.replace(self.first, self.second), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "unique"):
            roster.catalog(self.index)
        self.index.write_text(
            rows.replace(self.first, "anemoia-unknown"), encoding="utf-8"
        )
        with self.assertRaisesRegex(ValueError, "Wrong skill"):
            roster.catalog(self.index)
        self.index.write_text(rows, encoding="utf-8")
        first = roster.paths(self.first)
        first["skill"].write_bytes(roster.paths(self.second)["skill"].read_bytes())
        with self.assertRaisesRegex(ValueError, "mismatch"):
            roster.method_digest()

    def test_one_research_revision_invalidates_all_approvals_but_one_solo_study(self):
        original = roster.method_digest()
        previous = roster.specialist_digest(self.first)
        separate = roster.specialist_digest(self.second)
        first = roster.paths(self.first)
        with first["research"].open("a", encoding="utf-8") as study:
            study.write("\nNew control needed.\n")
        self.assertNotEqual(original, roster.method_digest())
        self.assertNotEqual(previous, roster.specialist_digest(self.first))
        self.assertEqual(separate, roster.specialist_digest(self.second))
        with first["practice"].open("a", encoding="utf-8") as protocol:
            protocol.write("\nNew shared rule.\n")
        self.assertNotEqual(separate, roster.specialist_digest(self.second))
        first["research"].unlink()
        with self.assertRaises(FileNotFoundError):
            roster.method_digest()


if __name__ == "__main__":
    unittest.main()
