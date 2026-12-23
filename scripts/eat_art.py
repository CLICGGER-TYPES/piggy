#!/usr/bin/env python3
"""Rebuild the desktop dining props with librsvg and Pillow (4× supersampling)."""

from io import BytesIO
from pathlib import Path
import subprocess

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / 'apps/piggy-gpui/assets/pigs/scene'


def gradient(name, *colors, horizontal=False):
    direction = 'x2="100%" y2="0"' if horizontal else 'x2="0" y2="100%"'
    stops = ''.join(f'<stop offset="{i / (len(colors)-1)}" stop-color="{color}"/>'
                    for i, color in enumerate(colors))
    return f'<linearGradient id="{name}" {direction}>{stops}</linearGradient>'


PALETTE = ''.join((
    gradient('maple', '#ffefbb', '#ffdf93', '#ffc979'),
    gradient('apron', '#e69553', '#ffd284', '#ffc171'),
    gradient('edge', '#ffe79e', '#ffc26a', '#efa058'),
    gradient('leg', '#e89958', '#ffd187', '#ffe5a2', '#ffb667', '#e69750', horizontal=True),
    gradient('rear', '#b76542', '#e9944d', '#ffc46f'),
    gradient('rose', '#fff2df', '#ffb5ae', '#ff9394'),
    gradient('lip', '#fffffe', '#fffdf1', '#f4faff'),
    gradient('china', '#f8f6eb', '#d2ecf9', '#a5cde5'),
    gradient('well', '#afd7ec', '#effafb', '#fff7e9'),
    gradient('linen', '#fffef3', '#fff6e8', '#ffeddc'),
    gradient('hem', '#abdaef', '#88bfe9', '#78a7d4'),
    gradient('sun', '#fff999', '#ffca46', '#ff9024'),
    gradient('toast', '#ffec9a', '#ffc563', '#f6953a'),
    '''<pattern id="check" patternUnits="userSpaceOnUse" width="44" height="44">
         <path fill="none" stroke="#ff8d98" opacity=".35" stroke-width="13"
               d="M0 15 H44 M15 0 V44"/>
         <path fill="none" stroke="#ff9c9e" opacity=".65" stroke-width="3"
               d="M0 29 H44 M29 0 V44"/>
       </pattern>''',
))


def save(name, width, height, drawing):
    doc = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}">
      <defs>{PALETTE}</defs>
      <g stroke-linecap="round" stroke-linejoin="round">{drawing}</g>
    </svg>'''
    raw = subprocess.check_output(
        ['rsvg-convert', '-w', str(width * 4), '-h', str(height * 4)], input=doc.encode())
    with Image.open(BytesIO(raw)) as src:
        png = src.convert('RGBA').resize((width, height), Image.Resampling.LANCZOS)
    x, y, r, b = png.getbbox()
    assert min(x, y, width - r, height - b) >= 2, (name, png.getbbox())
    png.save(OUT / f'eat-{name}.png', optimize=True)


def pair(width, drawing):
    return drawing + f'<g transform="translate({width} 0) scale(-1 1)">{drawing}</g>'


def table():
    # Floor at 380. The porcelain well's centre (275, 80) is the food pivot.
    feet = pair(500, '''
      <ellipse cx="117" cy="370" rx="70" ry="14" fill="#9a593d" opacity=".22"/>
      <path d="M142 145 H201 L183 308 Q176 327 149 318 Q138 315 138 302 Z"
            fill="url(#rear)" stroke="#ba7044" stroke-width="7"/>
      <path d="M84 173 H166 L137 355 Q133 383 103 377 Q69 375 71 349 Z"
            fill="url(#leg)" stroke="#bb7042" stroke-width="8"/>
      <path d="M80 286 L85 211 H155 L142 265 Q105 258 80 286" fill="#ab542d" opacity=".25"/>
      <path d="M103 275 L96 331" stroke="#ffefb4" stroke-width="8"/>
      <path d="M77 346 Q105 360 134 352" stroke="#ffdd90" stroke-width="6" fill="none"/>
    ''')
    top = '''
      <path d="M65 158 H435 V226 Q432 254 402 255 Q250 235 98 255 Q66 256 65 226 Z"
            fill="url(#apron)" stroke="#be7347" stroke-width="8"/>
      <path d="M90 237 Q250 215 410 237" stroke="#ffda87" stroke-width="7" fill="none"/>
      <path d="M18 118 V151 Q19 198 67 202 Q250 220 433 202 Q481 198 482 151 V118 Z"
            fill="url(#edge)" stroke="#bd7145" stroke-width="8"/>
      <path d="M40 157 Q47 177 77 179 Q250 194 423 179 Q448 179 457 162"
            fill="none" stroke="#ffdc85" stroke-width="6"/>
      <path d="M75 62 Q86 35 121 34 Q250 24 379 34 Q414 35 425 62 L476 114
               Q501 161 433 165 Q250 181 67 165 Q0 161 24 114 Z"
            fill="url(#maple)" stroke="#d6874d" stroke-width="8"/>
      <path d="M41 118 L91 63 Q100 49 133 49 M50 141 Q75 154 143 154 M412 152 L441 149"
            fill="none" stroke="#fff5ca" stroke-width="8"/>
      <path d="M66 124 Q199 118 295 124 M83 90 L121 89 M407 102 L434 103"
            stroke="#f0aa5e" stroke-width="5" fill="none"/>
      <path d="M187 200 Q201 193 210 194 M290 194 Q300 194 313 200"
            stroke="#f5a25f" stroke-width="6" fill="none"/>
      <path d="M250 228 C223 211 213 197 223 186 Q236 174 250 190 Q266 173 277 186
               C288 199 276 212 250 228" stroke="#d88256" stroke-width="6" fill="url(#rose)"/>
      <path d="M230 195 Q232 189 238 191" stroke="white" stroke-width="5" fill="none"/>
    '''
    mat = '''M139 66 Q145 49 173 48 H362 Q389 48 399 65 L433 119 Q448 145 413 147
             Q275 157 118 147 Q83 145 103 119 Z'''
    place_setting = f'''
      <path d="{mat}" transform="translate(0 6)" fill="#c16c43" opacity=".38"/>
      <path d="{mat}" fill="#fff0df" stroke="#f88785" stroke-width="7"/>
      <path d="{mat}" fill="url(#check)"/>
      <path d="M123 132 Q274 144 411 132" fill="none" stroke="#ed7878"
            stroke-width="4" stroke-dasharray="9 10"/>
      <ellipse cx="275" cy="99" rx="129" ry="37" fill="#c16466" opacity=".35"/>
      <path d="M146 78 Q148 126 275 126 Q402 126 404 78"
            fill="url(#china)" stroke="#89acc2" stroke-width="6"/>
      <ellipse cx="275" cy="78" rx="130" ry="40" fill="url(#lip)"
               stroke="#94b6ce" stroke-width="5"/>
      <ellipse cx="275" cy="80" rx="99" ry="24" fill="url(#well)" stroke="#b5d7e7" stroke-width="4"/>
      <path d="M169 70 Q186 56 219 54 M371 91 L383 86" stroke="#ffda90" stroke-width="5" fill="none"/>
    '''
    save('table', 500, 400, feet + top + place_setting)


def stool():
    # Seat at 46, front legs stop at 228.
    legs = pair(396, '''
      <ellipse cx="93" cy="219" rx="69" ry="12" fill="#9a593d" opacity=".22"/>
      <path d="M130 60 H182 L163 180 Q158 201 119 186 Z"
            stroke="#b66942" stroke-width="7" fill="url(#rear)"/>
      <path d="M69 64 L148 82 L120 206 Q114 236 67 219 Q49 214 52 193 Z"
            stroke="#b86d43" stroke-width="8" fill="url(#leg)"/>
      <path d="M62 154 L73 82 L144 99 L136 134 Q85 128 62 154" fill="#a55730" opacity=".24"/>
      <path d="M87 147 L78 185" stroke="#ffefb4" stroke-width="9"/>
      <path d="M60 191 Q85 205 114 202" stroke="#ffdd90" stroke-width="6" fill="none"/>
    ''')
    seat = '''
      <path d="M18 50 V75 C18 139 378 139 378 75 V50 Z" fill="url(#edge)"
            stroke="#b87044" stroke-width="8"/>
      <path d="M55 88 Q116 111 219 106 M252 105 L273 103"
            stroke="#ffe39d" stroke-width="7" fill="none"/>
      <ellipse cx="198" cy="48" rx="180" ry="36" fill="url(#maple)"
               stroke="#d48648" stroke-width="8"/>
      <ellipse cx="198" cy="46" rx="146" ry="25" stroke="#ffc068"
               stroke-width="5" fill="#ffe8a7"/>
      <path d="M46 51 Q80 25 156 25 M291 30 L318 35"
            stroke="#fff6cd" stroke-width="8" fill="none"/>
    '''
    save('stool', 396, 240, legs + seat)


def handkerchief():
    flap = '''M40 49 Q46 28 71 31 Q163 41 243 29 Q266 27 272 48
              Q281 129 266 189 Q238 205 195 198 Q123 185 73 199 Q54 202 44 182
              Q27 119 40 49 Z'''
    cloth = f'''
      <g transform="rotate(-5 160 140)">
        <path d="M66 49 L276 62 Q292 68 293 89 L299 224 Q290 241 277 235
                 Q261 254 240 238 Q216 260 194 241 Q168 263 145 245 Q124 261 101 242
                 Q76 257 61 236 Q34 242 31 222 L47 80 Z"
              stroke="#628cb7" stroke-width="8" fill="url(#hem)"/>
        <path d="M53 134 L282 100 L282 220 Q256 229 226 222 Q161 211 95 225
                 Q66 230 47 218 Z" fill="url(#linen)" stroke="#a1c7de" stroke-width="6"/>
        <path d="M53 146 L279 106 L276 207 Q221 222 170 211 Q112 206 52 221 Z"
              fill="#a17485" opacity=".28"/>
        <path d="{flap}" stroke="#6493bc" stroke-width="9" fill="url(#linen)"/>
        <path d="{flap}" fill="url(#check)"/>
        <path d="M57 53 Q45 122 62 170 Q66 181 81 179 Q148 168 199 179 Q235 186 252 175
                 Q265 117 254 49" stroke="#86bce3" stroke-width="11" fill="none"/>
        <path d="M61 62 Q51 122 67 164 Q70 173 79 171 Q148 160 199 171 Q227 177 245 170"
              stroke="#fffdf4" stroke-width="5" stroke-dasharray="9 11" fill="none"/>
        <path d="M89 45 Q133 51 213 45" stroke="#fff" stroke-width="9" fill="none"/>
        <g transform="translate(196 122) rotate(12)">
          <path d="M0 39 Q-48 8 -38 -16 Q-30 -37 0 -18 Q29 -37 39 -16 Q48 8 0 39"
                fill="#ff8586" stroke="white" stroke-width="8"/>
          <path d="M-19 -6 Q-15 -11 -10 -8" fill="none" stroke="#fff2d2" stroke-width="6"/>
        </g>
      </g>
    '''
    save('handkerchief', 320, 280, cloth)


def particles():
    def star(x, y, size):
        return f'''<g transform="translate({x} {y}) scale({size})">
          <path d="M0 -32 Q5 -5 29 0 Q5 5 0 32 Q-5 5 -29 0 Q-5 -5 0 -32 Z"
                stroke="#ff9e2b" stroke-width="7" fill="url(#sun)"/>
          <path d="M0 -17 Q2 -2 14 0 Q2 2 0 17 Q-2 2 -14 0 Q-2 -2 0 -17" fill="#fffbe8"/>
        </g>'''

    burst = '''
      <g fill="none" stroke-linecap="round">
        <circle cx="160" cy="160" r="110" stroke="#ffb44a" opacity=".7" stroke-width="11"
                stroke-dasharray="61 17 45 23 103 79 81 38 41 14 45 36 71 40"/>
        <circle cx="160" cy="160" r="107" stroke="#fffac0" stroke-width="6"
                stroke-dasharray="61 17 45 23 103 79 81 38 41 14 45 36 71 40"/>
        <path d="M118 34 L112 16 M183 29 L188 14 M287 124 L306 119 M285 205 L304 211
                 M199 282 L206 302 M133 289 L130 301 M34 196 L17 201 M32 122 L16 116"
              stroke="#ffdb57" stroke-width="10"/>
        <path d="M35 155 L25 155 M153 33 L152 25 M286 157 L302 158 M161 285 L161 301"
              stroke="#fff5ca" stroke-width="9"/>
      </g>'''
    burst += star(64, 69, 1.45) + star(249, 56, 1.10)
    burst += star(260, 247, 1.36) + star(59, 247, .87)
    save('biu', 320, 320, burst)
    save('crumb', 128, 128, '''
      <path d="M20 55 Q18 32 41 28 Q65 5 85 30 Q112 33 109 60
               Q120 81 95 93 Q87 116 62 108 Q31 116 30 91 Q9 79 20 55"
            fill="url(#toast)" stroke="#d77a37" stroke-width="10"/>
      <path d="M37 57 Q36 45 51 44 Q57 33 68 37"
            fill="none" stroke="#fffae0" stroke-width="12"/>
      <circle cx="80" cy="76" r="11" fill="#e38a3a"/>
    ''')


if __name__ == '__main__':
    table()
    stool()
    handkerchief()
    particles()
