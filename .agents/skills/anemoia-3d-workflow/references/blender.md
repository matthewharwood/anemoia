# Blender and DCC handoff

Choose the route that satisfies the user. Use the browser bridge for a live Studio send. Use a verified file for reproducible ingestion, offline edits or a requested export. Do not import the same asset twice. An already-open scene may contain unsaved work.

## Live DCC send

1. Identify the exact personal Studio asset, version, intended animation takes, units and Blender destination. Check the existing scene in Object Mode. Save a separate recovery copy when appropriate and authorized. Do not replace, close or factory-reset the user's working session.
2. In the intended full Blender window open the 3D viewport's **N → Tripo** panel. If missing, check **Edit → Preferences → Add-ons → Tripo Bridge**. For installation use the [official bridge](https://www.tripo3d.ai/integrations/blender). Use **Install from Disk** on the original ZIP when requested. A headless process cannot receive a UI send.
3. In the signed-in [Tripo Studio](https://studio.tripo3d.ai/) Chrome tab, choose **DCC Bridge → Blender**. Keep the tab and the destination open. Wait for **Connected** in Blender and verify the same destination before sending. This bridge is independent of Blender Local Control, the upstream Python add-on and the Tripo account MCP.
4. On this Windows workstation use PowerShell 7.3+ for the read-only check. It uses Node, the existing `%LOCALAPPDATA%\BlenderControl\mcp\client.mjs` and the Chrome peer on loopback port 60600. If multiple instances exist, give `-BlenderPid` from `blender-control list_instances`. With no helper, compare scene and object details directly in the UI. Ports may differ on another installation.

~~~powershell
$dcc = '.agents/skills/anemoia-3d-workflow/scripts/dcc.ps1'
& $dcc
& $dcc -OutFile 'output/shot-01/dcc-before.json'
~~~

5. For an authorized transfer, open **Assets → Edit in Workspace → Export**. Select required animations in the export panel. Check plan and quota prompts. Use **Send to → Blender** once. The asset preview may show only Download. Use the Computer Use skill with Chrome and the target Blender window for this UI action. Keep sign-in and any browser consent in the normal interface. Do not try to emulate the private bridge protocol. Wait for the transfer to finish in both applications and for the mesh to settle.

~~~powershell
& $dcc -Before 'output/shot-01/dcc-before.json' -OutFile 'output/shot-01/dcc-after.json'
~~~

6. Verify a new nonempty mesh in the intended PID, file and scene. Check the model identity, face count, dimensions, material assignments, UVs, texture resolution and missing paths. Inspect the rig and scrub requested clips. New mesh and image counts are supporting evidence only. A shared material can reuse an existing image. Use `get_object_info` for named objects, frame the selection with numpad period or `frame_selected`, and inspect highlights and normals in the viewport. The DCC script detects additive imports. A replacement, rename, PID change or ambiguous result needs manual inspection.
7. If a send stalls, inspect the Studio export and side-panel log, account entitlement, current file, object list, local network prompt and paired PID. A listener alone is insufficient. Do not disable browser security, widen loopback binding or resubmit an uncertain transfer. If live DCC was requested, a file fallback is a different result. Explain what is unverified.

## Blender controls and files

- Use the connected `blender` MCP or `blender-control` for bounded live reads and edits. Each invocation targets the active scene. `list_instances` and `get_scene_info` are read-only. Include the PID when more than one instance is open. `save_copy` leaves the working path intact. A timeout may leave a queued action. Check the actual scene before another mutation.
- A trusted self-contained GLB can be copied under a new name into `%LOCALAPPDATA%\BlenderControl\inbox`. Pass only its filename to `import_glb`. `export_glb` and `render_camera` produce unique files and manifests in the sibling `outbox`. Select the intended mesh, ancestors, armature and rehearsal camera for a selected export. Avoid exporting both the source and the cleanup duplicate. Camera rendering uses the visible scene.
- `clean_mesh_copy` is for a plain static mesh. Check seams, normals, silhouette and UV transfer after reducing it. Keep smart UV off for existing texture coordinates unless deliberately rebaking. Rigged meshes, shape keys, cloth, fingers and contact topology need deliberate retopology or skin transfer. `insert_keyframe` covers object transforms. Preserve existing keys and actions.
- For scripted work use `blender --background --factory-startup --disable-autoexec --python-exit-code 1 --python <trusted-script> -- <inputs>` with a fresh output directory. For a required interactive Python MCP, `flow3d upstream-session` starts a separate factory window on this machine. It accepts Python on localhost and is not the user's Tripo destination. Use a trusted local client only for that window and close it when done. Avoid broad code execution for ordinary bridge checks.

## Native export

Blender is Z-up. Export glTF in metres, Y-up with the intended forward axis. Check orientation in game, where heading 0 looks along −Z and 90° along +X. Apply transforms where safe before skinning. Check pivots, bind poses, bone scale, contact, animation sampling, PBR maps, alpha and normals. Render the same shot with Blender's storyboard camera for a geometry check. A Blender preview and a generic Bevy viewer both have different lighting from the game.

~~~powershell
$glb = '.agents/skills/anemoia-3d-workflow/scripts/glb.py'
uv run --python 3.13 --script $glb 'output/hero.glb' --need uv texture
# Only for an animated skeletal delivery with these requirements
uv run --python 3.13 --script $glb 'output/character.glb' --need skin bones
~~~

The script reads the GLB envelope and scene 0, reports the digest, triangle instances, UV0 coverage, core textures, skin attributes and animation targets, and fails missing requirements or compression. `--need motion` accepts a channel on any reachable node. `bones` requires an animated joint. `camera` is useful for a rehearsal. This metadata check cannot validate deformation, image decoding or visual quality. Reopen the delivered copy independently.

Native cards load **scene 0**, with embedded buffers and textures and mesh compression off. Preserve the source and compressed web copy. On this host `flow3d normalize original.glb native.glb` uses background Blender and a generic Bevy loader. Check sampler, color, skin, morphs, counts and clips against the original. A generic viewer result never replaces [Anemoia's own checks](production.md#play-and-compare). Ordinary cards ignore imported lights and cameras and do not automatically play baked skeleton clips. Author motion through the relevant encounter or an explicit runtime system.
