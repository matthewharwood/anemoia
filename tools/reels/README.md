# Earlier films

These files preserve the authoring tools for the Passage, Porchlight and Threshold films. The current game uses [First Catch](../../docs/first-catch.md). The older tools rely on the original media, fonts and workstation. Their relative paths assume the scripts live beside the footage.

To restore missing tools on a workstation that has the original media, run these commands from the repository root. Existing edits in the production folder are preserved.

```sh
mkdir -p output/reels/112
rsync -a --ignore-existing tools/reels/112/ output/reels/112/
```

Edit the source here and copy the specific file to the production directory before exporting. Rendered files, generation receipts and the original media stay in the ignored `output/` folder.

The historical PDF makers read private links from the environment. Supply only the values used by the edition you are rebuilding.

| Edition | Variables |
| --- | --- |
| Porchlight | `ANEMOIA_PORCHLIGHT_REVIEW`, `ANEMOIA_PORCHLIGHT_FIGMA`, `ANEMOIA_FIGMA_FILE_KEY` for the plugin |
| Last Stop | `ANEMOIA_LAST_STOP_REFERENCE` |
| Evergreen | `ANEMOIA_GROVE_FILM`, `ANEMOIA_COSTUME_REFERENCE` |
| Lineages | `ANEMOIA_GROVE_ORCS`, `ANEMOIA_TWILIGHT_VAMPIRES`, `ANEMOIA_OPAL_TIDE` |
