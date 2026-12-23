"""Palettes and markings registered to the original piglet silhouette."""
from PIL import Image, ImageColor, ImageFilter
from accessories import dot, flower, path, render, star

# Body, ear contour, nose, back leg, cheeks
PALETTES = {
    'milk':      ('fff9ec', 'ed92a4', 'ffb4bc', 'e8cbc8', 'ffccd0'),
    'sakura':    ('ffdae7', 'df7199', 'f795ab', 'e79bb1', 'ffafbb'),
    'matcha':    ('bed58a', '679157', 'ffac88', '86ad71', 'f79882'),
    'lemon':     ('ffdf59', 'e49245', 'ff9f63', 'e9b543', 'ff9e68'),
    'tangerine': ('ffa15e', 'ca603d', 'ff7663', 'd97146', 'f26d56'),
    'sky':       ('8ad8f9', '468dbc', 'ff9fad', '65a8d3', 'ef98ab'),
    'taro':      ('b699de', '7850a0', 'eda1bd', '906aba', 'f7a5bb'),
    'cocoa':     ('a76b49', '633c34', 'ffdbad', '794834', 'f99a79'),
    'charcoal':  ('4f505d', '292732', 'e999a0', '373844', 'ec8b9a'),
    'calico':    ('fff3da', 'c46150', 'ff9b93', 'd39468', 'fa9879'),
}


def markings(key):
    if key == 'sakura':
        return (flower(186, 79, 1.75, '#f591b6', '#fff2ca')
                + flower(205, 99, .94, '#fff9ed', '#ff9db1')
                + flower(85, 70, 1.15, '#fffdf3', '#ff91aa')
                + path('M160 136q18 -2 13 -13q-12 -3 -13 13M204 51q-17 0 -10 12q9 -1 10 -12', '#f68eb3'))
    if key == 'sky':
        return (path('M167 84a9 9 0 1 1 2 -18a14 14 0 0 1 28 3a8 8 0 1 1 1 15Z'
                     'M71 80a5 5 0 0 1 2 -10a9 9 0 0 1 18 1a5 5 0 0 1 0 9Z', '#f5ffff')
                + star(161, 119, 6, '#fff7cc', n=4) + star(213, 91, 5, '#fff7cc', n=4))
    if key == 'matcha':
        return path('M21 164Q80 181 137 157Q186 133 222 152L210 176L132 190L38 190Z', '#f8efc2')
    if key == 'calico':
        return (path('M93 41C104 75 148 86 159 43L167 18ZM145 115C139 161 223 124 200 90'
                     'C181 64 169 106 145 115M33 174Q63 170 82 205L77 231H36Z', '#f49b49')
                + path('M164 25C140 72 200 51 194 84Q187 124 236 120L251 32Z'
                       'M44 45Q94 67 83 88Q75 103 39 93L25 93L25 44Z'
                       'M126 181C115 167 91 181 88 192L83 212Q103 224 134 200Z', '#704637'))
    if key == 'tangerine':
        return ''.join(dot(x,y,r,'#ffcf83') for x,y,r in [(175,73,5),(186,61,3),(190,78,4),(78,71,3)])
    if key == 'taro':
        return ''.join(star(x,y,r,'#e6ccfc',n=4) for x,y,r in [(186,84,12),(201,97,6),(80,74,6)])
    if key == 'charcoal':
        return dot(50,112,13,'#d4c9bd') + dot(105,122,13,'#d4c9bd')
    return ''


def tinted_base(image, key, closed):
    body, ear, snout, leg, blush = [ImageColor.getrgb('#'+code) for code in PALETTES[key]]
    art = markings(key)
    marks = render(art, key) if art else None
    pixels = image.load()
    for y in range(256):
        for x in range(256):
            r, g, b, a = pixels[x,y]
            if not a:
                continue
            shade = body
            if marks:
                mr,mg,mb,alpha = marks.getpixel((x,y))
                shade = mix(body, (mr,mg,mb), alpha/255)
            if y >= 168 and 132 <= x <= 174 and g < 201:
                shade = mix(shade, leg, (205-g)/50)
            elif y < 127 and (x < 60 and y < 96 or x >= 112 and y < 120) and r-g > 65:
                shade = mix(shade, ear, (205-g)/120)
            elif 31 <= x <= 89 and 123 <= y <= 170:
                shade = mix(shade, snout, (205-g)/80)
            elif y >= 209 or (x > 176 and y >= 192):
                shade = mix(shade, leg, .34)
            # Dark eyes and nostrils use the original antialias coverage.
            if r < 224 and 96 < y < 166 and x < 118:
                shade = mix(shade, (53,56,48), (252-r)/199)
            pixels[x,y] = (*shade,a)
    details = ('<ellipse cx="105" cy="144" rx="9" ry="5" fill="#%02x%02x%02x"/>' % blush
               + '<ellipse cx="27" cy="134" rx="6" ry="4" fill="#%02x%02x%02x"/>' % blush)
    if not closed and key in ('charcoal','cocoa'):
        details += dot(47,108,2.7,'#fffdf3') + dot(102,118,2.7,'#fffdf3')
    alpha = image.getchannel('A')
    image.alpha_composite(render(details,key))
    if key == 'milk':
        # A narrow warm edge keeps the pale silhouette legible on white UI cards.
        interior = alpha.filter(ImageFilter.MinFilter(5)).filter(ImageFilter.GaussianBlur(.6))
        image = Image.composite(image, Image.new('RGBA', image.size, '#ebcaca'), interior)
    image.putalpha(alpha)
    return image


def mix(base, accent, weight):
    w = min(1, max(0, weight))
    return tuple(round(c+(p-c)*w) for c,p in zip(base, accent))
