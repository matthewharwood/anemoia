"""Discover First Light review targets from the checkout, without running the game."""

import re
from pathlib import Path


def _panels(source: str) -> list[str]:
    """Read the declared variants, ignoring attributes and commas inside payloads."""
    ignored = r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"'
    source = re.sub(ignored, " ", source, flags=re.DOTALL)
    enum = re.search(r"\benum\s+Panel\s*\{", source)
    if not enum:
        raise ValueError("Cannot locate enum Panel in First Light desktop.rs")
    names = []
    pairs = {"(": ")", "[": "]", "{": "}"}
    stack = []
    expect_name = True
    for token in re.findall(r"\w+|\S", source[enum.end() :]):
        if token in pairs:
            stack.append(pairs[token])
        elif stack:
            if token in ")]}" and token != stack.pop():
                raise ValueError("Unbalanced Panel variant")
        elif token == "}":
            if names:
                return names
            break
        elif token == ",":
            expect_name = True
        elif expect_name and token != "#":
            if not token.isidentifier() or token in names:
                raise ValueError(f"Unexpected Panel variant {token!r}")
            names.append(token)
            expect_name = False
    raise ValueError("Empty or incomplete First Light Panel enum")


def inventory(root: Path) -> dict:
    """Seed coverage. Reconcile with live targets, transient overlays and new routes."""
    base = Path("prototypes/first-light")
    inputs = ["src", "Cargo.toml", "Cargo.lock"]
    inputs.extend(
        (base / name).as_posix()
        for name in (
            "src",
            "assets",
            "content",
            "Cargo.toml",
            "Cargo.lock",
            "build.rs",
        )
    )
    source = (root / base / "src/desktop.rs").read_text(encoding="utf-8")
    states = {}
    for name in _panels(source):
        slug = re.sub(r"(?<!^)(?=[A-Z])", "-", name).lower()
        key = f"panel-{slug}"
        if key in states:
            raise ValueError(f"Ambiguous Panel identifier {key}")
        states[key] = (
            f"{name} — check every caller, content variant, action, focus state and exit."
        )
    states.update(
        {
            "journey-start": "Start fresh, save and continue. Check multiple, legacy and unreadable test saves.",
            "journey-house": "Walk from meadow to first climb, return, build the house and revisit the yard.",
            "journey-recruit": "Run --exercise and --exercise-venn. Compare both recruit orders, replies and trust.",
            "journey-gear": "Run --exercise-equipment. Compare wearers, select or drag a ring, cancel and equip.",
            "journey-pond": "Throw, drop, miss, recover and reload before pickup. Verify a single payout.",
            "journey-ward": "Follow the district map to a plot. Check missing costs, construction, rescue and crafting.",
            "journey-family": "Follow a visit through family arrival, practice, interruption and class change.",
            "journey-roads": "Run --exercise-roads 0. Pause a fork, read earlier answers, choose and reopen.",
            "journey-return": "Run --exercise-reports. Compare defeat, retreat, repeat, Kept, Lost and archived logs.",
            "overlay-world": "Check intro, route markers, actor prompts, tooltips, alerts, toasts and payments in motion.",
            "overlay-trail": "Read the fork timer, Auto, speed, focus, gathering beats, jump and lantern in motion.",
            "overlay-battle": "Check targeting, party and enemy bars, parry, Flash, capture, pause and knockout.",
            "boundary-focus": "Check focus traps, tab peers, back through filtered lists and a held press across views.",
            "boundary-content": "Check empty, locked, unavailable, crowded and scrolled views with long text and counts.",
            "boundary-input": "Run --exercise-pad. Switch between pointer, keys and pad. Match prompts to actions.",
            "boundary-size": "Inspect 1280×720, 1440×900, 2560×1020 and 3440×1440. Resize with a modal open.",
            "boundary-hardware": "Check a physical controller and live window timing. Flag unavailable evidence.",
        }
    )
    return {"surface": "First Light", "inputs": inputs, "states": states}
