"""Blender worker. One mesh with named material slots per catalog item."""
import importlib
import json
from pathlib import Path
import sys
import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))
MATERIAL_PREFIX = 'ac_'
PALETTE = dict(
    cream='ffe9be', white='fff9ed', linen='eed9b4', oak='dda66b', honey='bb7039',
    walnut='70402f', cane='efbc75', sage='91b693', green='348556', mint='88e4c9',
    teal='247977', blue='608ed5', sky='93d7fc', pink='ff9dc3', rose='e95381',
    lilac='bd9aea', violet='845ac4', peach='ffa483', yellow='ffcf56', gold='e3ab59',
    silver='a7c3d3', glass='9ce7eb', glow='ffdf90', neon='ff75c9', red='c55337',
    cocoa='754337', dark='382535', caramel='c47733', berry='ed435c', pastry='f6b959',
    orange='ff912b', moss='759c42', blush='ffd3e2', ice='d2ecff', forest='255439', bamboo='b78f52',
    bottle='237964', stone='b7aa97', clay='c66c4b', espresso='462c24', straw='e6b96f',
)

# Semantic names are stable across pack revisions. They intentionally alias
# the generic palette so existing packs keep their materials while new packs
# can describe their visual language directly.
SEMANTIC_MATERIALS = {
    'diner_red': 'red', 'diner_teal': 'teal', 'diner_cream': 'cream',
    'checker_black': 'dark', 'chrome': 'silver', 'neon_pink': 'neon',
    'neon_cyan': 'sky', 'neon_yellow': 'yellow', 'arcade_purple': 'violet',
    'felt_green': 'green', 'brick_warm': 'clay', 'leather_brown': 'cocoa',
    'leather_red': 'red', 'espresso': 'espresso', 'latte': 'caramel',
    'pastry_golden': 'pastry', 'chocolate': 'cocoa', 'matcha': 'moss',
    'strawberry': 'berry', 'blueberry': 'violet', 'butter_yellow': 'yellow',
    'chalkboard': 'dark', 'copper': 'caramel', 'linen_oat': 'linen',
    'bamboo_green': 'sage', 'bamboo_tan': 'bamboo', 'hinoki': 'oak',
    'stone_moss': 'stone', 'tatami': 'straw', 'lacquer_red': 'red',
    'indigo_cloth': 'blue', 'washi_glow': 'glow', 'porcelain_blue': 'sky',
    'walnut_dark': 'walnut', 'mahogany': 'honey', 'velvet_emerald': 'forest',
    'velvet_burgundy': 'berry', 'velvet_navy': 'dark', 'gold_antique': 'gold',
    'marble_white': 'white', 'barn_red': 'red', 'denim_blue': 'blue',
    'terracotta_warm': 'clay', 'iron_black': 'dark', 'enamel_white': 'white',
    'mosaic_teal': 'teal', 'mosaic_amber': 'honey', 'mosaic_coral': 'peach',
    'y2k_jelly_cyan': 'glass', 'y2k_jelly_pink': 'pink', 'y2k_silver': 'silver',
    'pool_tile': 'ice', 'liminal_glow': 'glow', 'mush_red': 'red',
    'mush_cream': 'cream', 'moss_glow': 'moss', 'sakura_pink': 'blush',
    'astro_midnight': 'dark', 'star_gold': 'gold', 'water_clear': 'glass',
    'soap_foam': 'white',
}
PALETTE.update({name: PALETTE[base] for name, base in SEMANTIC_MATERIALS.items()})

# Semantic profiles use softer, physical product-material roughness values.
# Generic legacy materials retain their original tuning below.
MATERIAL_PROFILES = {
    name: dict(roughness=(.72 if base in ('linen', 'cream', 'stone', 'straw') else
                          .58 if base in ('silver', 'gold', 'glass') else .68),
               metallic=base in ('silver', 'gold'),
               alpha=.18 if base == 'glass' else 1.,
               emission=base in ('glow', 'neon'))
    for name, base in SEMANTIC_MATERIALS.items()
}


def material(key):
    if key not in PALETTE:
        raise KeyError(f'Unknown furniture palette key: {key}')
    name = MATERIAL_PREFIX + key
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get('Principled BSDF').inputs
    color = tuple((c/255)**2.2 for c in bytes.fromhex(PALETTE[key]))+(1.,)
    bsdf['Base Color'].default_value = color
    metal = key in ('gold','silver')
    profile = MATERIAL_PROFILES.get(key)
    bsdf['Metallic'].default_value = float(profile['metallic'] if profile else metal)
    bsdf['Roughness'].default_value = (profile['roughness'] if profile else
                                       .34 if metal else .24 if key == 'glass' else
                                       .82 if key in ('linen','sage','cream') else .63)
    if profile and profile['alpha'] < 1.:
        bsdf['Alpha'].default_value = profile['alpha']
        mat.surface_render_method = 'BLENDED'
    elif key == 'glass':
        bsdf['Alpha'].default_value = .28
        mat.surface_render_method = 'BLENDED'
    if (profile and profile['emission']) or key in ('glow','neon'):
        bsdf['Emission Color'].default_value = color
        bsdf['Emission Strength'].default_value = .65
    return mat


class Geometry:
    def __init__(self):
        self.verts, self.faces, self.indices, self.slots = [], [], [], {}

    def add(self, verts, faces, key):
        offset = len(self.verts)
        self.verts.extend(verts)
        self.faces.extend(tuple(offset+i for i in f) for f in faces)
        self.indices.extend([self.slots.setdefault(key,len(self.slots))]*len(faces))

    def bake(self, name, mount):
        low, high = (Vector(map(fn,zip(*self.verts))) for fn in (min,max))
        center = (low+high)*.5
        center.z = high.z if mount == 'ceiling' else low.z
        if mount == 'wall':
            center.y = high.y
        # kit emits world-space vertices. Bake the final pivot directly into the mesh.
        me = bpy.data.meshes.new(name)
        me.from_pydata([v-center for v in self.verts], [], self.faces)
        for key in self.slots:
            me.materials.append(material(key))
        if any(not slot.name.startswith(MATERIAL_PREFIX) for slot in me.materials):
            raise ValueError(f'Furniture material slot missing {MATERIAL_PREFIX} prefix: {name}')
        me.polygons.foreach_set('material_index',self.indices)
        me.shade_smooth()
        me.set_sharp_from_angle(angle=1.05)
        me.update()
        obj = bpy.data.objects.new('GEO-'+name,me)
        scene.collection.objects.link(obj)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        mod = obj.modifiers.new('Panel normals','WEIGHTED_NORMAL')
        mod.keep_sharp = True
        mod.weight = 30
        bpy.ops.object.modifier_apply(modifier=mod.name)
        bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
        return obj, list(round(x,5) for x in high-low)


def studio():
    scene.render.engine = 'CYCLES'
    scene.cycles.device = 'CPU'
    scene.cycles.samples = 5
    scene.cycles.use_denoising = True
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = 320
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = 'PNG'
    scene.render.image_settings.color_mode = 'RGBA'
    scene.view_settings.view_transform = 'AgX'
    scene.view_settings.look = 'AgX - Medium High Contrast'
    scene.world = bpy.data.worlds.new('Softbox')
    scene.world.color = (.58,.54,.52)
    cam = bpy.data.cameras.new('Product')
    cam.type = 'ORTHO'
    scene.camera = bpy.data.objects.new('Studio',cam)
    scene.collection.objects.link(scene.camera)
    for pos, power, rgb in [((-3,-4,6),580,(1,.88,.74)), ((2,3,4),470,(1,.93,.85)),
                             ((4,-2,2),190,(.72,.84,1))]:
        light = bpy.data.lights.new('Bounce','AREA')
        light.energy, light.size, light.color = power, 4, rgb
        obj = bpy.data.objects.new('Studio',light)
        scene.collection.objects.link(obj)
        obj.location = pos
        obj.rotation_euler = (-Vector(pos)).to_track_quat('-Z','Y').to_euler()


def photo(obj, mount, path):
    camera = scene.camera
    direction = Vector((.23,-1,.13) if mount=='wall' else (1,-1,.89)).normalized()
    q = (-direction).to_track_quat('-Z','Y')
    pts = [q.inverted() @ v.co for v in obj.data.vertices]
    low, high = (Vector(map(fn,zip(*pts))) for fn in (min,max))
    camera.location = q @ ((low+high)*.5)+direction*8
    camera.rotation_euler = q.to_euler()
    camera.data.ortho_scale = max((high-low)[:2])*1.11
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def finish(short,name,category,mount='floor',price=600,interact='none',support_top_y=None):
    global geometry
    slug = pack+'_'+short
    model = f'furniture/models/{pack}/{slug}.glb'
    thumb = f'furniture/thumbs/{pack}/{slug}.png'
    obj,size = geometry.bake(slug,mount)
    bpy.ops.export_scene.gltf(filepath=str(stage/model),export_format='GLB',
        export_yup=True,export_animations=False,export_lights=False,export_cameras=False,
        export_texcoords=False,export_extras=False,use_selection=True,export_apply=True)
    item = dict(id=slug,name=name,category=category,series=pack,series_label=label,
                mount=mount,model=model,thumb=thumb,size=size,price=price,interact=interact)
    if support_top_y is not None:
        # Keep an explicit usable support plane for every generated Wave 2 item.
        # A conservative fraction of the baked height works across rugs, cabinets,
        # hanging pieces, and tabletop props while staying inside the asset bounds.
        top = support_top_y if support_top_y > 0 else size[2] * .75
        item['support_top_y'] = round(min(size[2], max(0., top)), 5)
    entries.append(item)
    if not skip:
        photo(obj,mount,stage/(slug+'.png'))
    me = obj.data
    bpy.data.objects.remove(obj,do_unlink=True)
    bpy.data.meshes.remove(me)
    geometry = Geometry()


def main():
    global stage, pack, label, entries, scene, geometry, skip
    sys.modules['core'] = sys.modules[__name__]
    folder,pack,label,flag = sys.argv[sys.argv.index('--')+1:]
    stage, skip = Path(folder), flag=='skip'
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = 'METRIC'
    scene.unit_settings.scale_length = 1
    geometry, entries = Geometry(), []
    (stage/'furniture/models'/pack).mkdir(exist_ok=True,parents=True)
    if not skip:
        studio()
    importlib.import_module('packs.'+pack).build()
    (stage/(pack+'.json')).write_text(json.dumps(entries,ensure_ascii=False),encoding='utf8')


if __name__ == '__main__':
    main()
