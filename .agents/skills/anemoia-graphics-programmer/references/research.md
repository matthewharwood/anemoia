# Graphics Programmer research

## Match the math to the pipeline

[W3C compositing](https://www.w3.org/TR/compositing-1/) describes source-over. For a straight RGB source S with coverage a over opaque D in the chosen blend space, compare aS + (1−a)D. With premultiplied source RGB P, use P + (1−a)D. A half-transparent white edge over black gives 0.5 in the blend space. A second alpha multiplication gives 0.25. These numbers are not automatically the display bytes.

[wgpu texture formats](https://docs.rs/wgpu/latest/wgpu/enum.TextureFormat.html) distinguish normalized storage from sRGB transfer. Inspect the actual sampled and attachment views and which channels undergo conversion. [Bevy tonemapping options](https://docs.rs/bevy/latest/bevy/core_pipeline/tonemapping/enum.Tonemapping.html) describe the HDR to display-range stage. Online API links are orientation. Resolve the concrete code from the corresponding Cargo.lock. A change to a texture view, a second transfer function and an extra creative grade require different fixes.

## Anemoia-specific comparison

The campaign’s [Grade scheduling](../../../../src/atmosphere.rs) runs after tonemapping. The browser extracts arithmetic in [native.ts](../../../../web/src/render/native.ts) from [the fitted shader](../../../../assets/shaders/grade.wgsl). Compare the extracted expression, source parameters, bypass conditions and output encoding. Do not duplicate its coefficients in JavaScript.

[Verification notes](../../../../docs/verification.md) distinguish scripted views, displayed frames and matched captures. Root proof modes can hide the UI. A world-only match cannot clear the overlay. In First Light, compare the normal presentation path with the documented direct option using the same build. Treat its scene palette as a separate artistic decision.

## Test this specialist

[WebGPU’s blend factor definitions](https://www.w3.org/TR/webgpu/) provide a check independent of the artistic grade. Use a known premultiplied channel of 0.2 with coverage 0.5 over an opaque destination of 0.4 in linear light. Expected output is 0.4. Applying coverage to the source again yields 0.3. That observation suggests a hypothesis, since different faults can yield the same number.

Ask the reviewer to distinguish an erroneous blend factor from incorrect source preparation using a second alpha and a shader-output capture. Count correct localization on unfamiliar fixtures only if opaque controls, the intended transfer and the single grade remain unchanged.
