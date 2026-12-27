"""Non-destructive material graph shared by the sculpt table and rehearsal."""


def bow(mesh, mint):
    mat = mesh.data.materials[0].copy()
    mat.name = "Sea-glass silk" if mint else "Tea-rose silk"
    mesh.data.materials[0] = mat
    graph = mat.node_tree
    shader = next(n for n in graph.nodes if n.type == "BSDF_PRINCIPLED")
    source = shader.inputs["Base Color"].links[0].from_socket

    def node(kind, x, y, label):
        n = graph.nodes.new(kind)
        n.location = (shader.location.x + x, shader.location.y + y)
        n.label = label
        return n

    separate = node("ShaderNodeSeparateColor", -930, 520, "Threads")
    graph.links.new(source, separate.inputs[0])
    ratio = node("ShaderNodeMath", -722, 550, "Silk or gilt")
    ratio.operation = "DIVIDE"
    graph.links.new(separate.outputs[2], ratio.inputs[0])
    graph.links.new(separate.outputs[1], ratio.inputs[1])
    curve = node("ShaderNodeMapRange", -508, 557, "Edge of the weave")
    curve.interpolation_type = "SMOOTHSTEP"
    curve.inputs["From Min"].default_value = 0.387
    curve.inputs["From Max"].default_value = 0.817
    graph.links.new(ratio.outputs[0], curve.inputs["Value"])
    dye = node("ShaderNodeMixRGB", -505, 242, "Silk")
    dye.blend_type = "MULTIPLY"
    dye.inputs[0].default_value = 1.0
    dye.inputs[2].default_value = (0.274, 1.0, 0.687, 1.0) if mint else (1.16, 0.287, 0.331, 1.0)
    graph.links.new(separate.outputs[0], dye.inputs[1])
    mix = node("ShaderNodeMixRGB", -264, 425, "Retain the gold band")
    graph.links.new(curve.outputs[0], mix.inputs[0])
    graph.links.new(source, mix.inputs[1])
    graph.links.new(dye.outputs[0], mix.inputs[2])
    graph.links.new(mix.outputs[0], shader.inputs["Base Color"])
    return mat
