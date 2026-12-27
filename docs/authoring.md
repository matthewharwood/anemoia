# Making a card in Studio

Open **Anemoia Studio.app** from the project's `target` directory. The inspector on the right always edits the selected object. The left panel lists rooms on the map and objects inside a room. The status bar shows validation problems and the controls for the current view.

To try the workflow without touching the main world, start from a copy. The test fixture is independent of the editable world.

```sh
mkdir -p captures
cp -n tests/first-route.ron captures/workshop.ron
cargo run --release --locked --features editor -- --editor --world captures/workshop.ron
```

## First exercise · a fourth room

1. Select **The Orrery**, then **Floor**. Double-click the empty cell to its right. This creates a new tower card at `(128, 2, 127)`. Give it the name **Afterimage**. The pink outline marks a room outside the route from the start.
2. Keep the **Studio** template for now. Open **Layout**, choose **Bounds**, and drag a rectangle around the origin. In the inspector set the minimum X and Z to `-4` and `-6`, and the maximum to `4` and `6`. The canvas now measures 8 × 12 m. It still occupies one map cell.
3. Select the **arrival** entry in the hierarchy. Name it **From the dial** and place the eye at `(0, 1.4, 4)` with yaw `0`. The arrow points along negative Z. Names are editable. The link key below the name is stable.
4. Choose **Prop** and click above the center. Set it to **Sphere**, with position `(0, 1.6, -2)`. Give it a warm tint and some **Glow**. Add a **Condition** with **Visit at least** set to **2**. Add a second, cool orb in the same place with **Visit before** set to **2**. The object list lets you select overlapping objects individually.
5. Add a **Hotspot** near the orbs. Give it an action and response. Choose **Remember here** for a fact local to this card, or **Set flag** for something that can affect another card. The action appears on approach while looking at the hotspot. Set the radius to about 2 m.
6. Choose **Blocker** and drag a small rectangle under the orbs. The walker collides with this footprint. Leave space around the entry and enough room to use the hotspot.
7. Add an **Exit** behind the spawn at `(0, 1.4, 5.4)`. Choose **Interact**, give it a label and click **Pick on map**. Select **The Orrery**. Choose its arrival and select **From the dial** as the return arrival. Click **Create return link**. The reverse exit starts at the target's arrival. Move it in The Orrery's layout to the desired door and place a prop there to mark it.
8. Open **Scene**. Right-drag to look around and use WASD with Q/E for height. Place the cursor over the viewport for flight. **Drop entry** records your current camera pose. Use **Handles** to inspect the clean scene. For quick feedback, select a marker and drag along its horizontal plane. Use the inspector to set exact height, scale and rotation.
9. In **Playtest state**, choose the arrival and visit number. Test visit 1 and visit 2. **Apply to scene** refreshes the preview. **F5** starts a disposable run at the selected card with the chosen values. Travel through the link and back. Press **F5** again to resume editing. A real visit increments only when a destination becomes active.
10. Return to the map. Use **Start here** in Route Inspection at The Lensmaker, then select Afterimage to check the directed path. Save with **Command-S**. Validate and play the workshop outside Studio.

```sh
cargo run --locked --release -- --validate-world --world captures/workshop.ron
cargo run --locked --release -- --window --world captures/workshop.ron --card Afterimage
```

The new card exists only in the file you opened. The main game starts from `assets/world.ron`. To use an edited document in the packaged game, make it the project world and run `tools/package-mac.sh` again.

## Map and inspector

| Action | Gesture or field |
|---|---|
| Browse | Search the card list or choose City or Tower. Enter a level or use − and +. Tower navigation skips 0. |
| Orbit | Drag in **3D stack**. Shift-drag pans. **Cut above this floor** removes higher layers from the view. |
| Frame | Scroll around the pointer, press **Fit** for all visible cards, or **Locate** to return to the selection. |
| Create | Double-click empty floor space or select a cell and press **+ New**. An occupied target is never replaced. |
| Duplicate | Clone the selected scene, its boundaries, objects and rules. The clone gets a new UUID and starts without exits. |
| Move | Drag a card to another empty cell in **Floor** or edit X, Y and Z in the inspector. Other cards keep their links. |
| Work in metres | In **Layout**, right-drag to pan, scroll to zoom and hold Shift to snap the pointer to 25 cm. **Fit** resets the view. |
| Place | Choose a tool and click. Draw bounds or blockers by dragging. Escape cancels the current tool. |
| Frame a view | Select an entry and choose **Preview from here**. Fly in Scene and choose **Use camera pose** to update it. |
| Change the start | Select a card, expand **Identity**, and choose **Set as start**. This uses its first entry. |
| Undo | Command-Z or **Undo**, then Shift-Command-Z or **Redo**. Text fields handle their own typing history while focused. |
| Delete | Choose **Delete selected card** and confirm. Incoming exits are removed in the same undo step. The start and referenced discovery rules must be reassigned first. |

The entry arrows and trigger radii are authoring guides. A passage or hotspot uses a trigger volume. Place a visible door or other cue as a prop. For an automatic passage choose **Walk through**. A crossing from outside activates it. A player spawning inside can leave without immediately bouncing back.

## Bring in a Blender scene

1. Build in metres. Apply object transforms, include the intended geometry in the first scene and export as binary glTF 2.0 (`.glb`). Embed textures and buffers and leave mesh compression disabled.
2. Select the **card** in Studio and drop the file onto the window to replace its environment. To bring in a movable layer, select a **prop** before dropping the file. You can also choose a model from the asset list.
3. Studio copies the file into `assets/imports/` with a unique suffix. The source stays untouched. The game loads glTF scene 0, including its geometry and materials. The card owns its gameplay camera, exposure, fog and lights. Imported cameras and lights are disabled.
4. Draw walkable bounds, blockers and entries for the new geometry. Blender Z-up transforms through glTF to Bevy Y-up. Heading 0 faces −Z and heading 90 faces +X. Pitch is in degrees. The indoor walker holds the entry's eye height. The native grove follows its terrain and uses additional tree collision, shown as circles.
5. Select **Point light** in a prop for illumination. Tune range, intensity, shadows and tint. For spatial loops, drop an Ogg Vorbis file on a prop or select it from the library. Keep the emitter's scale at one and set its gain. Removing a reference leaves the imported source available to other cards.

The first implementation supports static GLB scenes and rigid prop motion through spin and vertical bob. Author stairs, uneven indoor surfaces, custom mesh collision, or skeletal animation as future renderer or movement extensions. Current indoor collision uses a flat X/Z frame with rectangular blockers.

## Story rules

Conditions in one list all have to match. Add separate objects for alternatives. Prop visibility, light, looped sound, hotspots and exits use the same predicates. The first matching card hint appears briefly upon arrival. An ordinary locked exit can be discovered. A concealed one stays hidden until its conditions match. Give the corresponding gate prop the same condition to conceal its geometry.

| In the document | Meaning |
|---|---|
| `Has("Key")` / `Equipped("Key")` | Inventory ownership or the current equipment slot |
| `Flag("open")` / `Unset("open")` | A global flag exists or is absent |
| `Here("inspected")` | This card remembers a local fact |
| `Visits(2)` / `Before(2)` | From the second arrival onward or only before the second arrival |
| `Discovered("…uuid…")` | The named card has actually been visited |
| `Give("Key")` / `Equip("Key")` | Add an item or add and equip it |
| `Set("open")` / `Clear("open")` | Change a global flag |
| `Remember("inspected")` | Add a fact to the source card |

Effects run in authored order. Hotspots apply immediately. A passage commits its effects only on successful arrival. Story strings are case-sensitive. The first route uses **Viewing glass** with a capital V. Studio lets you seed a visit count, one equipped item and a flag for previews.

## Protect the work

A save validates the graph, boundaries, asset files and arrival points. Resolve the diagnostics in the inspector, including every new exit's destination. An unreachable room is a warning so you can keep unfinished rooms. Studio checks that its original file still matches the copy on disk before replacing it. If another editor has changed it, reconcile the versions before saving. Closing a dirty Studio window offers save, discard or keep editing. Imports already copied to the library remain available after undo.
