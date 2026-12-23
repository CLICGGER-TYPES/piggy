"""Regenerate the PNG files listed in the official wardrobe manifest."""
import json
from pathlib import Path
from PIL import Image
from accessories import back, outfit, prop, render, path, line, star
from portrait import head, face
from flavors import PALETTES, tinted_base
from classics import CLASSICS

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'assets/wardrobe'
SRC = ROOT / 'apps/piggy-gpui/assets/pigs/base/piglet'
PEACH = (252, 205, 172)
COLORS = {
    'peach': PEACH, 'mint': (175, 223, 202), 'butter': (255, 225, 155),
    'strawberry': (255, 177, 189), 'lavender': (209, 186, 235),
    'cow': (255, 239, 212), 'tabby': (252, 198, 134), 'starry': (161, 194, 230),
}
DRAW = {'Back': back, 'Outfit': outfit, 'Face': face, 'Head': head, 'Prop': prop}


def skin_weight(r, g, b):
    # Match the original peach component even through anti-aliased edges.
    if r < 190:
        return max(0, (r-55)/197)
    if g < 167 and r > 225:
        return 0.
    return max(0, min(1, (g-155)/50, (r-55)/197))


def pattern(key):
    if key == 'cow':
        return path('M124 26C141 63 165 39 171 63C173 85 209 91 206 45L172 26Z'
                    'M166 116C154 91 188 92 199 106C235 112 220 150 199 152Q172 151 166 116'
                    'M56 55Q89 36 103 47C127 58 101 89 76 83C60 79 77 62 56 55'
                    'M90 173C106 162 130 172 121 185Q110 189 111 203Q89 220 81 203Q73 181 90 173', '#ab8169')
    if key == 'tabby':
        return ''.join(path(f'M{x} {y}q11 84 26 0Z', '#e09a57') for x,y in [(120,27),(148,28),(176,34)]) + path(
            'M63 57Q76 99 81 57M81 53Q90 92 99 51M237 75Q163 92 234 96M236 104Q162 119 231 123', '#e39a54')
    if key == 'starry':
        return ''.join(star(x,y,r,'#fff2c0',n=4) for x,y,r in
                       [(72,73,8),(94,84,5),(173,64,10),(203,105,14),(161,138,7)])
    return ''


def base(key, closed):
    idle = Image.open(SRC/'idle.png').convert('RGBA')
    source = idle.copy()
    if closed:
        shut = Image.open(SRC/'blink.png').convert('RGBA')
        for area in [(38,99,63,125), (91,109,119,132)]:
            patch = shut.crop(area)
            # Preserve the ear, remove the bright fringe of the original open pupil.
            for py in range(patch.height):
                for px in range(patch.width):
                    point = (px + area[0], py + area[1])
                    color = patch.getpixel((px,py))
                    if color[0] > 238 and color[1] > 190:
                        color = (*PEACH, 255)
                    elif color[0] - color[1] > 80:
                        color = idle.getpixel(point)
                    source.putpixel(point, color)
        # The legacy closed pose still has one row of the open pupil at y=132.
        source.paste((*PEACH,255), (96,131,115,133))
    if key in PALETTES:
        source.putalpha(idle.getchannel('A'))
        return tinted_base(source, key, closed)
    if key == 'peach':
        source.putalpha(idle.getchannel('A'))
        return source
    marks = pattern(key)
    if marks:
        marks = render(marks, key)
    pixels = source.load()
    for y in range(256):
        for x in range(256):
            r,g,b,a = pixels[x,y]
            if not a:
                continue
            weight = skin_weight(r,g,b)
            shade = COLORS[key]
            if marks:
                mr,mg,mb,alpha = marks.getpixel((x,y))
                shade = tuple(c+(p-c)*alpha/255 for c,p in zip(shade,(mr,mg,mb)))
            pixels[x,y] = tuple(max(0,min(255,round(v+(c-old)*weight)))
                                for v,c,old in zip((r,g,b),shade,PEACH)) + (a,)
    source.putalpha(idle.getchannel('A'))
    return source


def main():
    manifest = json.loads((OUT/'manifest.json').read_text(encoding='utf-8'))
    for part in manifest['parts']:
        slot, key = part['slot'], part['id']
        if slot == 'Base':
            base(key, True).save(OUT/part['blink_asset'], optimize=True)
            image = base(key, False)
        else:
            drawing = CLASSICS[key]() if key in CLASSICS else DRAW[slot](key)
            image = render(drawing, key)
        image.save(OUT/part['asset'], optimize=True)


if __name__ == '__main__':
    main()
