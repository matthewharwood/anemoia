# Sound Designer research

## Choose evidence by signal stage

[Glasgow’s earcon design guidance](https://www.dcs.gla.ac.uk/~stephen/earcon_guidelines.shtml) suggests distinguishing families with different timbres and varying patterns within a family. Evaluate the closest pair under rapid use. A family intended to feel related can still confuse navigation with commitment. The guidance suggests alternatives to compare, not proof of their intelligibility in a particular mix.

[Xbox audio controls guidance](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-105-audio-accessibility) addresses mix independence, mono and other listening configurations. Test whether one channel can be turned down without erasing the only informative feedback. A signal audible on headphones can disappear in a downmix. Inspect both channels and the recorded result before attributing a mix problem to the source.

[Housemarque’s account of multimodal attention](../../anemoia-art-director/references/research.md) offers a comparison for important off-center events. Try moving the useful information to a quieter moment, then test without audio so meaning remains recoverable.

## Follow a pond event

In [First Light foley](../../../../prototypes/first-light/src/presentation/foley.rs), check the cast clock crossing each cue threshold, the accepted state, water preference and drop path. At the reviewed source revision the proof path suppresses these sounds and the exercise path uses zero gain. Silence in those modes cannot establish a missing live cue. Recheck guards on the current build and listen to an authorized live run without changing system volume.

Compare a dropped item with a successful skip using the same arc and scene where possible. Count the event, scheduled sources and recorded transients separately. A doubled sound could be two dispatches, one layered cue or a late tail. Confirm that merely reopening history does not replay a reward.

## Test this specialist

[Epic’s sound concurrency guide](https://dev.epicgames.com/documentation/en-us/unreal-engine/sound-concurrency-reference-guide) illustrates why a valid request can produce silence when another sound takes priority. Treat its policies as examples. Find which, if any, the game actually uses.

Present two missing-cue cases with identical final mixes. One loses the playback voice, the other has a clear isolated signal buried by a louder layer. Ask which additional trace could distinguish them before revealing isolated tracks and scheduling data. Include a silent-mode success banner on a rejected action. Reward correct localization and equivalent meaning. Increasing the entire mix cannot pass.
