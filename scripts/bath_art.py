"""Draw the desktop bath sprites. Run with Python 3, Pillow and rsvg-convert.

The two tub layers share a 500-unit design grid. The curtain has its own
415 x 300 grid with its top-left corner at (42.5, 52.5) in the closed pose.
"""
from io import BytesIO
from pathlib import Path
import subprocess

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / 'apps/piggy-gpui/assets/pigs/scene'


def gradient(name, *colors, direction='x2="0" y2="100%"'):
    stops = ''.join(f'<stop offset="{i/(len(colors)-1)}" stop-color="{c}"/>'
                    for i, c in enumerate(colors))
    return f'<linearGradient id="{name}" {direction}>{stops}</linearGradient>'


DEFS = ''.join((
    gradient('china', '#fffef6', '#fff6e5', '#dfeef5', '#b7dced'),
    gradient('lip', '#fffffb', '#fff7ee', '#e4edfa'),
    gradient('porcelain', '#a8cce6', '#eaf5f1', '#fff9e5'),
    gradient('water', '#92d9f8', '#60bcf2', '#4baee6'),
    gradient('brass', '#ffedb2', '#ffd381', '#e79f55'),
    gradient('aqua', '#b7ebff', '#85c4e6', '#6499c3'),
    gradient('foam', '#fff', '#f7fdff', '#c7ebff'),
    gradient('duck', '#ffed8e', '#ffd064', '#ffb45d'),
    gradient('sky', '#c0f9ff', '#6ccfff', '#388cef'),
    gradient('sun', '#ffef7b', '#ffc432', '#ff922e'),
    gradient('linen', '#fff8d7', '#ffe6a1', '#ffcb79'),
    gradient('cloth', '#fffcf3', '#fff8ed', '#e7e8f1'),
    gradient('fold', '#c5c8dd', '#f7f4f4', '#fefcf4', '#d8d7e3',
             direction='x2="100%" y2="0"'),
))


def save(name, canvas, pixels, content):
    w, h = canvas
    doc = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}">
      <defs>{DEFS}</defs>
      <g stroke-linecap="round" stroke-linejoin="round">{content}</g>
    </svg>'''
    raw = subprocess.check_output(
        ['rsvg-convert', '-w', str(pixels[0] * 4), '-h', str(pixels[1] * 4)],
        input=doc.encode())
    with Image.open(BytesIO(raw)) as src:
        image = src.convert('RGBA').resize(pixels, Image.Resampling.LANCZOS)
    x, y, r, b = image.getbbox()
    assert min(x, y, pixels[0] - r, pixels[1] - b) >= 2
    image.save(OUT / f'bath-{name}.png', optimize=True)


def tub():
    back = '''
    <ellipse cx="250" cy="470" rx="227" ry="20" fill="#745f7e" opacity=".13"/>
    <ellipse cx="250" cy="469" rx="190" ry="13" fill="#786789" opacity=".15"/>
    <path d="M62 303 V77 C62 13 132 11 132 76 V84"
          stroke="#6c9bc2" stroke-width="18" fill="none"/>
    <path d="M60 302 V76 C60 13 130 11 130 76 V84"
          stroke="#9ad5ee" stroke-width="14" fill="none"/>
    <path d="M55 284 V72 Q55 32 86 25" stroke="#e2faff" stroke-width="4" fill="none"/>
    <path d="M438 300 V77" stroke="#81b5d5" stroke-width="13"/>
    <path d="M435 262 V93" stroke="#ccefff" stroke-width="4"/>
    <rect x="43" y="68" width="414" height="14" rx="7" fill="url(#brass)"/>
    <path d="M54 72 H444" stroke="#fff6c9" stroke-width="4"/>
    <circle cx="47" cy="75" r="12" fill="url(#brass)"/>
    <circle cx="453" cy="75" r="12" fill="url(#brass)"/>
    '''
    head = '''
    <g transform="translate(110 115) rotate(-27)">
        <rect x="-9" y="-44" width="18" height="22" rx="7" fill="url(#brass)"/>
        <path d="M-43 1 C-39 -43 36 -43 43 1Z" fill="url(#aqua)"/>
        <path d="M-29 -13 Q-21 -23 -10 -23" stroke="#e3fbff" stroke-width="6" fill="none"/>
        <rect x="-50" y="-6" width="100" height="19" rx="9" fill="url(#brass)"/>
        <ellipse cy="9" rx="43" ry="9" fill="#6b94b8"/>
        <path d="M-29 9 H29" stroke="#e4f8ff" stroke-dasharray="1 13" stroke-width="6"/>
    </g>
    '''
    back += head + '''
    <path d="M24 315 Q26 251 250 251 T476 315 V343 H24Z" fill="url(#lip)"/>
    <ellipse cx="250" cy="313" rx="212" ry="47" fill="url(#porcelain)"/>
    <ellipse cx="250" cy="322" rx="208" ry="35" fill="url(#water)"/>
    <path d="M63 316 Q95 298 145 302 M342 300 Q399 300 421 311"
          stroke="#ddfaff" stroke-width="7" fill="none"/>
    '''
    front = ''
    for x, side in [(109, 1), (391, -1)]:
        front += f'''
        <g transform="translate({x} 446) scale({side} 1)">
            <path d="M-13 -23 C-14 0 -48 23 -22 32 Q3 43 22 -6Z" fill="url(#brass)"/>
            <path d="M-22 19 L-17 11" stroke="#fff3bf" stroke-width="7"/>
        </g>'''
    front += '''
    <path d="M31 331 Q48 442 120 450 Q250 466 380 450 Q452 442 469 331Z"
          fill="url(#china)" stroke="#a8cfe5" stroke-width="4"/>
    <path d="M38 347 Q238 385 462 347 L466 332 H35Z" fill="#bbd9ec" opacity=".7"/>
    <path d="M74 371 Q79 389 94 401 M110 410 L114 412"
          stroke="white" stroke-width="11" fill="none"/>
    <path d="M32 307 Q250 338 468 307 C494 305 494 342 469 345
             Q250 378 31 345 C6 342 6 305 32 307Z"
          fill="url(#lip)" stroke="#abd4ea" stroke-width="4"/>
    <path d="M54 319 Q180 339 321 332" stroke="white" stroke-width="8" fill="none"/>
    <path d="M250 427 C183 385 236 361 250 389 C264 361 317 385 250 427Z"
          fill="#ffadac"/>
    <path d="M231 394 Q232 388 238 388" stroke="#ffe7d9" stroke-width="6" fill="none"/>
    '''
    for x, y, radius in [(38, 309, 13), (65, 303, 24), (95, 310, 17), (116, 317, 12),
                         (75, 324, 13), (354, 317, 13), (380, 312, 19), (412, 299, 29),
                         (446, 307, 19), (463, 317, 12), (426, 325, 17), (402, 327, 11)]:
        front += f'''
        <g transform="translate({x} {y}) scale({radius/20})">
            <circle r="20" fill="url(#foam)" stroke="#b3e0f7" stroke-width="1.5"/>
            <path d="M-13 -3 Q-12 -11 -5 -12" stroke="white" stroke-width="5" fill="none"/>
        </g>'''
    save('tub-back', (500, 500), (512, 512), back)
    # Repeat the nozzle in front while the shower curtain is drawn.
    save('shower', (500, 500), (512, 512), head)
    save('tub-front', (500, 500), (512, 512), front)


def curtain():
    fabric = '''
    <path d="M21 39 H394 Q403 39 403 52 L409 265
             Q410 281 393 280 H22 Q5 281 6 265 L12 52 Q12 39 21 39Z"
          fill="url(#cloth)"/>
    '''
    rings = ''
    for i in range(6):
        x = 45 + 65 * i
        fabric += f'''
        <g transform="translate({x} 0)">
            <path d="M-32 40 H32 L33 277 Q0 300 -33 277Z" fill="url(#fold)"/>
            <path d="M-20 41 L-24 282" stroke="#a9d9ed" stroke-width="8"/>
            <path d="M-10 42 L-12 286" stroke="#fac8bf" stroke-width="4"/>
            <path d="M-30 254 Q0 270 30 254" fill="none" stroke="white" stroke-width="7"/>
        </g>'''
        rings += f'''
        <g transform="translate({x} 0)">
            <circle cy="50" r="8" fill="#bd998a"/>
            <path d="M0 50 C-17 42 -16 11 0 11 C13 11 14 26 11 32"
                  fill="none" stroke="#dc9355" stroke-width="9"/>
            <path d="M0 48 C-15 41 -15 11 0 11 C13 11 14 26 11 32"
                  fill="none" stroke="#ffe4a5" stroke-width="6"/>
        </g>'''
    duck = '''
    <g transform="translate(207 164)">
        <path d="M24 -6 Q43 3 57 -10 Q65 44 1 44 Q-43 44 -46 14
                 Q-47 3 -36 -4 C-71 -68 34 -77 17 -9Z"
              fill="url(#duck)" stroke="#fff9ef" stroke-width="8"/>
        <path d="M-44 -28 Q-74 -25 -47 -12 Q-31 -11 -34 -28Z" fill="#ff9666"/>
        <ellipse cx="-23" cy="-32" rx="5" ry="6" fill="#815444"/>
        <ellipse cx="-10" cy="-18" rx="10" ry="6" fill="#ffab8a"/>
        <path d="M-11 21 Q-19 5 0 6 Q22 12 33 5 Q17 39 -11 21Z" fill="#fff097"/>
    </g>'''
    save('curtain', (415, 300), (448, 324),
         f'<g opacity=".91">{fabric}</g>' + rings + duck)


def towel():
    cloth = '''
    <g transform="rotate(-5 160 100)">
        <path d="M43 36 Q120 8 266 35 C313 40 303 90 296 117
                 Q311 168 261 175 Q164 187 46 167 Q10 157 19 121Z"
              fill="url(#linen)" stroke="#e6aa66" stroke-width="5"/>
        <path d="M42 145 Q173 167 269 150" fill="none" stroke="#fff1c0" stroke-width="12"/>
        <path d="M22 53 Q35 24 65 29 Q163 16 265 29 Q298 31 299 59
                 L291 109 Q290 139 263 139 Q174 151 39 132 Q8 129 13 98Z"
              fill="url(#linen)" stroke="#f2b467" stroke-width="5"/>
        <path d="M43 43 Q100 33 174 37 M195 37 L202 37"
              fill="none" stroke="#fffcf0" stroke-width="9"/>
        <path d="M74 30 L57 133 M267 33 L252 139" stroke="#ffada1" stroke-width="17"/>
        <path d="M90 28 L74 135 M251 31 L236 140" stroke="#fffaf0" stroke-width="6"/>
        <path d="M28 114 Q145 138 277 122" fill="none"
              stroke="#fffae4" stroke-width="4" stroke-dasharray="7 11"/>
        <ellipse cx="163" cy="84" rx="34" ry="24" fill="#ffaaa0" stroke="#fff6d7" stroke-width="6"/>
        <path d="M151 81 V88 M175 81 V88" stroke="#c67365" stroke-width="10"/>
    </g>'''
    save('towel', (320, 200), (320, 200), cloth)


def particles():
    drop = '''
    <path d="M64 9 C57 24 24 63 24 82 A40 38 0 0 0 104 82 C104 63 71 24 64 9Z"
          fill="url(#sky)" stroke="#399af0" stroke-width="5"/>
    <path d="M42 80 Q42 71 53 58" fill="none" stroke="white" stroke-width="11"/>
    <circle cx="47" cy="94" r="5" fill="#b2edff"/>
    '''
    bubble = '''
    <circle cx="64" cy="64" r="54" fill="url(#sky)" fill-opacity=".32"
            stroke="#77cfff" stroke-width="8"/>
    <circle cx="64" cy="64" r="48" fill="none" stroke="#ddfaff" stroke-width="5"/>
    <path d="M27 57 Q29 37 49 30" stroke="white" stroke-width="13" fill="none"/>
    <circle cx="68" cy="28" r="6" fill="white"/>
    <path d="M75 101 Q88 97 95 86" fill="none" stroke="#ffdbed" stroke-width="8"/>
    '''
    sparkle = '''
    <path d="M60 10 Q64 1 68 10 C77 47 81 51 117 60 Q126 64 117 68
             C81 77 77 81 68 118 Q64 127 60 118 C51 81 47 77 11 68 Q2 64 11 60
             C47 51 51 47 60 10Z" fill="url(#sun)" stroke="#ffa522" stroke-width="4"/>
    <path d="M64 28 Q69 59 98 64 Q69 69 64 100 Q59 69 30 64 Q59 59 64 28Z" fill="#fffac4"/>
    '''
    for name, svg in [('drop', drop), ('bubble', bubble), ('sparkle', sparkle)]:
        save(name, (128, 128), (128, 128), f'<g transform="translate(3.2 3.2) scale(.95)">{svg}</g>')


if __name__ == '__main__':
    tub()
    curtain()
    towel()
    particles()
