# Anemoia • Eight field guides

[Read locally](reader/index.html) · [Editorial sources](books/) · [Muse Video workflow](muse/README.md)

![The eight books and all 64 chapters](proof/library.png)

**Read across a row** to follow a subject from the first light in the Grove to the last window. **Read down a column** to plan one place from eight angles. The library itself is the first frame on every Figma page. A title opens the volume. Each picture goes straight to a chapter. In presentation mode the links across pages load the appropriate Figma prototype.

For a short walk choose the top left picture, then **The fern snail**, **Afterimage I** and **A curl of copper**. That last turn crosses into the dragons’ book. For a longer walk, find out where the wet sock went.

| Book | Read in the local reader | Subject | Source |
|---|---|---|---|
| I | [Neighbours in the Mist](reader/index.html#01-02) | Monsters & Creatures | [51 pages](books/1.json) |
| II | [A Guard at Every Door](reader/index.html#02-02) | Warriors & Weapons | [51 pages](books/2.json) |
| III | [Rooms That Remember](reader/index.html#03-02) | Dungeons & Tombs | [51 pages](books/3.json) |
| IV | [A Grammar of Light](reader/index.html#04-02) | Wizards & Spells | [51 pages](books/4.json) |
| V | [The Weight of Weather](reader/index.html#05-02) | Beasts & Behemoths | [51 pages](books/5.json) |
| VI | [The Hoard of Hours](reader/index.html#06-02) | Dragons & Treasures | [51 pages](books/6.json) |
| VII | [A Way Back by Water](reader/index.html#07-02) | Places & Portals | [51 pages](books/7.json) |
| VIII | [The Makers of Morning](reader/index.html#08-02) | Artificers & Alchemy | [51 pages](books/8.json) |

Each book has a shelf, contents, eight illustrated chapters with five entries apiece and one closing Afterimage. Each entry contains a class, a memory, field notes, a way to play, a spatial discovery and a model brief. The [320-row register](features.csv) links these to a stage, area, story milestone, plate and related mystery. A key such as 112 means book I, chapter 1, subject 2. The register distinguishes 19 entries that describe aspects of the current opening from 301 proposed subjects. The hidden discoveries are all proposals. No new gameplay has been installed.

## Reader and print

Open [index.html](reader/index.html) directly on the Mac. Use the arrows to turn, Home for the shelf, / to search, and the browser’s Back command to retrace a jump. **Hide discoveries** lets you uncover the written exception one page at a time. A painting may still give a clue. **Sound** plays a different optional ambient loop for each stage. On the production machine, append `?studio` to the reader URL before any page fragment to show links to local exports. **Muse** opens the current study and its setting with downloadable reference files and two copyable prompts. **3D study** opens a matched front and reverse comparison.

The local reader has two extra illustrated endings. Reach page 51 of any book and follow the small gold words in the top bar. The book remembers which Afterimages you opened in that tab. A later action takes two or three seconds. Click again or leave during it to cancel. The invitation remains available. The local version simplifies the physical gestures into reading, waiting and returning. See [the full design, including spoilers](afterimages.md) and [the rules](afterimages.json) for the game proposal. This optional layer is separate from the 408 Figma and PDF pages.

The design size is 1440 × 900. For A4 or US Letter choose landscape and fit to printable area. The combined edition in `output/pdf/Anemoia.pdf` keeps all links internal. Keep the eight smaller PDFs side by side for cross-volume jumps. Some viewers restrict links between files.

## Design and production

- [The borrowed light](brief.md) gives the emotional premise and eight stages. [Game design research](design.md) connects the precedents to choices, discovery and staging. [Sources and shot analysis](provenance.md) includes the Drive capture, the current build and the eight public publisher descriptions used for comparison. Full copies of the source books were unavailable.
- [Bevy implementation plan](implementation.md) separates current behaviour, proposed systems, milestone tests, save safety and performance targets. [Afterimage tests](check_afterimages.py) exercise a design model in memory. They assume places can be revisited.
- [Art review](art/review.md) and [Muse workflow](muse/README.md) identify details to preserve or resolve. The locally generated `muse/shots.csv` includes both prompts and uses paths relative to this folder. No Muse clips were generated. The separate Ticket Lantern study stays private.
- Built-in ImageGen produced the [chapter paintings](art/prompts.json), [studies](art/studies.json), [discovery scenes](art/mysteries.json), [revised studies](art/corrections.json) and [extra endings](art/codas.json). These links contain the prompts. The source PNG sheets are in [art](art/). The 401 images in the core editions include 320 study plates, 64 chapter paintings, eight Afterimages and nine game stills. [ElevenLabs prompts](sound/prompts.json) correspond to the eight reader effects in numerical order. The reader starts silently.
- PP Woodland carries the titles, PP Eiko the field notes, PP Editorial New Italic the remembered voice, PP Neue Montreal the instructions and PP Fraktion Mono the index. The five Mac font families are provisional across 14 named local styles in Figma. Fonts are referenced locally in the browser. Recheck line breaks when changing families.

## Verification and files

The latest saved version in Game Projects is **Anemoia · Plates for the motion studies**. The original import recorded 13,216 text layers, 1,232 image placements, 7,156 local interactions, 524 cross-book interactions and no width warnings. The revision changed 77 study images in place and read 7,680 interactions back. Desktop presentation tests included 01-01 → 01-03 → 01-05 → 01-51 → 06-07 → 06-01 → 08-45 → 08-50. The local reader audit, PDF audit and motion brief audit are separate from that Figma test.

The editorial sources live in [books](books/), [arc.json](arc.json) and [echoes.json](echoes.json). The local development plugin uses [this manifest](plugin/manifest.json) and [source](plugin/import.js). It recognises its own bound frames and does not synchronise subsequent text edits. Preserve the Figma version before an editorial revision. The source and the canvas can evolve separately.

For the optional Figma import, set `ANEMOIA_FIGMA_FILE_KEY` or put a `fileKey` string in the ignored `atlas/plugin/project.local.json` before running the composer. An unconfigured plugin stops before editing the file. Keep its generated `code.js` local.

To rebuild the local editions on the design Mac, use Python with NumPy, Pillow, ReportLab, PyMuPDF and Playwright with Chromium. ImageMagick and the original game captures are needed only to regenerate the JPEGs. These commands replace generated outputs in this workspace. They do not publish or edit Figma.

```sh
# Optional, with the original captures only
python3 atlas/assets.py
python3 atlas/compose.py
python3 atlas/muse/prepare.py
python3 atlas/check_afterimages.py
python3 atlas/check_pdf.py
python3 atlas/check_reader.py
# Add --studio to require the private 3D study and PDF as well.
python3 atlas/muse/check.py
```
