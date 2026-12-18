"""Original vector layers for the 256 px piglet. Requires librsvg CLI and Pillow."""
from io import BytesIO
from math import cos, sin, pi
from random import Random
from subprocess import run
from PIL import Image, ImageChops

CREAM = '#fff4d7'
GOLD = '#ffd477'
ROSE = '#ec8899'
PINE = '#6a9988'
INK = '#635975'
BLUE = '#607798'


def path(d, fill='none', stroke='none', w=2, attrs=''):
    return f'<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{w}" {attrs}/>'


def line(d, color, w=2, dash=''):
    return path(d, 'none', color, w, f'stroke-dasharray="{dash}"' if dash else '')


def dot(x, y, r, fill, stroke='none', w=1.5):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}" stroke="{stroke}" stroke-width="{w}"/>'


def rect(x, y, width, height, r, fill, stroke='none', w=2):
    return (f'<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="{r}" '
            f'fill="{fill}" stroke="{stroke}" stroke-width="{w}"/>')


def group(transform, drawing):
    return f'<g transform="{transform}">{drawing}</g>'


def star(x, y, radius, fill=GOLD, edge='none', n=5):
    pts = []
    for i in range(2*n):
        angle = i*pi/n-pi/2
        size = radius if i % 2 == 0 else radius*.48
        pts.append(f'{x+cos(angle)*size:.2f},{y+sin(angle)*size:.2f}')
    return path('M'+' '.join(pts)+'Z', fill, edge, 1.6)


def flower(x, y, size, color=CREAM, center=GOLD):
    petals = ''.join(dot(5*cos(a*pi/3), 5*sin(a*pi/3), 3.6, color) for a in range(6))
    return group(f'translate({x} {y}) scale({size})', petals+dot(0, 0, 3.7, center))


def bow(x, y, size, fill, edge):
    ribbon = path('M0 0Q-18 -15 -16 -1Q-17 12 0 3Q17 12 16 -1Q18 -15 0 0', fill, edge)
    return group(f'translate({x} {y}) scale({size})', ribbon+dot(0, 0, 4, fill, edge))


def clip(shape, design):
    return f'<defs><clipPath id="body">{path(shape,"white")}</clipPath></defs><g clip-path="url(#body)">{design}</g>'


# The neck curves behind the right ear (x=113..153, y=79..119).
BACK = 'M125 36C171 22 228 48 234 94Q236 113 222 142'
HEM = 'Q220 153 219 162Q218 172 205 170Q182 165 154 178Q130 190 125 167'
NECK = 'Q119 144 139 127C170 109 152 61 125 36Z'
COAT = BACK+HEM+NECK
CAPE = BACK+'Q224 157 235 161C224 173 201 160 181 170Q132 193 128 166'+NECK
SEAM = 'M134 171C158 181 183 151 215 162'


def outfit(key):
    if key == 'raincoat':
        return (path(COAT, '#ffdc76', '#e6a94c', 2.2)
                + line(SEAM, '#fff1b7', 4)
                + line('M159 86Q184 117 158 170', '#eeb756', 2.6)
                + path('M127 36Q173 17 207 49Q230 71 214 81Q194 88 158 86Q151 54 127 36',
                       '#ffcb54', '#e7a340')
                + line('M152 37Q186 33 202 52', '#ffec9b', 5)
                + path('M157 85Q196 90 213 80Q197 103 162 100Z', '#fff0ad', '#ebb34d')
                + path('M183 117L212 114Q216 143 198 144Q181 145 183 117', '#ffd05b', '#e8ab45')
                + line('M184 119L211 116', CREAM, 4)
                + dot(198, 131, 3.5, CREAM)
                + ''.join(dot(x, y, 4.4, '#fff9da', '#dca150') for x, y in [(167,105),(170,127),(166,149)]))
    if key == 'postman_bag':
        return (line('M137 35 Q190 55 166 137', '#ab734e', 13)
                + line('M137 35 Q190 55 166 137', '#d39960', 9)
                + line('M137 35 Q190 55 166 137', '#ffe2a3', 1.5, '4 4')
                + group('rotate(-9 181 132)', rect(140,104,79,62,13,'#bf784d','#995d46',2.5)
                        + rect(145,107,69,54,10,'#db9761')
                        + rect(151,94,52,33,3,CREAM,'#be8f6c')
                        + line('M152 96L177 113L201 96','#dc9d7a',2)
                        + rect(138,106,82,31,10,'#e9ab6d','#b3794e')
                        + line('M144 119Q144 132 154 132H207Q214 132 214 119',CREAM,1.4,'3 4')
                        + rect(170,124,18,23,5,'#a66243')
                        + rect(173,130,12,12,3,GOLD)+dot(179,136,2.4,'#b87546')
                        + line('M150 143V152M208 143V152','#facb8b',3)))
    if key == 'gardener_apron':
        return (line('M136 36 Q183 45 176 100M192 47Q217 66 210 100','#628a71',13)
                + line('M136 36 Q183 45 176 100M192 47Q217 66 210 100','#a5c791',9)
                + path('M160 89Q185 94 219 85Q230 86 227 102Q216 140 218 166Q197 160 159 179Q136 190 128 171Q121 150 148 127Q156 119 160 89Z',
                       '#8cb891','#668f7b')
                + line('M164 97Q189 102 223 92',CREAM,3)
                + line(SEAM,CREAM,2,'4 4')
                + dot(175,96,4.5,GOLD,'#b78c51')+dot(210,93,4.5,GOLD,'#b78c51')
                + path('M166 122L207 114Q215 147 192 151Q169 156 166 122', '#abd1a1', '#6c9f81')
                + flower(187,134,1.25)+flower(197,128,.65,ROSE))
    if key == 'red_scarf':
        return (path('M117 37Q134 27 149 36Q188 69 169 117Q159 144 133 155Q122 157 120 146Q119 140 126 136Q182 105 117 37Z',
                     '#e76b64','#c45051')
                + line('M143 40Q176 73 160 107M156 119Q146 135 127 143','#ff9981',4)
                + path('M159 123Q194 141 217 116L220 139Q186 161 150 140Z','#cb5256','#b74c4f')
                + path('M154 130Q177 140 189 168L164 180Q158 155 140 141Z','#ed7667','#c15453')
                + line('M160 169L183 159M208 123L210 143','#ffce8e',4)
                + line('M166 179L168 186M175 174L178 182M184 170L187 177','#c15453',3)
                + dot(150,134,13,'#ff8971','#c15453')+star(150,134,8,CREAM))
    if key == 'sailor_collar':
        return (path('M120 36Q170 23 204 52Q224 68 225 95L164 137L127 158L120 147Q184 101 120 36',BLUE,'#526485')
                + line('M132 42Q192 35 216 92L162 128L129 148',CREAM,3)
                + line('M148 50Q189 47 208 89L169 117',CREAM,1.8)
                + star(187,83,12)+star(171,97,5)
                + path('M148 136Q151 165 129 179L132 166L120 167Q138 153 136 135','#de6a75','#b85764')
                + group('rotate(-24 148 137)',bow(148,137,1.22,'#f38587','#bf5667')))
    if key == 'stripe_sweater':
        stripes = ''.join(line(f'M121 {y}Q180 {y+17} 236 {y-17}',CREAM,12) for y in range(53,185,27))
        knit = ''.join(line(f'M{x} 46q3 5 0 11','#d98072',1.6) for x in range(145,199,7))
        return (path(COAT,'#eb9382')+clip(COAT,stripes+knit)+line(COAT,'#cc7869',2.2)
                + line('M130 37C160 52 177 105 144 131Q123 148 131 172','#d27268',9)
                + line('M130 37C160 52 177 105 144 131Q123 148 131 172','#f7b998',5,'2 5')
                + line(SEAM,'#cb7264',7)+line(SEAM,'#ffbf9e',4,'2 5')
                + dot(199,112,12,'#d5766a')+star(199,112,10,CREAM))
    if key == 'hanfu_shawl':
        return (path(CAPE,'#ce6476','#af536b')
                + line('M133 167Q148 178 172 167Q197 155 222 162',GOLD,3)
                + path('M124 36Q185 24 222 66Q239 92 222 99Q223 125 192 120Q188 146 161 137Q147 158 131 143L142 128Q177 93 124 36',
                       '#86c1b1','#508b86')
                + line('M135 42Q185 31 217 70Q232 90 216 95Q216 120 188 113Q183 137 158 130Q148 147 138 141',CREAM,3)
                + line('M152 54Q191 52 191 76Q191 93 178 88Q172 84 178 79Q190 84 202 74',GOLD,2.5)
                + flower(200,96,1.22,'#f8b4b5')+flower(175,114,.9,CREAM)
                + line('M213 120V147',GOLD,2)+dot(213,136,4,CREAM)
                + path('M213 140L207 158H219Z',GOLD))
    if key == 'polka_cape':
        spots = ''.join(dot(x+(y//22 % 2)*11,y,4,CREAM) for y in range(44,177,22) for x in range(132,236,24))
        return (path(CAPE,'#dd8090')+clip(CAPE,spots)+line(CAPE,'#bd637c')
                + line('M132 166Q147 177 172 166Q196 155 222 161',CREAM,4)
                + path('M121 36Q170 21 205 52Q206 69 185 67Q181 87 155 75Q144 45 121 36',CREAM,'#dc9f84')
                + bow(169,73,.9,'#f6ac73','#b97162'))
    if key == 'dream_checker':
        checks = ''.join(rect(x,y,19,19,0,'#d2c8f0') for y in range(0,220,19) for x in range(95+19*((y//19)%2),260,38))
        return (path(CAPE,'#a4bce4')+clip(CAPE,group('rotate(-13 180 100)',checks))
                + line(CAPE,'#8888be')+line(SEAM,CREAM,4)
                + path('M121 36Q172 19 215 57Q209 79 189 71Q174 88 155 76Z','#eebcd9','#b186b2')
                + star(180,76,14,GOLD,'#bf829d')+star(203,116,10,CREAM))
    if key == 'star_cloak':
        sky = ''.join(star(x,y,r,c,n=4) for x,y,r,c in [(183,103,9,GOLD),(205,73,6,CREAM),(176,144,5,CREAM),(219,106,5,GOLD),(199,150,7,GOLD),(155,152,6,GOLD)])
        return (path(CAPE,'#6976b5','#55588d')+line(SEAM,GOLD,3)
                + line('M183 103L202 127L219 106M202 127L199 150','#abb6ef',1.4)
                + dot(202,127,3,CREAM)+sky
                + path('M122 36Q179 23 211 54Q180 49 169 108Q156 55 122 36','#9091ce','#615f9d')
                + star(168,99,13,GOLD,'#d39859')+dot(169,98,4,CREAM))
    raise KeyError(key)


def back(key):
    if key == 'angel_wings':
        wing = (path('M133 58C109 54 92 47 84 20Q82 4 98 14Q123 28 136 30Q139 41 133 58Z', CREAM,'#d8ae93')
                +path('M150 58Q140 20 188 5Q208 -1 197 19Q215 14 208 29Q222 30 209 43Q181 64 150 58Z','#fffaeb','#e2b993')
                +line('M167 39Q185 32 197 19M179 45Q197 39 208 29','#ead3b6',3))
        return wing
    if key == 'devil_wings':
        return (path('M99 49Q99 23 71 12Q102 5 118 28L134 16L131 50Z','#986d93','#795774')
                +path('M155 55Q153 27 169 17L173 30Q187 7 220 7Q204 19 205 33Q184 31 181 54Z','#826497','#684e7b')
                +line('M163 47Q177 20 211 10','#c789a9',3)
                +path('M222 126Q248 122 241 91L233 97L239 74L254 91L247 90Q255 128 216 136Z','#db7285','#b35670'))
    if key == 'ribbon_pack':
        return (group('rotate(16 185 50)',rect(139,15,84,66,18,'#d58e9b','#a76683')
                      +rect(146,12,68,46,14,'#f1abb3','#c6768b')+line('M154 22H206',CREAM,3,'4 4'))
                +bow(185,22,1.13,'#fce1b8','#bd7d83'))
    if key == 'rainbow_cape':
        return ''.join(line(f'M153 {66+i*8}Q239 {58+i*11} 237 {133+i*9}Q237 {147+i*9} 247 {151+i*9}', c,10)
                       for i,c in enumerate(['#e88b99','#ffb581','#f9d882','#a4d6b1','#9bc3eb','#b2a9e1']))
    if key == 'dream_cloud':
        return (path('M128 47C98 31 124 12 138 23C147 -2 179 1 180 23C200 8 218 36 197 53Z',
                     '#fdf5ff','#c4a5d7',2.5)
                +path('M212 141Q202 105 227 107C226 86 253 89 246 110Q261 113 249 129Q237 138 212 141',
                      '#eee4ff','#b7a6d8')
                +star(202,17,10,GOLD,n=4)+star(236,64,9,CREAM,'#e4b77d',4)+star(120,11,6,ROSE,n=4))
    if key == 'star_ring':
        return (line('M114 65C155 -11 245 12 243 98Q241 153 173 157','#f3be67',5)
                +line('M114 65C155 -11 245 12 243 98Q241 153 173 157',CREAM,2)
                +star(178,23,14,GOLD,'#cb9454')+star(240,66,12,CREAM,'#d7a86e')
                +star(233,127,9,GOLD,'#ca9465')+star(153,12,7,GOLD,n=4))
    raise KeyError(key)


def prop(key):
    if key == 'palette':
        paints = [(120,151,'#ef807b'),(131,143,'#ffca61'),(145,143,'#8ebda2'),(155,152,'#8baeeb'),(152,164,'#c798c9')]
        return (line('M115 181L153 132','#905a49',7)+line('M115 181L153 132','#e5b785',4)
                +path('M147 134Q158 109 164 117Q165 134 151 137Z','#8b6559','#744e45')
                +path('M154 123Q158 116 164 114L163 124Q159 121 154 123',ROSE)
                +path('M111 157C109 138 133 129 151 136C175 145 166 179 144 178Q135 178 136 168C140 159 125 158 125 166Q111 172 111 157',
                      '#ffdfac','#ad755e',2.3)
                + ''.join(dot(x,y,4.6,c) for x,y,c in paints))
    if key == 'bouquet':
        return (path('M117 142Q99 121 112 117Q126 117 131 139Q154 112 165 119Q168 134 147 150Z',PINE,'#578578')
                +path('M102 142L164 133L143 188L136 186Z','#ffe4b2','#d2986a')
                +path('M109 148L154 139L133 175Z',CREAM)
                +flower(119,135,1.44,ROSE)+flower(134,126,1.26,CREAM,'#e6ad60')
                +flower(151,133,1.38,'#f3ac80',CREAM)+flower(136,145,1.43,'#fff8ec','#f2bb57')
                +bow(139,168,.85,'#f5909a','#c7757a'))
    if key == 'boba':
        return (line('M138 141L151 110','#98736b',7)+line('M138 141L151 110','#e6af95',3)
                +path('M113 141L121 184Q123 189 149 184L152 136Z','#ffecd2','#ac7c64')
                +path('M118 150Q127 153 150 146L147 182Q132 186 123 182Z','#e9af78')
                +''.join(dot(x,y,3.6,'#79545b') for x,y in [(126,178),(135,179),(144,177),(130,170),(141,168)])
                +path('M113 138C112 114 149 113 151 135Z','#fff6e5','#b68579')
                +group('rotate(-6 133 138)',rect(110,134,45,8,4,'#f1a5a0','#b37572'))
                +line('M122 148L124 164','#fff9e6',3)+star(137,156,8,CREAM))
    if key == 'trumpet':
        return (line('M114 161H146Q166 163 159 177Q154 186 128 182Q117 179 122 170L158 153','#bb7744',8)
                +line('M114 161H146Q166 163 159 177Q154 186 128 182Q117 179 122 170L158 153',GOLD,5)
                +path('M146 158Q163 148 165 132Q167 127 173 136L189 162Q191 170 183 168Q165 161 151 166Z',GOLD,'#bd824b')
                +line('M166 132L188 168','#ffedab',4)
                +line('M127 152V168M136 152V168M145 152V165','#af7451',4)
                +line('M124 152H130M133 152H139M142 152H148',CREAM,4)
                +line('M111 157V165','#a56c51',5)
                +path('M126 135Q129 130 135 132L135 116L151 111V117L139 121V136Q128 145 126 135',INK))
    if key == 'film_cam':
        return (line('M115 152Q158 125 160 79Q159 62 141 37','#675868',4)
                +group('rotate(-8 139 161)',rect(124,132,27,16,4,'#705964')+rect(110,135,10,8,3,'#c88874')
                       +rect(104,139,62,43,8,'#735968','#5c5063')+rect(104,139,62,14,5,'#f4d7ac','#876c68')
                       +rect(110,143,10,6,2,INK)+dot(155,146,3,ROSE)+dot(137,163,16,'#ffe4ba','#8e716d')
                       +dot(137,163,12,INK)+dot(137,163,8,'#8caebf')+dot(134,160,3.7,CREAM)))
    if key == 'star_wand':
        return (line('M128 185L165 130','#86639d',8)+line('M128 185L165 130','#f7b8d8',4)
                +bow(148,155,.85,'#ffb8d2','#996caa')
                +star(166,128,24,'#ffdc7e','#c98c6d')+star(166,128,12,'#fff7cc')
                +star(142,117,7,CREAM,n=4)+star(185,153,8,CREAM,n=4))
    raise KeyError(key)


def render(drawing, key):
    # Move the leaves off the piglet's right eye and tuck the bouquet below the cheek.
    if key == 'bouquet':
        drawing = group('translate(33 35) scale(.84)', drawing)
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" '
           'viewBox="0 0 256 256" stroke-linecap="round" stroke-linejoin="round">'
           + drawing + '</svg>')
    png = run(['rsvg-convert'], input=svg.encode(), capture_output=True, check=True).stdout
    layer = Image.open(BytesIO(png)).convert('RGBA').resize((256,256), Image.Resampling.LANCZOS)
    rng = Random(key)
    grain = Image.frombytes('L', layer.size, bytes(rng.choice((126,127,128,128,129,130)) for _ in range(256**2)))
    channels = [ImageChops.add(channel,grain,offset=-128) for channel in layer.split()[:3]]
    out = Image.merge('RGBA', [*channels,layer.getchannel('A')])
    out.paste((0,0,0,0),mask=out.getchannel('A').point(lambda a: 255 if a == 0 else 0))
    return out
