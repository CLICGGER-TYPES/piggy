"""Redraw the five desktop play sprites with Python 3, rsvg-convert and Pillow."""

from io import BytesIO
from pathlib import Path
import subprocess

from PIL import Image


OUT = Path(__file__).resolve().parents[1] / 'apps/piggy-gpui/assets/pigs/scene'


def gradient(name, *colors):
    stops = ''.join(f'<stop offset="{i/(len(colors)-1)}" stop-color="{color}"/>'
                    for i, color in enumerate(colors))
    return f'<linearGradient id="{name}" x2="18%" y2="100%">{stops}</linearGradient>'


DEFS = ''.join((
    gradient('berry', '#ffceda', '#ff829a', '#ff496f'),
    gradient('lemon', '#fffdd0', '#ffeb65', '#ffb62c'),
    gradient('water', '#e2ffff', '#80e4ff', '#39acff'),
    gradient('peach', '#ffc15d', '#ff8875', '#ff74a6'),
))


def save(name, pixels, content):
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
      <defs>{DEFS}</defs>
      <g stroke-linecap="round" stroke-linejoin="round">{content}</g>
    </svg>'''
    raw = subprocess.check_output(
        ['rsvg-convert', '-w', str(4 * pixels), '-h', str(4 * pixels)],
        input=svg.encode())
    with Image.open(BytesIO(raw)) as src:
        image = src.convert('RGBA').resize((pixels, pixels), Image.Resampling.LANCZOS)
    x, y, r, b = image.getbbox()
    assert min(x, y, pixels - r, pixels - b) >= 4, name
    image.save(OUT / f'play-{name}.png', optimize=True)


def impact():
    # The open center keeps both noses visible at the moment of contact.
    rays = []
    for angle, length in ((-9, 29), (36, 15), (63, 24), (93, 13), (117, 16),
                          (152, 26), (188, 19), (203, 12), (246, 25), (288, 15),
                          (317, 22)):
        rays.append(f'''
        <g transform="rotate({angle} 64 64)">
          <path d="M64 {9+length} C61 {6+length} 53 9 64 9
                   C75 9 67 {6+length} 64 {9+length}Z"
                fill="url(#lemon)" stroke="#ed8c32" stroke-width="2"/>
          <path d="M63 13 l0 {length*.22}" stroke="#fffbd5" stroke-width="2.5"/>
        </g>''')
    save('impact', 256, ''.join(rays) + '''
        <g fill="#ffe565" stroke="#ff9837" stroke-width="1.8">
          <path d="M78 18 Q79 25 85 26 Q79 27 78 34 Q77 27 71 26 Q77 25 78 18Z"/>
          <path d="M38 86 Q39 94 46 95 Q39 96 38 104 Q37 96 30 95 Q37 94 38 86Z"/>
          <circle cx="26" cy="49" r="3.1"/>
          <circle cx="91" cy="91" r="2.8"/>
        </g>''')


def ring():
    save('ring', 256, '''
        <g fill="none">
          <circle cx="64" cy="64" r="45" stroke="#fff5dc" stroke-width="8" opacity=".86"/>
          <circle cx="64" cy="64" r="45" stroke="url(#peach)" stroke-width="4.8"/>
          <path d="M13 47 A54 54 0 0 1 75 11 M83 13 Q87 15 90 17
                   M115 81 A54 54 0 0 1 53 117 M45 115 Q41 113 38 111"
                stroke="url(#peach)" stroke-width="3.7"/>
          <path d="M32 54 Q35 42 46 36 M96 74 Q93 86 82 92"
                stroke="#fff4a9" stroke-width="4"/>
        </g>''')


def particles():
    save('heart', 128, '''
        <path d="M64 36 C45 4 10 19 10 49 C10 75 38 95 59 110
                 Q64 114 69 110 C90 95 118 75 118 49 C118 19 83 4 64 36Z"
              fill="url(#berry)" stroke="#d93963" stroke-width="6"/>
        <path d="M25 47 Q27 33 40 33" stroke="#fff9ef" stroke-width="10" fill="none"/>
        <circle cx="27" cy="61" r="4.5" fill="#ffe5e1"/>
        <path d="M81 89 Q90 82 96 75" stroke="#ffb7c3" stroke-width="5" fill="none"/>''')
    save('star', 128, '''
        <path d="M55 18 Q64 1 73 18 L84 39 L108 43 Q126 46 113 60 L96 77
                 L100 101 Q103 119 87 111 L64 100 L41 111 Q25 119 28 101
                 L32 77 L15 60 Q2 46 20 43 L44 39Z"
              fill="url(#lemon)" stroke="#e9892e" stroke-width="6"/>
        <path d="M30 55 L51 51 L62 30" fill="none" stroke="#fffef1" stroke-width="9"/>
        <circle cx="43" cy="91" r="5" fill="#fff8b0"/>''')
    save('sweat', 128, '''
        <path d="M77 12 C68 20 25 50 25 79 C25 102 44 118 65 118
                 C90 118 107 100 103 77 C100 58 87 43 86 17 Q86 6 77 12Z"
              fill="url(#water)" stroke="#238add" stroke-width="6"/>
        <path d="M42 75 Q46 61 58 50" fill="none" stroke="#fff" stroke-width="11"/>
        <circle cx="44" cy="90" r="5" fill="#ecffff"/>
        <path d="M69 106 Q85 104 89 89" fill="none" stroke="#90f7ff" stroke-width="6"/>''')


if __name__ == '__main__':
    impact()
    ring()
    particles()
