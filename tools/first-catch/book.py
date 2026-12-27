"""Print the storyboard and write its interactive, editable Figma companion.

Extracts frames from local game recordings and motion studies. No render
service, external accounts or other projects are required for this step.
"""

import base64
import json
import os
import subprocess as sp
from pathlib import Path

from pypdf import PdfReader
from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen import canvas

root = Path(__file__).resolve().parents[2]
D = root / "output/reels/112/first-catch"
os.chdir(D)
scratch = root / "tmp/pdfs/first-catch"
scratch.mkdir(exist_ok=True, parents=True)
dest = root / "output/pdf/Anemoia-First-Catch.pdf"
dest.parent.mkdir(exist_ok=True, parents=True)
# URLs belong to the local delivery receipt, never to the game source.
receipt = D / "checks/drive.json"
if not receipt.is_file():
    raise SystemExit(f"Missing {receipt}. See the delivery instructions in docs/first-catch.md.")
links = {
    Path(item["path"]).name: item["url"].removesuffix("?usp=drivesdk")
    for item in json.loads(receipt.read_text())["files"]
}
review = links["First Catch - MacBook.mp4"]
portrait = links["First Catch - Portrait.mp4"]
native = links["First Catch - Bevy.mp4"]
game = links["First Catch - Play.zip"]
data = root / "assets/encounters/first-catch"
lines = json.loads((data / "speech.json").read_text())
take = json.loads((data / "FirstCatch.json").read_text())
F = {
    "w": ["PP Woodland", "Regular"],
    "b": ["PP Woodland", "Bold"],
    "e": ["PP Eiko", "Regular"],
    "i": ["PP Editorial New", "Italic"],
    "s": ["PP Neue Montreal", "Regular"],
    "m": ["PP Fraktion Mono", "Regular"],
}
for key, (family, style) in F.items():
    pdfmetrics.registerFont(
        TTFont(
            key, str(Path.home() / "Library/Fonts" / (family.replace(" ", "") + "-" + style + ".ttf"))
        )
    )
cream = "FCF7EA"
pine = "102F2C"
pine2 = "143A33"
paper = "FEF9EE"
gold = "F0C783"
gold2 = "77512C"
rose = "F0C5BB"
sage = "C7D9C7"
faint = "CFD6C6"
dim = "8BADA2"
green = "235344"
fog = "EAF0E3"
plum = "41283D"
pages = []
art = {}
errors = []


def new(name, section, dark=False, bg=None):
    global page, P, C, K, M, G, R
    C = paper if dark else pine
    K = gold if dark else gold2
    M = sage if dark else green
    G = "426459" if dark else faint
    R = rose if dark else plum
    page = {
        "n": len(pages) + 1,
        "title": name,
        "bg": bg or (pine if dark else cream),
        "nodes": [],
        "links": [],
    }
    P = page["nodes"]
    pages.append(page)
    tx(62, 33, 830, "ANEMOIA     /     112     +     FIRST CATCH", "m", 17, 25, K)
    tx(936, 33, 440, section.upper(), "m", 17, 25, M, "right")
    box(62, 76, 1316, 1, G)


def box(x, y, w, h, col, title="Rule"):
    P.append({"t": "r", "x": x, "y": y, "w": w, "h": h, "col": col, "name": title})


def width(s, font, size):
    return pdfmetrics.stringWidth(s, font, size)


def wrap(s, font, size, w):
    lines = []
    for p in s.split("\n"):
        row = ""
        for word in p.split(" "):
            temp = (row + " " + word) if row else word
            if row and width(temp, font, size) > 0.978 * w:
                lines.append(row)
                row = word
            else:
                row = temp
        lines.append(row or " ")
    return lines


def tx(x, y, w, s, font="s", size=23, line=31, col=None, align="left", height=None, tag=None):
    rows = s.split("\n") if font == "m" else wrap(s, font, size, w)
    h = line * len(rows)
    if (
        max(width(a, font, size) for a in rows) > w + 1
        or (height and h > height)
        or x + w > 1441
        or y + h > 901
    ):
        errors.append((page["n"], s[:44], h, height, max(width(a, font, size) for a in rows), w))
    P.append(
        {
            "t": "t",
            "x": x,
            "y": y,
            "w": w,
            "h": h,
            "col": col or C,
            "font": font,
            "size": size,
            "line": line,
            "align": align,
            "s": "\n".join(rows),
            "name": tag or s[:38],
        }
    )
    return y + h


def label(x, y, w, s):
    return tx(x, y, w, s, "m", 17, 24, K)


def title(x, y, w, s, size=60):
    return tx(x, y, w, s, "w", size, size + 15, C, height=size + 15)


def link(x, y, w, h, to, name):
    page["links"].append({"x": x, "y": y, "w": w, "h": h, "to": to, "name": name})


def marked(x, y, w, s, to):
    tx(x, y, w, s, "m", 18, 27, K)
    box(x, y + 32, width(s, "m", 18), 1, K)
    link(x - 3, y - 3, w, 41, to, s)


def bottom():
    n = page["n"]
    box(62, 833, 1316, 1, G)
    tx(62, 850, 174, "SCENE INDEX" if n != 2 else "BACK TO COVER", "m", 17, 24, K)
    link(60, 843, 190, 36, 2 if n != 2 else 1, "Index")
    if n != 1:
        tx(344, 850, 162, "PREVIOUS", "m", 17, 24, M)
        link(330, 843, 190, 36, n - 1, "Previous")
    tx(625, 850, 200, "WATCH FILM", "m", 17, 24, K, "center")
    link(625, 843, 200, 36, review, "Film")
    tx(1022, 850, 148, "NEXT" if n != 14 else "COVER", "m", 17, 24, M, "right")
    link(1015, 843, 175, 36, n + 1 if n < 14 else 1, "Next")
    tx(1218, 850, 160, f"{n:02d}  /  14", "m", 17, 24, K, "right")


def shot(src, at, x, y, w, h, name=None):
    # Use time within the source movie. A tiny overscan trims to the box.
    isgame = src in ["MacBook", "Portrait", "Bevy"]
    if src == "workshop":
        f = root / f"tmp/first-catch/blender/{at}.jpg"
        if at == 1586 and not f.exists():
            f = root / "art/jar/rig/workshop.jpg"
    elif isgame:
        f = D / f"Anemoia - First Catch - {src}.mp4"
    else:
        f = root / f"art/jar/tests/{src}.mp4"
    assert f.exists(), f
    size = min(1450, int(w * 1.54 + 0.5))
    aspect = round(1000 * w / h)
    key = f"{src}-{at}-{aspect}-{size}"
    if key not in art:
        dst = scratch / (key + ".jpg")
        if not dst.exists() or dst.stat().st_mtime < f.stat().st_mtime:
            W = (size // 2) * 2
            H = int(W * h / w / 2 + 0.5) * 2
            vf = f"scale={W}:{H}:force_original_aspect_ratio=increase:flags=lanczos,crop={W}:{H},setsar=1"
            args = ["ffmpeg", "-v", "error", "-nostdin", "-y"]
            if src != "workshop":
                args.extend(["-ss", str(at)])
            args.extend(
                [
                    "-i",
                    str(f),
                    "-vf",
                    vf,
                    "-frames:v",
                    "1",
                    "-q:v",
                    "2",
                    "-pix_fmt",
                    "yuvj444p",
                    str(dst),
                ]
            )
            sp.run(args, check=True)
        assert dst.stat().st_size > 1400, dst
        art[key] = dst
    P.append({"t": "i", "name": name or f"{src} / {at}", "key": key, "x": x, "y": y, "w": w, "h": h})


def talk(n, x, y, w, fs=33, cap=152):
    d = lines[n - 1]
    cue = next(c for c in take["cues"] if c["name"] == "line" + str(n))
    at = round(cue["at"] * 100)
    label(x, y, w, f"{d['actor'].upper()}    /    {at // 6000:02}:{at // 100 % 60:02}.{at % 100:02}")
    dialogue = (
        d["text"]
        .replace("Want to try? Click", "Want to try?\nClick")
        .replace("You caught her! Come", "You caught her!\nCome")
        .replace("yours. For", "yours.\nFor")
    )
    return tx(x, y + 32, w, "“" + dialogue + "”", "i", fs, fs + 10, R, height=cap)


def note(x, y, w, body, rows=4, size=23):
    return tx(x, y, w, body, "s", size, size + 8, C, height=rows * (size + 8))


def caption(x, y, w, s):
    tx(x, y, w, s, "m", 15, 23, M)


def pair(a, b, c, d):
    shot(a, b, 62, 111, 363, 645)
    shot(c, d, 442, 111, 363, 645)
    caption(62, 772, 360, "MINIMAX H3   /   MOTION STUDY")
    caption(442, 772, 362, "GAME   /   " + stamp(d))


def stamp(t):
    f = round(t * 100)
    return f"{f // 6000:02d}:{f // 100 % 60:02d}.{f % 100:02d}"


def side(tag, name, size=56):
    label(863, 134, 510, tag)
    title(860, 179, 520, name, size)


def tell(y, txt, rows=4):
    return note(863, y, 507, txt, rows)


def three(shots, y=210, h=420):
    for i, (src, at, txt) in enumerate(shots):
        x = 62 + 444 * i
        shot(src, at, x, y, 428, h)
        caption(x, y + h + 12, 428, txt)


# 01
new("First Catch", "The Grove    /    A collecting lesson", True)
shot("Portrait", 70.68, 982, 105, 396, 704, "The first catch")
shot("Portrait", 43.91, 653, 105, 314, 558, "Venn and Nella")
shot("MacBook", 10.8, 653, 678, 314, 131, "The guide")
label(64, 161, 524, "FIELD GUIDE     /     PLAYABLE SCENE")
title(57, 222, 580, "First Catch", 109)
tx(65, 406, 536, "The first jar is borrowed.\nThe second is yours.", "i", 43, 56, rose, height=115)
tx(
    65,
    572,
    496,
    "Follow a copper butterfly through the Grove. She’ll introduce you to the two people who are looking for her.",
    "s",
    24,
    33,
    C,
    height=104,
)
marked(65, 739, 210, "OPEN THE INDEX", 2)
marked(341, 739, 221, "PLAY THE GAME", game)
bottom()

# 02
new("Scene index", "One camera    /    Six landmarks")
title(60, 99, 820, "Through the clover", 60)
tx(865, 127, 513, "SELECT A SCENE    /    01:34 AT 60 FPS", "m", 16, 23, M, "right")
chapters = [
    ("Bare feet", 3, 3.9, "00:00"),
    ("The guide", 4, 10.45, "00:06"),
    ("The collectors", 5, 36.9, "00:30"),
    ("The loan", 6, 53.05, "00:44"),
    ("The catch", 8, 70.68, "00:58"),
    ("The exchange", 10, 89.38, "01:12"),
]
for i, (title_, to, at, time) in enumerate(chapters):
    x = 62 + 444 * (i % 3)
    y = 192 + (i // 3) * 272
    shot("MacBook", at, x, y, 428, 192)
    tx(x, y + 202, 304, title_, "w", 29, 40, C, height=41)
    tx(x + 313, y + 212, 114, time, "m", 17, 24, K, "right")
    link(x, y, 428, 248, to, title_)
box(62, 738, 1316, 1, G)
marked(63, 761, 298, "07    USING THE POCKET", 7)
marked(413, 761, 281, "12    WHO HOLDS WHAT", 12)
marked(754, 761, 267, "13    IN THE WORKSHOP", 13)
marked(1093, 761, 257, "14    FILMS AND GAME", 14)
bottom()

# 03
new("Bare feet", "01    /    00:00–00:06")
pair("step", 0.22, "Portrait", 3.93)
side("THE HIGH ELF", "At ground level")
tell(
    284,
    "A fleck of copper flutters just beyond your toes. You can follow it with your eyes before you take a single step.",
    4,
)
box(863, 428, 508, 1, G)
label(863, 464, 504, "DRAG DOWN TO LOOK")
tell(
    505,
    "Both hands balance at the edge of your view. Bare knees and feet appear below the embroidered linen hem. A small gold sprig runs along each wrist.",
    5,
)
tx(
    863,
    703,
    490,
    "One foot carries the weight while the other finds the ground.",
    "i",
    29,
    38,
    R,
    height=84,
)
bottom()

# 04
new("The guide", "02    /    00:06–00:30", True)  # Follow the first wing marks.
title(60, 104, 1126, "A familiar pair of eyes", 62)
shot("MacBook", 10.45, 62, 205, 802, 502)
shot("Portrait", 27.7, 887, 205, 282, 502)
label(1193, 218, 180, "THE MARK")
note(
    1193,
    262,
    185,
    "Two dark rings on copper wings. Look for them again when the glass comes up.",
    8,
    21,
)
caption(62, 720, 790, "00:10   /   AT THE DEW FERN")
caption(887, 720, 473, "00:27   /   THE CLEARING")
note(
    62,
    765,
    1310,
    "Click the path to walk, or click the butterfly to follow her to the bend. The fern marks the way back.",
    2,
    22,
)
bottom()

# 05
new("The collectors", "03    /    00:30–00:44")
title(60, 101, 1200, "The house stays put", 62)
three(
    [
        ("MacBook", 30.47, "01    /    A CLOSED SHELL"),
        ("MacBook", 34.61, "02    /    THE SEAL LIFTS"),
        ("MacBook", 39.32, "03    /    TWO ON THE STEPS"),
    ],
    202,
    394,
)
note(
    62,
    667,
    603,
    "The snail rests in a clearing. Step inside the approach zone and a ripple travels across the shell. A room, two chairs and a short flight of steps come into view.",
    5,
    22,
)
note(
    738,
    667,
    640,
    "Venn takes the left side. Nella takes the right. The snail’s head and foot stay in the same place. The butterfly settles on the clear collar beside Nella’s cheek.",
    5,
    22,
)
bottom()

# 06
new("The loan", "04    /    00:44–00:54", True)
pair("offer", 1.63, "Portrait", 53.08)
side("THE ROSE RIBBON", "A jar on loan")
talk(1, 863, 278, 495, 33)
talk(2, 863, 454, 493, 33)
tell(
    636,
    "Click the offered glass. Your right hand reaches for the base. Nella lets go once your fingers close around it.",
    5,
)
bottom()

# 07
new("Using the pocket", "04    /    00:54–00:58")
shot("MacBook", 57.39, 62, 113, 838, 524)
caption(62, 651, 754, "GAME    /    00:57.39     THE MIDDLE SLOT IS ACTIVE")
label(947, 139, 420, "ONE SLOT    /    TWO CLICKS")
title(944, 194, 427, "Out of sight", 56)
talk(3, 947, 303, 414, 33, 174)
note(
    947,
    546,
    420,
    "The jar drops below the frame. Click its pocket icon once. A gold rim and the words “Jar selected” confirm the choice.",
    5,
    22,
)
box(62, 710, 1316, 1, G)
tx(
    63,
    743,
    1290,
    "The jar stays ready while you walk, look around or wait for the butterfly.",
    "i",
    33,
    46,
    R,
    height=55,
)
bottom()

# 08
new("Back to the fern", "05    /    00:58–01:08", True)
title(59, 100, 1230, "She knows the way back", 62)
three(
    [
        ("Portrait", 58.39, "00:58   /   PAST NELLA’S SHOULDER"),
        ("Portrait", 63.81, "01:03   /   ROUND THE TRUNK"),
        ("Portrait", 67.9, "01:07   /   ABOVE THE FERN"),
    ],
    196,
    398,
)
talk(4, 64, 666, 605, 34, 92)
note(
    743,
    666,
    623,
    "Click her in flight and you’ll follow her to the fern. If she arrives first, she waits. You can look away or put the mouse down and still make the catch.",
    5,
    22,
)
bottom()

# 09
new("The catch", "05    /    01:08–01:12")
title(60, 98, 1160, "One click, one wingbeat", 61)
for j, (src, at, txt) in enumerate(
    [
        ("Portrait", 68.54, "01:08.54    /    CLICK"),
        ("Portrait", 69.55, "01:09.55    /    LIFT"),
        ("Portrait", 70.68, "01:10.68    /    REST"),
        ("capture", 4.76, "MINIMAX H3    /    STUDY"),
    ]
):
    x = 62 + j * 333
    shot(src, at, x, 197, 317, 502)
    caption(x, 712, 319, txt)
note(
    62,
    760,
    1310,
    "Click the butterfly once. Your hand brings the open jar up around her. The wings fold inside and open again.",
    2,
    22,
)
bottom()

# 10
new("The return", "06    /    01:12–01:24", True)
shot("Bevy", 82.63, 62, 111, 787, 492)
caption(62, 617, 787, "BEVY    /    01:22.63     VENN TAKES THE WEIGHT")
label(901, 132, 454, "THE COLLECTORS")
title(897, 177, 476, "Back to Venn", 57)
talk(5, 901, 299, 470, 33, 183)
talk(6, 901, 553, 465, 33, 101)
box(62, 683, 1316, 1, G)
note(
    62,
    722,
    1260,
    "Carry the full jar back through the grove. Click Venn and watch her fingers close around the glass. The butterfly keeps moving under the rose ribbon.",
    3,
    24,
)
bottom()

# 11
new("Two ribbons", "06    /    01:24–01:34")
pair("finish", 2.18, "Portrait", 91.69)
side("THE MINT RIBBON", "One to keep")
talk(7, 863, 288, 480, 35)
tell(
    502,
    "Nella holds out a second jar. Click the green ribbon or the glass to accept it. Beside it, Venn still holds the full one.",
    5,
)
tx(863, 715, 492, "Two jars. One butterfly.", "i", 34, 44, R, height=51)
bottom()

# 12
new("Who holds what", "Pocket    /    Field rules")
title(60, 101, 1008, "Who holds what", 61)
tx(825, 136, 549, "EACH HANDOFF FINISHES BEFORE THE NEXT", "m", 16, 24, M, "right")
for x, name in [(64, "ACTION"), (366, "IN THE POCKET"), (793, "IN THE GROVE")]:
    label(x, 211, 454, name)
rows = [
    ("Find the snail", "Empty", "Nella carries two jars. One butterfly has escaped."),
    ("Take the loan", "Borrowed jar", "Your hand takes the rose jar and lowers it out of sight."),
    ("Select the jar", "Jar selected", "The rim lights up. The butterfly flies to the fern."),
    (
        "Click the butterfly",
        "Copper butterfly",
        "The jar rises. The same insect passes through the opening and stays alive inside.",
    ),
    (
        "Click Venn",
        "Empty",
        "Venn takes the full jar. Nella offers the second jar with the green ribbon.",
    ),
    ("Take the gift", "Empty jar", "The lesson ends. Only the new jar is yours to keep."),
]
for j, (event, item, body) in enumerate(rows):
    y = 251 + 91 * j
    box(62, y, 1316, 1, G)
    tx(64, y + 19, 291, event, "w", 26, 38, C, height=42)
    tx(367, y + 19, 394, item, "e", 23, 36, R, height=40)
    tx(794, y + 15, 575, body, "s", 21, 28, M, height=60)
bottom()

# 13
new("In the workshop", "Reference    /    Lighting and movement", True)
title(60, 101, 1230, "From the hand to the glass", 59)
three(
    [
        ("offer", 2.4, "01    /    MINIMAX H3"),
        ("workshop", 1586, "02    /    BLENDER REHEARSAL"),
        ("Bevy", 52.86, "03    /    BEVY"),
    ],
    195,
    322,
)
for x, tag, body in [
    (
        62,
        "THE STUDY",
        "Start with the turn of the wrist. Look for daylight between the thumb and rim. The motion study sets the grip and scale of the jar.",
    ),
    (
        506,
        "THE RIG",
        "Tripo supplied the starting meshes. In Blender, the palm and fingers wrap around a hollow vessel. Four separate wings let the butterfly fold at the rim.",
    ),
    (
        950,
        "THE LIGHT",
        "The game keeps the Grove’s cool greens and orchid mist. Its glass has a thinner highlight than the study. Skin and foliage still show less fine detail.",
    ),
]:
    label(x, 582, 411, tag)
    note(x, 626, 414, body, 6, 21)
bottom()

# 14
new("The next catch", "The Grove    /    Watch and play", True, bg="172F2E")
shot("Portrait", 91.9, 62, 105, 396, 704)
shot("Portrait", 8.85, 474, 105, 396, 704)
label(920, 138, 446, "FIRST CATCH     /     01:34")
title(918, 188, 458, "Your next catch", 49)
note(
    920,
    283,
    430,
    "The jar goes into your pocket. You know what to do the next time you see a flash of copper.",
    4,
    23,
)
for i, (text, url) in enumerate(
    [
        ("WATCH ON A MACBOOK", review),
        ("WATCH IN PORTRAIT", portrait),
        ("WATCH THE BEVY BUILD", native),
        ("DOWNLOAD THE GAME", game),
    ]
):
    marked(920, 477 + i * 62, 399, text, url)
tx(
    920,
    740,
    439,
    "Unzip the game. Open Anemoia.html in Chrome and press R to follow the path.",
    "s",
    19,
    27,
    M,
    height=82,
)
bottom()

assert len(pages) == 14
if errors:
    for e in errors:
        print(e)
    raise SystemExit(2)
c = canvas.Canvas(str(dest), pagesize=(1008, 630), pageCompression=1, invariant=1)
c.setAuthor("Anemoia")
c.setTitle("First Catch  /  The Grove • Storyboard and interaction design")
for pg in pages:
    c.bookmarkPage("p" + str(pg["n"]))
    c.addOutlineEntry(f"{pg['n']:02d}    {pg['title']}", "p" + str(pg["n"]))
    c.scale(0.7, 0.7)
    c.setFillColor(HexColor("#" + pg["bg"]))
    c.rect(0, 0, 1440, 900, fill=1, stroke=0)
    for n in pg["nodes"]:
        x, y, w, h = [n[k] for k in ("x", "y", "w", "h")]
        if n["t"] == "i":
            c.drawImage(str(art[n["key"]]), x, 900 - y - h, w, h)
        else:
            c.setFillColor(HexColor("#" + n["col"]))
            if n["t"] == "r":
                c.rect(x, 900 - y - h, w, h, fill=1, stroke=0)
            else:
                font, size = n["font"], n["size"]
                c.setFont(font, size)
                for j, s in enumerate(n["s"].split("\n")):
                    yy = 900 - y - j * n["line"] - (n["line"] + size * 0.69) * 0.5
                    fn, offset = {
                        "right": (c.drawRightString, w),
                        "left": (c.drawString, 0),
                        "center": (c.drawCentredString, w * 0.5),
                    }[n["align"]]
                    fn(x + offset, yy, s)
    for item in pg["links"]:
        x, y, w, h, to = [item[k] for k in ("x", "y", "w", "h", "to")]
        area = (x, 900 - y - h, x + w, 900 - y)
        if type(to) == str:
            c.linkURL(to, area, relative=1, thickness=0)
        else:
            c.linkRect("", "p" + str(to), area, relative=1, thickness=0)
    c.showPage()
c.save()
pdf = PdfReader(str(dest))
assert len(pdf.pages) == 14
for i, p in enumerate(pdf.pages):
    assert "FIRST CATCH" in p.extract_text() and len(p["/Annots"]) >= 3, (i, p.extract_text()[:40])
print(dest, len(pages), "boards,", sum(len(p["links"]) for p in pages), "links,", len(art), "pictures")
Path("figma").mkdir(exist_ok=True)
layout = {"pages": pages, "fonts": F}
Path("figma/layout.json").write_text(json.dumps(layout, ensure_ascii=False, indent=1))
layout["art"] = {k: base64.b64encode(f.read_bytes()).decode("ascii") for k, f in art.items()}
plugin = root / "tools/first-catch/figma"
if (plugin / "import.js").exists():
    Path("figma/code.js").write_text(
        "const book="
        + json.dumps(layout, ensure_ascii=False, separators=(",", ":"))
        + ";\n"
        + (plugin / "import.js").read_text()
    )
    import shutil
    import zipfile

    for name in ["manifest.json", "import.js", "Start here.txt"]:
        shutil.copyfile(plugin / name, Path("figma") / name)
    dest_zip = root / "output/first-catch/First Catch - Figma.zip"
    dest_zip.parent.mkdir(exist_ok=True, parents=True)
    with zipfile.ZipFile(dest_zip, "w", compression=zipfile.ZIP_DEFLATED) as out:
        for name in ("manifest.json", "code.js", "import.js", "layout.json", "Start here.txt"):
            entry = zipfile.ZipInfo("First Catch/" + name)
            entry.external_attr = 0o100644 << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            out.writestr(entry, (Path("figma") / name).read_bytes())
    with zipfile.ZipFile(dest_zip) as check:
        assert check.testzip() is None
    print(dest_zip, dest_zip.stat().st_size)
