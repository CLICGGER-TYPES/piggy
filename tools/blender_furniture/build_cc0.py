"""Convert curated CC0 models to self-contained GLBs and render 3/4 thumbnails.

Run inside Blender 5.3.1:
  blender -b --factory-startup --python tools/blender_furniture/build_cc0.py -- \
      --out-root /tmp/cc0-build --report /tmp/cc0-build/report.json [--only a/b,c/d]
"""
from __future__ import annotations

import argparse
import colorsys
import json
import math
import os
import struct
import sys
import time
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cc0_manifest as manifest  # noqa: E402

THUMB_SIZE = 256
FRAME_FILL = 0.78


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    parser = argparse.ArgumentParser()
    parser.add_argument("--out-root", required=True)
    parser.add_argument("--report", required=True)
    parser.add_argument("--only", default="")
    parser.add_argument("--force", action="store_true")
    return parser.parse_args(argv)


def mesh_objects():
    return [obj for obj in bpy.data.objects if obj.type == "MESH"]


def unpack_to_mesh():
    """Detach meshes with their world transforms and drop helper empties."""
    meshes = mesh_objects()
    for obj in meshes:
        world = obj.matrix_world.copy()
        obj.parent = None
        obj.matrix_world = world
    for obj in list(bpy.data.objects):
        if obj.type != "MESH":
            bpy.data.objects.remove(obj, do_unlink=True)
    for obj in meshes:
        if obj.data.users > 1:
            obj.data = obj.data.copy()
    return meshes


def bounds_blender(meshes):
    mn = Vector((1e9, 1e9, 1e9))
    mx = Vector((-1e9, -1e9, -1e9))
    for obj in meshes:
        for vert in obj.data.vertices:
            co = vert.co
            mn.x = min(mn.x, co.x)
            mn.y = min(mn.y, co.y)
            mn.z = min(mn.z, co.z)
            mx.x = max(mx.x, co.x)
            mx.y = max(mx.y, co.y)
            mx.z = max(mx.z, co.z)
    return mn, mx


def warm_green(rgb):
    h, s, v = colorsys.rgb_to_hsv(*rgb)
    # Keep warm green hues only; leave autumn/red/purple/white colours intact.
    if not (0.22 <= h <= 0.58 and s >= 0.24 and rgb[1] >= rgb[0] * 1.12):
        return None
    return colorsys.hsv_to_rgb(0.285, min(max(s, 0.42), 0.55), min(v, 0.62))


def kenney_pastel(rgb, name=""):
    """Deepen over-bright Kenney flat colours and add a gentle warm cast."""
    h, s, v = colorsys.rgb_to_hsv(rgb[0], rgb[1], rgb[2])
    if v > 0.92:
        factor = 0.80
    elif v > 0.72:
        factor = 0.84
    elif v > 0.45:
        factor = 0.88
    else:
        factor = 0.94
    out_v = min(1.0, max(0.0, v * factor))
    lowered = name.lower()
    if s < 0.10:
        if 0.30 <= h <= 0.78:
            # Cool neutrals (metal/glass) read as soft blue-grey, not grey-green.
            out_h, out_s = 0.57, 0.14
        else:
            # Near-whites become warm cream/oat so they keep a clear silhouette.
            out_h, out_s = 0.085, 0.11
    else:
        out_h = h
        out_s = min(1.0, s * 1.16)
        if ("glass" in lowered or "metal" in lowered) and 0.25 <= h <= 0.65:
            out_h = 0.55
        if 0.10 <= h <= 0.20 and v > 0.82:
            # Pale yellow wood/lamp shades: hold a warm golden hue.
            out_h = 0.10
            out_s = min(1.0, max(out_s, 0.34))
    r, g, b = colorsys.hsv_to_rgb(out_h, out_s, out_v)
    if out_h < 0.20 or out_h > 0.85:
        r = min(1.0, r * 1.02)
        b *= 0.96
    return (r, g, b)


def tune_materials(hue_fix: bool, kenney_tune: bool = False, roughness: float = 0.75):
    for mat in bpy.data.materials:
        if not mat.use_nodes:
            continue
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        if bsdf is None:
            continue
        bsdf.inputs["Metallic"].default_value = 0.0
        bsdf.inputs["Roughness"].default_value = min(0.82, max(0.72, roughness))
        base_color = bsdf.inputs["Base Color"]
        if base_color.is_linked:
            continue
        base = base_color.default_value
        rgb = (base[0], base[1], base[2])
        if kenney_tune:
            rgb = kenney_pastel(rgb, mat.name)
            base_color.default_value = (*rgb, base[3])
        if hue_fix:
            fixed = warm_green(rgb)
            if mat.name in {"leafsGreen", "leafsDark", "grass"} and fixed is None:
                fixed = (0.28, 0.52, 0.22)
            if fixed is not None:
                base_color.default_value = (*fixed, base[3])


def downscale_images(max_side: int = 512):
    """Shrink oversized atlases and pack every image so GLBs stay self-contained."""
    for image in bpy.data.images:
        width, height = image.size[:]
        if width <= 0 or height <= 0:
            continue
        if max(width, height) > max_side:
            ratio = max_side / max(width, height)
            image.scale(
                max(1, round(width * ratio)),
                max(1, round(height * ratio)),
            )
        try:
            image.pack()
        except RuntimeError:
            pass


def verify_glb(path: Path):
    data = path.read_bytes()
    assert data[:4] == b"glTF", f"invalid GLB header: {path}"
    json_len = struct.unpack("<I", data[12:16])[0]
    doc = json.loads(data[20 : 20 + json_len])
    for buffer in doc.get("buffers", []):
        assert "uri" not in buffer, f"external buffer in {path}"
    for image in doc.get("images", []):
        assert "uri" not in image, f"external image in {path}"
    for material in doc.get("materials", []):
        pbr = material.get("pbrMetallicRoughness", {})
        metallic = pbr.get("metallicFactor", 1.0)
        roughness = pbr.get("roughnessFactor", 1.0)
        assert metallic <= 0.15, f"metallic {metallic} in {path}"
        assert 0.62 <= roughness <= 0.85, f"roughness {roughness} in {path}"


def normalize_meshes(meshes, mount: str, scale: float):
    # Uniform scale first, baked into vertex data.
    for obj in meshes:
        matrix = Matrix.Scale(scale, 4) @ obj.matrix_world
        obj.data.transform(matrix)
        obj.matrix_world = Matrix.Identity(4)
    mn, mx = bounds_blender(meshes)
    xc = (mn.x + mx.x) * 0.5
    yc = (mn.y + mx.y) * 0.5
    if mount == "wall":
        # Top-back-centre pivot: GLB y <= 0, GLB z >= 0 (Blender y <= 0).
        offset = Vector((-xc, -mx.y, -mx.z))
    elif mount == "ceiling":
        # Top-centre pivot: GLB y <= 0, X/Z centred.
        offset = Vector((-xc, -yc, -mx.z))
    else:
        # Floor/tabletop pivot: X/Z centred, bottom at y = 0.
        offset = Vector((-xc, -yc, -mn.z))
    for obj in meshes:
        obj.data.transform(Matrix.Translation(offset))
        obj.data.update()
    mn, mx = bounds_blender(meshes)
    gltf_min = [mn.x, mn.z, -mx.y]
    gltf_max = [mx.x, mx.z, -mn.y]
    return mn, mx, gltf_min, gltf_max


def export_glb(meshes, path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in meshes:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        use_selection=True,
        export_apply=False,
        export_animations=False,
        export_cameras=False,
        export_lights=False,
        export_extras=False,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_texcoords=True,
        export_normals=True,
        export_tangents=False,
        export_yup=True,
        export_draco_mesh_compression_enable=False,
    )


def setup_render_world():
    scene = bpy.context.scene
    engines = {item.identifier for item in scene.render.bl_rna.properties["engine"].enum_items}
    if "BLENDER_EEVEE_NEXT" in engines:
        scene.render.engine = "BLENDER_EEVEE_NEXT"
    elif "BLENDER_EEVEE" in engines:
        scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = THUMB_SIZE
    scene.render.resolution_y = THUMB_SIZE
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.color_depth = "8"
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"
    if scene.world is None:
        scene.world = bpy.data.worlds.new("WarmWorld")
    world = scene.world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg is None:
        bg = world.node_tree.nodes.new("ShaderNodeBackground")
    bg.inputs["Color"].default_value = (0.97, 0.90, 0.82, 1.0)
    bg.inputs["Strength"].default_value = 0.28
    scene.eevee.use_shadows = True
    scene.view_settings.exposure = -0.18


def add_sun(name, rotation_deg, energy, angle=0.55):
    data = bpy.data.lights.new(name, type="SUN")
    data.energy = energy
    data.angle = angle
    data.use_shadow = True
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    obj.rotation_euler = tuple(math.radians(v) for v in rotation_deg)
    return obj


def add_contact_shadow(mn, mx):
    """Soft warm oval under floor/tabletop items so white models read clearly."""
    width = max(mx.x - mn.x, mx.y - mn.y)
    if width <= 0.0:
        return None
    radius = width * 0.62 + 0.02
    mesh = bpy.data.meshes.new("ContactShadow")
    mesh.from_pydata(
        [(-radius, -radius, 0), (radius, -radius, 0), (radius, radius, 0), (-radius, radius, 0)],
        [],
        [(0, 1, 2, 3)],
    )
    mesh.update()
    obj = bpy.data.objects.new("ContactShadow", mesh)
    obj.location = ((mn.x + mx.x) * 0.5, (mn.y + mx.y) * 0.5, mn.z - 0.002)
    bpy.context.scene.collection.objects.link(obj)
    obj.visible_shadow = False
    mat = bpy.data.materials.new("ContactShadowMat")
    mat.use_nodes = True
    mat.surface_render_method = "BLENDED"
    nodes = mat.node_tree.nodes
    links = mat.node_tree.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    mix = nodes.new("ShaderNodeMixShader")
    transparent = nodes.new("ShaderNodeBsdfTransparent")
    emit = nodes.new("ShaderNodeEmission")
    emit.inputs["Color"].default_value = (0.11, 0.075, 0.05, 1.0)
    emit.inputs["Strength"].default_value = 1.0
    coord = nodes.new("ShaderNodeTexCoord")
    length = nodes.new("ShaderNodeVectorMath")
    length.operation = "LENGTH"
    scale = nodes.new("ShaderNodeMath")
    scale.operation = "MULTIPLY"
    scale.inputs[1].default_value = 1.0 / radius
    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.interpolation = "EASE"
    ramp.color_ramp.elements[0].position = 0.0
    ramp.color_ramp.elements[0].color = (0.36, 0.36, 0.36, 1.0)
    ramp.color_ramp.elements[1].position = 0.92
    ramp.color_ramp.elements[1].color = (0.0, 0.0, 0.0, 1.0)
    links.new(coord.outputs["Object"], length.inputs[0])
    links.new(length.outputs["Value"], scale.inputs[0])
    links.new(scale.outputs["Value"], ramp.inputs["Fac"])
    links.new(ramp.outputs["Color"], mix.inputs["Fac"])
    links.new(transparent.outputs[0], mix.inputs[1])
    links.new(emit.outputs[0], mix.inputs[2])
    links.new(mix.outputs[0], out.inputs["Surface"])
    obj.data.materials.append(mat)
    return obj


def render_thumb(meshes, mn, mx, mount, path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    setup_render_world()
    if mount in {"floor", "tabletop"}:
        add_contact_shadow(mn, mx)
    center = (mn + mx) * 0.5
    direction = Vector((0.85, -1.0, 0.72)).normalized()
    quat = direction.to_track_quat("Z", "Y")
    right = quat @ Vector((1.0, 0.0, 0.0))
    up = quat @ Vector((0.0, 1.0, 0.0))
    xs = []
    ys = []
    for obj in meshes:
        matrix = obj.matrix_world
        for vert in obj.data.vertices:
            point = (matrix @ vert.co) - center
            xs.append(point.dot(right))
            ys.append(point.dot(up))
    mid_x = (min(xs) + max(xs)) * 0.5
    mid_y = (min(ys) + max(ys)) * 0.5
    extent = max(max(xs) - min(xs), max(ys) - min(ys), 0.001)
    ortho = extent / FRAME_FILL
    target = center + right * mid_x + up * mid_y
    distance = extent * 4.0 + 3.0
    camera_data = bpy.data.cameras.new("ThumbCam")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = ortho
    camera_data.clip_start = 0.01
    camera_data.clip_end = distance + extent * 4.0 + 20.0
    camera = bpy.data.objects.new("ThumbCam", camera_data)
    bpy.context.scene.collection.objects.link(camera)
    camera.location = target + direction * distance
    camera.rotation_euler = quat.to_euler()
    bpy.context.scene.camera = camera
    add_sun("Key", (48, 0, 38), 2.25, angle=0.32)
    add_sun("Fill", (62, 0, -128), 0.42, angle=0.85)
    bpy.context.scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def resolve_source(pack, item):
    raw_root = pack.get("raw_root", manifest.RAW)
    base = Path(raw_root) / pack["dir"]
    for ext in pack.get("exts", [pack["ext"]]):
        candidate = base / (item["src"] + ext)
        if candidate.is_file():
            return candidate
    raise FileNotFoundError(base / (item["src"] + pack["ext"]))


def process_item(args, series, item):
    pack = manifest.PACKS[item["pack"]]
    src = resolve_source(pack, item)
    item_id = f"{series}_{item['slug']}"
    model_rel = f"furniture/models/{series}/{item_id}.glb"
    thumb_rel = f"furniture/thumbs/{series}/{item_id}.png"
    out_root = Path(args.out_root)
    model_path = out_root / model_rel
    thumb_path = out_root / thumb_rel
    if model_path.is_file() and thumb_path.is_file() and not args.force:
        return None

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(src))
    meshes = unpack_to_mesh()
    if not meshes:
        raise RuntimeError(f"no meshes in {src}")
    mn0, mx0 = bounds_blender(meshes)
    downscale_images(512)
    tune_materials(
        pack.get("texture_hue_fix", False),
        pack.get("material_tune", False),
        pack.get("roughness", 0.75),
    )
    raw_height = mx0.z - mn0.z
    if item.get("target_height"):
        scale = float(item["target_height"]) / max(raw_height, 0.001)
    else:
        scale = float(item["scale"] or pack["scale"])
    mn, mx, glb_min, glb_max = normalize_meshes(meshes, item["mount"], scale)
    tris = sum(len(p.vertices) - 2 for obj in meshes for p in obj.data.polygons)
    export_glb(meshes, model_path)
    verify_glb(model_path)
    render_thumb(meshes, mn, mx, item["mount"], thumb_path)
    gltf_size = [round(glb_max[i] - glb_min[i], 4) for i in range(3)]
    return {
        "id": item_id,
        "series": series,
        "pack": item["pack"],
        "source_name": item["src"],
        "name": item["name"],
        "category": item["category"],
        "mount": item["mount"],
        "interact": item["interact"],
        "support": bool(item.get("support", False)),
        "scale": round(scale, 5),
        "raw_bounds_min": [round(v, 4) for v in (mn0.x, mn0.z, -mx0.y)],
        "raw_bounds_max": [round(v, 4) for v in (mx0.x, mx0.z, -mn0.y)],
        "glb_bounds_min": [round(v, 4) for v in glb_min],
        "glb_bounds_max": [round(v, 4) for v in glb_max],
        "size": gltf_size,
        "tris": tris,
        "model": model_rel,
        "thumb": thumb_rel,
        "model_bytes": model_path.stat().st_size,
        "thumb_bytes": thumb_path.stat().st_size,
    }


def main():
    args = parse_args()
    only = {part.strip() for part in args.only.split(",") if part.strip()}
    report_path = Path(args.report)
    report_path.parent.mkdir(parents=True, exist_ok=True)
    existing = {}
    if report_path.is_file():
        for record in json.loads(report_path.read_text(encoding="utf-8")):
            existing[record["id"]] = record
    started = time.time()
    done = 0
    for series, item in manifest.all_items():
        item_id = f"{series}_{item['slug']}"
        if only and f"{series}/{item['slug']}" not in only and item_id not in only:
            continue
        record = process_item(args, series, item)
        if record is None:
            continue
        existing[record["id"]] = record
        done += 1
        print(
            f"[{done}] {record['id']} size={record['size']} bytes={record['model_bytes']} "
            f"elapsed={time.time() - started:.1f}s",
            flush=True,
        )
        report_path.write_text(
            json.dumps(list(existing.values()), ensure_ascii=False, indent=1),
            encoding="utf-8",
        )
    report_path.write_text(
        json.dumps(list(existing.values()), ensure_ascii=False, indent=1),
        encoding="utf-8",
    )
    print(f"BUILD DONE {done} items in {time.time() - started:.1f}s", flush=True)


if __name__ == "__main__":
    main()
