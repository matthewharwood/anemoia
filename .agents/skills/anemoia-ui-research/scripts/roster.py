"""Read the same ordered skill directory that Mira and the user see."""

import hashlib
import os
import re
from pathlib import Path

from goals import require

SKILL = Path(__file__).resolve().parents[1]
ROOT = SKILL.parents[2]
ROSTER = SKILL / "references/roles.md"
CALVIN = "calvin-game-designer"
SYSTEMS = "anemoia-systems-designer"
CALVIN_DIR = (
    Path(os.getenv("CODEX_HOME") or Path.home() / ".codex").expanduser().resolve()
    / "skills"
    / CALVIN
)


def catalog(index=ROSTER):
    roles = re.findall(
        r"^(\d{2})\. \[([^\]]+)\]\(\.\./\.\./(anemoia-[a-z0-9-]+)/SKILL\.md\)",
        index.read_text(encoding="utf-8"),
        re.MULTILINE,
    )
    require(
        [r[0] for r in roles] == [f"{i:02}" for i in range(1, 31)]
        and len({r[2] for r in roles}) == 30,
        "Expected 30 unique specialists in studio order",
    )
    for slot, (num, title, name) in enumerate(roles):
        if num == "07":
            require(
                (title, name) == ("Game Designer (Calvin)", SYSTEMS),
                "Role 07 must link Calvin to Anemoia's systems notes",
            )
            roles[slot] = (num, title, CALVIN)
            continue
        require(
            name == "anemoia-" + title.lower().replace(" ", "-"),
            f"Wrong skill for {num}",
        )
    return roles


ROLES = catalog()
STUDY_SKILLS = {role[2] for role in ROLES} | {SYSTEMS}


def project_name(name):
    return SYSTEMS if name == CALVIN else name


def calvin_installed():
    entry = CALVIN_DIR / "SKILL.md"
    if not entry.is_file():
        return False
    front = entry.read_text(encoding="utf-8-sig").split("---", 2)
    return len(front) == 3 and f"name: {CALVIN}" in front[1].splitlines()


def paths(name):
    folder = SKILL.parent / project_name(name)
    entries = {
        "skill": folder / "SKILL.md",
        "research": folder / "references/research.md",
        "practice": SKILL / "references/practice.md",
        "evaluation": SKILL / "references/evaluations.md",
        "surface": SKILL / "references/surfaces.md",
    }
    if folder.name == SYSTEMS:
        entries["project"] = entries.pop("skill")
        if calvin_installed():
            entries["skill"] = CALVIN_DIR / "SKILL.md"
    return entries


def study_files(name):
    entries = paths(name)
    project = entries["project"] if "project" in entries else entries["skill"]
    source = project.read_text(encoding="utf-8")
    require(
        source.startswith(f"---\nname: {project_name(name)}\n"),
        f"Skill mismatch in {name}",
    )
    files = set(entries.values())
    if "project" in entries and "skill" in entries:
        files.update((CALVIN_DIR / "references").glob("*.md"))
    return files


def method_digest(roles=ROLES):
    """A change to a method invalidates earlier sign-offs, never earned floors."""
    files = {SKILL / "SKILL.md", *SKILL.glob("references/*.md")}
    evidence = SKILL.parent / "anemoia-playtest-evidence"
    files.add(evidence / "SKILL.md")
    files.update(evidence.glob("references/*.md"))
    files.update(evidence.glob("scripts/*.ps1"))
    files.update(
        p for p in SKILL.glob("scripts/*.py") if not p.name.startswith("test_")
    )
    for _, _, name in roles:
        files.update(study_files(name))
    return digest_files(files)


def specialist_digest(name):
    """Invalidate only the applicable solo study when a role guide changes."""
    require(name in STUDY_SKILLS, "Unknown specialist")
    files = study_files(name)
    files.update(
        SKILL / "scripts" / f for f in ("goals.py", "challenge.py", "roster.py")
    )
    return digest_files(files)


def digest_files(files):
    digest = hashlib.sha256()

    # Keep personal install locations out of the stored method identity.
    def logical_path(path):
        if path.is_relative_to(CALVIN_DIR):
            return CALVIN + "/" + path.relative_to(CALVIN_DIR).as_posix()
        return path.relative_to(ROOT).as_posix()

    for path in sorted(files, key=logical_path):
        digest.update(logical_path(path).encode() + b"\0")
        digest.update(path.read_text(encoding="utf-8").encode() + b"\0")
    return digest.hexdigest()[:20]
