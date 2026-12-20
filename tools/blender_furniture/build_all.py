"""Build and validate furniture in staging before publishing to Bevy assets."""
import argparse
import ast
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import importlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
ASSETS = REPO/'apps/piggy-scene/assets'
OUTPUT = REPO.parent/'output/furniture-qa/wave2'
STAGING = REPO/'.work/wave2/staging'
PACK_DIR = HERE/'packs'


def discover_packs():
    """Discover pack modules and their optional SERIES_LABEL declaration."""
    if str(HERE) not in sys.path:
        sys.path.insert(0, str(HERE))
    packs = {}
    for source in sorted(PACK_DIR.glob('*.py')):
        if source.stem.startswith('_') or source.stem.endswith(('_common', '_gifts', '_motifs')):
            continue
        label = source.stem.replace('_', ' ').title()
        try:
            module = importlib.import_module(f'packs.{source.stem}')
            if not callable(getattr(module, 'build', None)):
                continue
            value = getattr(module, 'SERIES_LABEL', None)
            if isinstance(value, str) and value:
                label = value
            packs[source.stem] = label
            continue
        except (ImportError, ModuleNotFoundError, AttributeError):
            # Plain Python environments do not have Blender's bpy module.
            # AST fallback still discovers the same source registry there.
            pass
        try:
            tree = ast.parse(source.read_text(encoding='utf8'))
            for node in tree.body:
                if isinstance(node, ast.Assign) and any(
                        isinstance(target, ast.Name) and target.id == 'SERIES_LABEL'
                        for target in node.targets):
                    value = ast.literal_eval(node.value)
                    if isinstance(value, str) and value:
                        label = value
        except (OSError, SyntaxError, ValueError):
            pass
        packs[source.stem] = label
    return packs


PACKS = discover_packs()
KNOWN_PACKS = PACKS
MOUNTS = dict(floor=22, tabletop=18, wall=7, ceiling=3)


def dump(path, value):
    path.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n',encoding='utf8',newline='\n')


def measure(path):
    data = path.read_bytes()
    magic,version,length,n,kind = struct.unpack_from('<4sIII4s',data)
    if (magic,version,length,kind) != (b'glTF',2,len(data),b'JSON'):
        raise ValueError(path)
    doc = json.loads(data[20:20+n])
    if any(not m['name'].startswith('ac_') for m in doc['materials']):
        raise ValueError(f'Unexpected material in {path}')
    parts = doc['meshes'][0]['primitives']
    positions = [doc['accessors'][p['attributes']['POSITION']] for p in parts]
    bounds = [[fn(a[key][i] for a in positions) for i in (0,2,1)]
              for key,fn in [('min',min),('max',max)]]
    return dict(vertices=sum(a['count'] for a in positions),
                triangles=sum(doc['accessors'][p['indices']]['count']//3 for p in parts),
                bounds=bounds,bytes=len(data))


def validate(root, items):
    errors, stats = [], {}
    for item in items:
        slug = item['id']
        if slug in stats:
            raise ValueError('Duplicate id '+slug)
        s = stats[slug] = measure(root/item['model'])
        low,high = s['bounds']
        mount = item['mount']
        if not (200 <= s['triangles'] <= 3000 and s['bytes'] <= 150000):
            errors.append((slug,s['triangles'],s['bytes']))
        if not all(.005 < d < 6 and abs(d-(b-a))<.0001
                   for d,a,b in zip(item['size'],low,high)):
            errors.append((slug,'dimensions'))
        if abs((high if mount=='ceiling' else low)[2])>.0001 or (
                mount=='wall' and abs(low[1])>.0001):
            errors.append((slug,'pivot'))
        if not 0 <= item.get('support_top_y',0) <= item['size'][2]+.001:
            errors.append((slug,'table height'))
        with Image.open(root/item['thumb']) as im:
            bbox = im.getbbox()
            if im.size!=(128,128) or not bbox or min(bbox[:2])<1 or max(bbox[2:])>=128 or (
                    im.convert('L').getextrema()[1]<60):
                errors.append((slug,'thumbnail'))
    if errors:
        raise ValueError(errors)
    return stats


def contact(stage,pack,items):
    font = os.environ.get('FURNITURE_FONT','/usr/share/fonts/noto-cjk/NotoSansCJK-Medium.ttc')
    def face(size):
        return ImageFont.truetype(font if Path(font).exists() else str(ASSETS/'NotoSansSC-subset.ttf'),
                                  size,index=2 if font.endswith('ttc') and Path(font).exists() else 0)
    wood = pack=='nordic_rattan'
    bg,ink,muted = (('#f3e9d9','#443227','#97623a') if wood else
                    ('#f1eaf9','#473552','#965185'))
    sheet = Image.new('RGB',(3380,2080),bg)
    pen = ImageDraw.Draw(sheet)
    pen.text((42,24),PACKS[pack],ink,face(56))
    pen.text((3340,58),f'DESKTOP PIGGY    /    {pack.upper().replace("_"," ")}    +    50',
             muted,face(30),anchor='rm')
    for i,item in enumerate(items):
        x,y = 36+i%10*332,130+i//10*386
        pen.rounded_rectangle((x,y,x+318,y+370),radius=22,fill='#fffdf9')
        with Image.open(stage/(item['id']+'.png')) as picture:
            sheet.paste(picture,(x,y+3),picture)
        pen.text((x+14,y+6),f'{i+1:02}',muted,face(20))
        name = item['name']
        pen.text((x+159,y+338),name,ink,face(min(24,298//len(name))),anchor='mm')
    sheet.save(stage/f'contact_{pack}.png')


def build(stage,pack,skip):
    log = stage.parent/(pack+'.log')
    env = {k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')}
    env['TMPDIR'] = str(stage)
    cmd = [os.environ.get('BLENDER','blender'),'-b','-t','6','--factory-startup',
           '--python-exit-code','1','-P',str(HERE/'core.py'),'--',str(stage),
           pack,PACKS[pack],'skip' if skip else 'render']
    with log.open('w') as f:
        if subprocess.run(cmd,env=env,stdout=f,stderr=subprocess.STDOUT).returncode:
            raise RuntimeError(log.read_text()[-1500:])
    items = json.loads((stage/(pack+'.json')).read_text(encoding='utf8'))
    if Counter(i['mount'] for i in items)!=MOUNTS:
        raise ValueError('Wrong mount counts in '+pack)
    (stage/'furniture/thumbs'/pack).mkdir(parents=True,exist_ok=True)
    for item in items:
        if skip:
            shutil.copyfile(ASSETS/item['thumb'],stage/item['thumb'])
        else:
            with Image.open(stage/(item['id']+'.png')) as im:
                im.resize((128,128),Image.Resampling.LANCZOS).save(stage/item['thumb'])
    if not skip:
        contact(stage,pack,items)
    return items


def _build_one(root, pack, skip):
    """Build one pack in an isolated directory, safe to run concurrently."""
    stage = root / pack
    stage.mkdir(parents=True, exist_ok=True)
    return pack, stage, build(stage, pack, skip)


def _build_packs(root, packs, skip, jobs):
    if len(packs) == 1 or jobs == 1:
        return [_build_one(root, pack, skip) for pack in packs]
    with ThreadPoolExecutor(max_workers=min(jobs, len(packs))) as pool:
        futures = [pool.submit(_build_one, root, pack, skip) for pack in packs]
        # Preserve the requested pack order even though Blender workers finish
        # at different times. This also keeps catalog and contact-sheet output
        # deterministic.
        built = [future.result() for future in futures]
    return sorted(built, key=lambda result: packs.index(result[0]))


def _reset_stage(stage):
    """Remove only files from a staging directory, preserving shared work roots."""
    if not stage.exists():
        return
    for path in sorted(stage.rglob('*'), key=lambda path: len(path.parts), reverse=True):
        if path.is_file() or path.is_symlink():
            path.unlink()
        elif path.is_dir():
            path.rmdir()
    stage.rmdir()


def _read_stages(root, packs):
    """Load completed pack staging directories for --merge-only."""
    result = []
    for pack in packs:
        stage = root / pack
        metadata = root / 'meta' / (pack + '.json')
        shipped_metadata = ASSETS / 'furniture' / 'meta' / (pack + '.json')
        legacy_metadata = stage / (pack + '.json')
        if metadata.is_file():
            payload = json.loads(metadata.read_text(encoding='utf8'))
            items = payload.get('items', payload) if isinstance(payload, dict) else payload
        elif shipped_metadata.is_file():
            payload = json.loads(shipped_metadata.read_text(encoding='utf8'))
            items = payload.get('items', payload) if isinstance(payload, dict) else payload
            # A published no-merge pack is already complete in ASSETS. This
            # fallback lets merge-only rebuild catalog metadata without a
            # temporary staging copy.
            stage = ASSETS
        elif legacy_metadata.is_file():
            items = json.loads(legacy_metadata.read_text(encoding='utf8'))
        else:
            raise FileNotFoundError(f'Missing staged metadata: {metadata}')
        if not isinstance(items, list) or not items:
            raise ValueError(f'Empty staged metadata: {metadata}')
        result.append((pack, stage, items))
    return result


def _publish_without_catalog(root, stages):
    """Publish validated models, thumbnails, contact sheets, and pack meta."""
    meta_root = ASSETS / 'furniture' / 'meta'
    meta_root.mkdir(parents=True, exist_ok=True)
    for pack, stage, pack_items in stages:
        stats = validate(stage, pack_items)
        for item in pack_items:
            for key in ('model', 'thumb'):
                source = stage / item[key]
                dest = ASSETS / item[key]
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(source, dest)
        for path in stage.glob('contact_*.png'):
            shutil.copy2(path, OUTPUT / path.name)
        dump(meta_root / (pack + '.json'), {'pack': pack, 'items': pack_items, 'stats': stats})


def _merge(stages, retained, catalog, stats_path=None):
    """Validate and publish completed staging directories atomically enough for assets."""
    items = [item for _, _, pack_items in stages for item in pack_items]
    stats = {}
    for _, stage, pack_items in stages:
        stats.update(validate(stage, pack_items))
    entries = sorted(items + retained, key=lambda item: (item['series'], item['id']))
    if len({item['id'] for item in entries}) != len(entries):
        raise ValueError('Duplicate ids across series')
    stats.update(validate(ASSETS, retained))
    for _, stage, pack_items in stages:
        for item in pack_items:
            for key in ('model', 'thumb'):
                source = stage / item[key]
                if not source.is_file():
                    raise FileNotFoundError(f'Missing staged asset: {source}')
                dest = ASSETS / item[key]
                dest.parent.mkdir(parents=True, exist_ok=True)
                if source.resolve() != dest.resolve():
                    source.replace(dest)
    catalog.parent.mkdir(parents=True, exist_ok=True)
    dump(catalog, entries)
    if stats_path is not None:
        stats_path.parent.mkdir(parents=True, exist_ok=True)
        dump(stats_path, stats)
    for _, stage, _ in stages:
        for path in stage.glob('contact_*.png'):
            path.replace(OUTPUT / path.name)
    for key in ('bytes', 'triangles'):
        values = [stat[key] for stat in stats.values()]
        if values:
            print(f'{len(values)} models, {key}  min {min(values)}  mean {sum(values)/len(values):.1f}'
                  f'  max {max(values)}  total {sum(values)}')
    return entries, stats


def _metadata_only(catalog, stats_path):
    """Revalidate the checked-in catalog and refresh QA metadata only."""
    if not catalog.is_file():
        raise FileNotFoundError(catalog)
    entries = json.loads(catalog.read_text(encoding='utf8'))
    stats = validate(ASSETS, entries)
    dump(catalog, sorted(entries, key=lambda item: (item['series'], item['id'])))
    dump(stats_path, stats)
    return entries, stats


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--packs',default=','.join(PACKS))
    parser.add_argument('--pack', help='Build one pack, equivalent to --packs with one value')
    parser.add_argument('--skip-thumbs',action='store_true',help='Reuse existing thumbnails')
    parser.add_argument('--jobs',type=int,default=max(1, min(len(PACKS), os.cpu_count() or 1)),
                        help='Maximum concurrent Blender workers')
    parser.add_argument('--no-merge',action='store_true',
                        help='Build and validate staging only, without changing shipped assets')
    parser.add_argument('--merge-only',action='store_true',
                        help='Publish previously staged packs without invoking Blender')
    parser.add_argument('--meta',action='store_true',
                        help='Revalidate assets and refresh catalog QA metadata only')
    parser.add_argument('--stage-root',type=Path,default=STAGING,
                        help='Persistent staging root used by --no-merge and --merge-only')
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error('--jobs must be at least 1')
    if args.pack and args.packs != ','.join(PACKS):
        parser.error('use either --pack or --packs, not both')
    packs = list(dict.fromkeys((args.pack or args.packs).split(',')))
    unknown = [pack for pack in packs if pack not in KNOWN_PACKS]
    if unknown:
        parser.error('unknown pack(s): ' + ','.join(unknown))
    if args.meta and (args.merge_only or args.no_merge or args.pack):
        parser.error('--meta cannot be combined with --pack, --no-merge, or --merge-only')
    if args.merge_only and args.no_merge:
        parser.error('--merge-only cannot be combined with --no-merge')
    work = REPO/'.work/wave2'
    work.mkdir(parents=True,exist_ok=True)
    OUTPUT.mkdir(parents=True,exist_ok=True)
    catalog = ASSETS/'furniture/catalog.json'
    old = json.loads(catalog.read_text(encoding='utf8')) if catalog.exists() else []
    if args.meta:
        _metadata_only(catalog, OUTPUT/'model_stats.json')
        return
    retained = [i for i in old if i['series'] not in packs]
    if args.merge_only:
        stages = _read_stages(args.stage_root, packs)
        _merge(stages, retained, catalog, OUTPUT/'model_stats.json')
        return
    # A persistent staging root makes --no-merge useful for later inspection
    # or an explicit --merge-only publication. Start each selected pack from a
    # clean directory while leaving unrelated work products untouched.
    if args.no_merge:
        root = args.stage_root
        root.mkdir(parents=True, exist_ok=True)
        for pack in packs:
            stage = root / pack
            if stage.exists():
                _reset_stage(stage)
        stages = _build_packs(root, packs, args.skip_thumbs, args.jobs)
        for _, stage, pack_items in stages:
            validate(stage, pack_items)
        _publish_without_catalog(root, stages)
        print(f'{len(stages)} pack(s) staged at {root}')
        return
    with tempfile.TemporaryDirectory(dir=work) as directory:
        stages = _build_packs(Path(directory), packs, args.skip_thumbs, args.jobs)
        _merge(stages, retained, catalog, OUTPUT/'model_stats.json')


if __name__=='__main__':
    main()
