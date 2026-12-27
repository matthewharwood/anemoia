# Card world architecture

The unit of authorship is a card. Each card has a permanent identity, one map address and its own coordinate frame. A directed exit selects an arrival on another card. Only the exit creates a route. This keeps geography, physical scale and narrative order independent.

## The vertical slice

```text
CITY                                         TOWER
                                             Y +254     available
                                                 ⋮
                                             Y   +2     The Orrery
                                                          ↑ use the glass gate
                                                          ↓ use the return door
Y 0   The Lensmaker ── walk through arch ──▶   Y   +1     The Grove
                    ◀── use city gate ─────
                                             Y   −1     reserved
```

The city is a separate X/Z plane. The tower stack skips zero. The basement has no assigned scene, link, reveal rule or story beat. It can be reached only if an author creates one. The first card is the city workshop. The grove is the tower's first entry. The Orrery checks the current visit to choose between the moon and sun meshes, their corresponding light, and the dial interaction.

## Space and identity

| Concept | Representation | Invariant |
|---|---|---|
| Card | Stable UUID | A move or display name edit keeps the same identity. Duplicating creates a new one. |
| Address | `City` or `Tower` cell, written `(x, y, z)` in RON | X and Z are each 0 through 254 inclusive. Y accepts −1, 0 or 1 through 254. |
| Map | City or a tower floor | The city marker 0 never consumes a tower slot. The tower has 255 levels. |
| Cell lookup | Packed `u32` key | Independent stack bit, nonnegative floor ordinal, Z and X. The basement uses tower ordinal 0. |
| Entry | Card ID and stable key | A reference survives a renamed arrival. Pose includes metres, yaw and optional pitch. |
| Exit | Stable key local to the source card | The destination, activation, conditions, visibility, and effects are authored explicitly. |
| Footprint | Local X/Z rectangle | Defaults to [−15, 15] on each axis. It can be resized independently of map occupancy. |
| Contents | Template or GLB scene plus layers | Props and artwork can extend past the walkable frame. |

At full address capacity there are 16,581,375 possible tower cells and 65,025 possible city cells. Empty cells have no resident card, ECS entity, mesh, or entry in a save. The atlas draws a grid of lines for context.

## Code boundaries

| Module | Responsibility |
|---|---|
| [world](../src/world.rs) | Domain types, spatial tests, graph compiler and path queries |
| [story](../src/story.rs) | Progress, rules, discovery, inventory and speculative travel |
| [author](../src/author.rs) | RON, asset preflight, atomic writes and bounded edit history |
| [runtime](../src/runtime.rs) | Travel transaction, pointer modes, use prompts and checkpoints |
| [cards](../src/cards.rs) | Asset staging, activation, layer visibility and entity ownership |
| [grove](../src/grove.rs) | The first native scene: baked fields, terrain, ferns, trees and light |
| [player](../src/player.rs) and [camera](../src/camera.rs) | 120 Hz movement, tree response, camera replay, and the one lens and listener |
| [atmosphere](../src/atmosphere.rs) and [sound](../src/sound.rs) | Volumetric air, display grade, footsteps and ambience |
| [atlas](../src/map/atlas.rs) and [map](../src/map.rs) | Filtered chart, 3D projection, picking and player UI |
| [editor](../src/editor.rs) | Editor state and document changes behind the editor feature |
| [workspace](../src/editor/workspace.rs), [canvas](../src/editor/canvas.rs), [inspector](../src/editor/inspector.rs) | Floor tools, local layout, scene picking and rule editing |
| [validation](../src/validation.rs) | Launch modes, fixed captures and frame time reports |
| [exercise](../src/exercise.rs) and [editor check](../src/editor/check.rs) | Rendered route, actual input loop, failure checks and disposable Studio session |

The library stores authored data independently of Bevy entities. The executable owns render assets, audio sinks, live input and GPU state. Stable references cross that boundary. Save files never contain ECS entities, texture handles, graph indices, local positions or camera matrices.

## Compilation and cost

`assets/world.ron` is a versioned source document. Validation rejects unrepresentable addresses, repeated IDs or cells, missing targets, invalid rules, unsafe paths, obstructed entries and invalid camera or transform values. Full asset preflight is available through Studio Save and `--validate-world`. Native grove checks include tree clearance and the size of the baked fields. Bevy performs the actual scene decode during staging.

The compiler builds one immutable catalog from the document. Runtime references use integer indices into the card vector. Hash tables index UUIDs and packed addresses. Directed edges use compressed sparse row storage, with a contiguous target slice per room in exit order.

| Operation | Work |
|---|---|
| Look up identity or occupancy | Expected constant time |
| Scan for triggers | Current room's exits and hotspots |
| Walk and slide | Local rectangles and, in the grove, nearby trunk tests |
| Find a shortest unweighted route | Breadth-first search, O(cards + exits) with O(cards) temporary storage |
| Store graph and indices | O(cards + exits) plus authored content |
| Build a player chart | Filter authored rooms and exits at map opening, then group rooms by occupied floor |
| Draw the atlas | Test active floor slices, clip, then depth-sort visible geometry. Small zoom levels use dots. |
| Undo | Keep up to 128 transactions of touched cards and the start address reference |

Structural route inspection includes gated edges. A state-filtered search freezes predicates against a given save, so it cannot prove that a puzzle is solvable. One-way links are valid. Reachability is a warning for isolated drafts. The editor revalidates the document after committed changes and caches the filtered list and route edges. A large project's serialized data and validation time still scale with authored content.

## Travel and residency

1. During play, calculate interactions from the current card. Test walk thresholds against the previous and current positions so a narrow threshold can be crossed between ticks. Use exits and hotspots require proximity and attention. Predicates gate feedback and activation.
2. An eligible nearby destination can start loading before the player crosses. At most one pending root accompanies the current root. Changing direction can cancel an obsolete prefetch. The new hierarchy is hidden, with its sound emitters inactive.
3. Stage a prospective progress snapshot. Record the traversal, apply effects to the source, then count the destination's arrival in that snapshot. Freeze gameplay input and fade out over 160 ms.
4. Wait for dependencies, GLB scene instances, any grove preparation, and a valid arrival. On failure discard the pending root and snapshot, restore control and retain the current scene and checkpoint. A failed speculative asset is suppressed from immediate background retries. Explicit travel can retry.
5. At black, retire the old root with its descendants and install the destination. Set the camera pose, projection, exposure, atmosphere, color and ambient light. Keep one player camera and one spatial listener. Commit progress and save, allow six render frames to settle, then fade in over 220 ms.

The runtime retains level metadata and shared renderer resources. It loads both conditional variants belonging to a staged card so a state change can swap a layer without loading a new scene. Removing a root releases its handles. Asset cache retirement and GPU driver allocation can lag the ECS change. This bounds live scene ownership, without imposing a hard memory cap on an arbitrarily large imported GLB.

The grove uses baked height and fog fields, a directional probe atlas, and a shared placement file. Terrain meshes and fern geometry are prepared off the main thread. Native terrain, foliage, light and sound are planted on activation. Grove-specific motion runs only while the grove is the active card. The portrait replay suppresses card overlays and added gameplay props. Both views use the same navigable environment and responsive vegetation.

## Persistence and authoring

Campaign progress holds the current destination, inventory, current equipment, flags and a sparse map of card records. Each record tracks visits, local facts, known exits and crossed exits. Rules use case-sensitive author-defined keys. A checkpoint reload validates its version and named arrival and keeps its prior count. Renaming an item key or deleting a saved card, exit or arrival requires a content migration decision.

The player map constructs a separate chart. A room enters the chart after an arrival. An exit enters after discovery. Destination identities are withheld until the exit has been traversed and the destination visited. Discovery survives closing the map and relaunching the game. The atlas has no travel command.

Studio maintains an editable source, undo history, validation, and an isolated preview. Dragging uses a draft until release. The preview uses the same loader and camera as play. F5 creates a fresh progress snapshot from the selected arrival and trial settings. Editing or previewing never writes campaign progress. RON writes use a unique temporary file in the same directory, sync it, and replace the destination by rename. Studio additionally detects a changed source file before saving.

## Extending it

For a new vignette, start with an imported scene, authored layers and predicates. For specialized simulation, add a scene variant to the library, a module beside the grove that lists its files, prepares off the main thread and plants entities under the card root, and the corresponding Studio controls. For a new predicate, implement validation and evaluation together and add an inspector choice and a regression test. Version format changes deliberately. Keep a copy of old saves and documents when changing stable story keys.

Future procedural generation can produce the same `Source` type, assign stable IDs from persistent authoring data and run through the same validator. Nothing in the current route generates unvisited rooms or prescribes the basement's progression.
