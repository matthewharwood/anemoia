# From an illustrated entry to a playable moment

Paths in commands start at the repository root. Use existing assets at their latest approved stage. Keep provider IDs and raw takes local to the shot. Resume with the same frame, source hash and intent when continuing after a handoff.

## 1–3 · Story and visual lock

Look up the field-guide entry by key or name in [the register](../../../../atlas/features.csv). A key such as 112 identifies a subject. It can also name a related reel. Check the brief, page, status, art, related mysteries and actual runtime before claiming a feature exists.

~~~powershell
$wf = '.agents/skills/anemoia-3d-workflow/scripts'
uv run --python 3.13 --script "$wf/shot.py" brief 112
# Optional when starting a new take
uv run --python 3.13 --script "$wf/shot.py" brief 112 --start output/112/take-01
~~~

The optional `shot.json` carries the atlas entry, plate digest, story, approved inputs, camera, techniques, sound, Tripo work, DCC evidence and playtest findings. Fill only the applicable fields. Update `next_check` on handoff. For a continuing take read that same file. Empty fields mean unknown. A saved record grants no approval. Keep one entry per intended Studio task in `tripo.operations` with its creation tool, input digest, idempotency key, admission status, task ID and resulting asset IDs. Keep secrets and signed links out.

- Start with one sentence and three to five beats that work in about 20 spoken seconds. Identify what the player sees, does and can return to. Keep authorship and unlocks grounded in [the card rules](../../../../docs/architecture.md).
- Use the Anemoia Figma taxonomy of dungeons, characters and monsters, or the local `atlas/books/` and `atlas/reader/`. Check the active file and node. The desktop MCP can read the open design. For requested writes, use the authenticated cloud Figma plugin, its file session and design skills. If it needs sign-in, continue with local plates. Do not publish or rearrange the board as a side effect of a lookup.
- Lock silhouette, scale, prop anchors, surface response, lighting, palette and the required views before motion. Use image generation or the connected ElevenLabs image workspace for requested variants. Keep a hero still, character sheet where useful, environment plate and one keyframe per beat. Carry one identified reference set through the shot. A good still should hold up as the poster. For an authorized board edit, group these approved images, palette and lighting reference beside the entry in Figma.
- Use [the Dreamcore target](../../anemoia-dreamcore/references/look.md) here. Preserve recognizable warm props against the mist. Record whether each plate is neutral or already graded. For First Catch the accepted reward board is `art/jar/boards/finish.png`, not the discarded reward trial.

## 4–5 · Storyboard and motion

For each shot specify in/out time, source fps, aspect, framing and lens, eye position, camera movement, action and consequence, continuity anchors and a voice or foley cue. Pick three to five **visible techniques** suited to the shot. For each, name what the player can observe and what must respond in real time. For example, a glass handoff needs rim refraction, hand IK, a stable grip and the butterfly folding at the opening. A flooded room might need Gerstner displacement, buoyancy, depth absorption and Jacobian foam. Cloth, instancing, GPU particles, volumetrics, lightning and fracture apply where the shot calls for them.

For the photorealistic reference film, use locked stills as image-to-video start frames. Verify the current model schema, start/end image support, aspect, duration, cost and permissions before submitting. Keep the cut and the individual takes. Check identity, contact, parallax, readability and sound timing in motion. Go back to a still for a visual redesign. Only advance when the cut holds up on its own. Extract a hero frame per asset, consistent turned views, clean environment plates, proportions and material cues. Use the approved clip for framing and motion targets. It is not the interactive scene.

## 6–7 · Frames, geometry and sound

~~~powershell
# Zero-based frame indices in the source stream. The output folder must be new.
uv run --python 3.13 --script "$wf/shot.py" frames "output/take/locked.mp4" "output/take/refs" 0 24 48
~~~

`frames.json` contains the source hash, stream metadata and actual decoded timestamps. Preserve the camera crop and note variable-rate timing. For a broad survey use `flow3d frames input.mp4 output/survey --fps 2`. Keep those samples distinct from exact frame indices. For the canonical Grove reference use [the source comparison instructions](../../anemoia-dreamcore/references/proof.md) instead.

| Need | Action and evidence |
|---|---|
| Existing Grove or First Catch | Reuse measured terrain, paths, rigs, approved bakes and light fields. [First Catch](../../../../docs/first-catch.md) distinguishes the delivered game from [the earlier films](../../../../tools/reels/README.md). |
| New static environment | Put only aligned, overlapping, stable views in a clean directory. Run `mapanything output/plates output/blockout --max-views 8` if installed. Treat `scene.glb`, `points.ply` and `cameras.json` as blocking and camera evidence. Check processed crop, principal point, moving subjects, holes and scale against a known distance. Never assume a generated camera move is metrically consistent. |
| Hero, prop or creature | Use [Tripo Studio](tripo.md) with the approved views. If a different provider is wanted, `flow3d hunyuan-online` checks Tencent's public service. Adding an input file transmits it externally. Preserve private source restrictions and check the intended use. |
| Deformation | Consider hosted UniRig through Studio for suitable bodies. Check topology and actual motion. Keep purpose-built wing, glass, finger and contact controls when a generic rig cannot express them. |
| PBR or illumination | Search Poly Haven with `flow3d find stone --kind textures` or `--kind hdris`, then `flow3d fetch rock_wall_02 output/stone --size 1k`. Use sRGB for base color, data space for normal, roughness and metallic. An HDRI in Blender does not replace the native atmosphere. |
| Camera rehearsal and handoff | [Transfer to Blender](blender.md), render from the storyboard camera and compare contours, contact, scale, materials, light and occlusion against the matching reference. Keep the original and each derived export distinct. |
| Dialogue and effects | Reuse approved recordings. For new ElevenLabs takes, log line ID, authorized voice, in/out, foley and listener position. `flow3d audio input.wav output/step.ogg` makes 48 kHz Vorbis. Recheck cadence, spatial placement, captions and jaw cues at gameplay speed. |

## Play and compare

1. Map the export to [the authoring contract](../../../../docs/authoring.md). For a card, place a vetted runtime copy under `assets/` and reference it from `assets/world.ron`. Keep stable UUIDs, entry/exit keys, metres, bounds and conditions. A Studio drop on a card replaces its environment. Select a prop to add a layer. Preserve the original before an intentional replacement.
2. Recreate the approved pose in the game's own camera. Check FOV axis, lens, near plane, aspect, position, look direction and shot time. Match the still, then move and interact. Test the actual runtime techniques, return visits, collision, reach, silhouettes and audio. A guided playback alone cannot prove a controllable exchange.
3. For native changes run `cargo run --release --locked -- --validate-world`, then the affected card or `--first-catch-check` where relevant. A static world check cannot verify a render. First Catch's 94-second 30 Hz pose bake, 60 Hz delivery and the Grove's 24 fps source replay use different clocks. Inspect the [native encounter](../../../../src/first_catch.rs) and [matching web logic](../../../../web/src/game/lesson.ts) before changing their contract.
4. Use [grade and performance verification](../../anemoia-dreamcore/references/proof.md) for matched evidence. For WebGL changes exercise the actual browser. Check for shader compilation errors, missing assets and differences at the same cut. Do not assume a new Bevy asset automatically appears in `web/public/`.
5. Return framing and motion errors to the camera or animation. Return surface, deformation and contact errors to modeling or lighting. Return identity and palette changes to the stills. Optimize overdraw, mesh density, draw calls and repeated instances against measured frame time. Recheck the approved composition after each material change.
