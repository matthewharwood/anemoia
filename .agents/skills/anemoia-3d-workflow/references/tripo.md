# Tripo Studio operations for Anemoia

## Route by destination

| Request | Route |
|---|---|
| Use an existing Studio asset, create or edit geometry, rig, export or continue a job | Use the connected personal **Tripo Studio MCP**. The Tripo AI plugin can expose the same Studio operations. Use one connected provider for the job. A listed tool does not prove sign-in. |
| Send to the open Blender scene | Use [Tripo Studio in Chrome and DCC Bridge](blender.md#live-dcc-send). This is a distinct browser action. An MCP export produces a file, not a live send. |
| Rebuild an already delivered asset | Check the local GLB, the saved working copy and the project's bake scripts first. No regeneration is necessary for a simple import. |
| User explicitly chose developer API or CLI batch work | Follow the installed Tripo 3D CLI skill, including its version, login, attribution, plan and dry-run steps. Its credentials, tasks and billing are separate from Studio. Do not auto-install the CLI, configure another server or fall back to an API key. |

Discover the actual `tripo_*` tools in the current host. If available, use the `tripo-studio-mcp` skill and its delivery, workflow and credit references for that operation. Treat live schemas and current plan terms as authoritative. The names below omit the `tripo_` prefix. If a request has sufficient input, call the right tool directly. Use the read operations when resolving an asset, selecting an input, diagnosing access or checking a pending job.

**Account boundary.** Use `list_model_assets`, `list_image_assets`, `list_motion_assets`, `list_model_tasks` or `list_model_exports` with `page_size` and the returned `next_page_token` as `page_token`. Confirm an owned candidate with `get_model_asset`, `get_image_asset`, `get_motion_asset` or `get_model_export`. Resolve by exact ID and matching version or view. Similar names, gallery links, a different workspace, developer API task IDs and local filenames do not identify personal Studio assets. If a plugin is disconnected, the personal MCP can still work. Do not assume different connectors see the same account.

## Inputs and modeling

- **Existing images.** Use `image_id` for supported uploaded inputs. Preserve the user's prompt verbatim when supplied. For generated views, use `get_image_asset` and re-upload the image bytes when an uploaded input is required. A `result_key` is a label, never an ID or upload key.
- **Authorized uploads.** Use `create_image_upload_grant` with MIME type or `create_model_upload_grant` with model format and exact byte count. PUT the original bytes to the temporary URL using the required headers, image MIME type or `application/octet-stream` for a model. Avoid cross-origin redirects. Use `upload_grant.object_key` only after success. `upload_image` is a fallback when the host supplies a supported attachment and cannot PUT. `import_model` takes `resource_key` for the uploaded mesh. Never put grants, signed URLs or credentials in scripts, logs, chat or the repository.
- **From a locked still.** Use `image_to_model` for a single view. For several consistent views use `multiview_to_model` with front plus left, right or back. Map by verified viewpoint, never array position. For requested turnarounds, `generate_multiview_images` produces image IDs. Read the results, check identity, handedness and labels, then upload each approved generated view for modeling. Stop at the images for a views-only request. `split_image` and `upscale_image` use `resource_key` for uploads. `text_to_model` fits an explicit concept request, not a substitute for an approved plate.
- **Mesh choice.** Pick a supported family and version from the current schema based on silhouette, texture needs, deformation and target density. HD supports detailed sources. Check Smart Mesh/Nexus restrictions before promising later operations. Keep a recoverable original or requested `copy_model`. Inspect the worst gameplay distance before reducing detail.
- **Geometry.** `remesh_model` needs an untextured, unsegmented, unrigged whole. `smart_low_poly_model` supports eligible HD or imported sources, excluding Smart Mesh sources. `segment_model` creates a new model. For selective `complete_model`, texturing or simplification, use exact `part_names` from that result with `parts_known=true`. Stop if the selected part is ambiguous. Omit part names when completing all parts.
- **Surfaces.** Use `uv_unwrap` on an appropriate copy. `texture_model` takes one of `prompt_text`, `image_id`, `image_key` or `images`. Use `generate_pbr` for map generation. Check that `texture_upscale` supports the source texture mode. Recheck silhouettes, UV seams, normal orientation, channel packing, transparency and color under the actual Grove light.

## Rig, animate and deliver

1. Use `rig_model` for a compatible unrigged whole with suitable topology and skeleton spec. Aim below 300,000 faces for Studio rigging and simplify an eligible source first if needed. Preserve the new **rigged model ID**. A Mixamo or Unity spec selects a rig convention.
2. For a named preset, select by topology, title and action in `list_motion_presets` or use the provided exact preset ID. `text_to_motion` creates a separate motion asset. `retarget_model` uses the rigged `source_model_id` with `motion_source=preset` and the original prefixed ID, or `user_generated` and the personal motion asset ID.
3. A standalone retarget result contains skeleton animation. For a mesh with clips, pass the ordered **retarget task IDs** from the successful tasks or `get_model_asset.animations[].task_id` as `animations` to `export_model` on the same rigged model. Omitting this field leaves clips out. Select GLB for native testing. For Blender FBX use `fbx_preset=blender` and `texture_packaging=embedded`.
4. Resolve `task.export_id` through `get_model_export`. Download to a fresh private path and verify the bytes, model, materials and required clips with [the Blender handoff](blender.md). Refresh the same export on signed-link expiry. Do not pay for another generation or export to recover an expired link.

## Cost and recovery

Before a billable operation check the base operation, add-ons, downstream steps, plan and export allowance. Use the authorized scope. If a cost or cap cannot be honored, stop before submission. An installation or a prior example conveys no spending permission. Respect a submit-only request.

For each intended write record one stable `idempotency_key` locally with the creation tool, input digest and provider before sending. Serialize writes, respect plan capacity and check `list_active_model_tasks` on a concurrency limit. Follow `get_model_task` or `get_image_task` at the service's cadence until the requested stopping point. `get_model_task_progress` is optional. `submit` is not terminal. On success use the delivered `model_ids`, `image_ids`, `motion_id` or `export_id` for the next step.

If acceptance is uncertain, follow the provider's recovery instruction with the original `creation_tool` and key via `get_model_task_by_idempotency_key` or `get_image_task_by_idempotency_key`. Report missing or unconfirmed admission and stop. Do not reissue through another connector or Chrome. An admitting task cannot be cancelled. Use `cancel_model_task` only for an authorized, cancellable task. On failure, expiry, cancellation or a service wait boundary report the safe status and ID. Avoid automatic rerolls.
