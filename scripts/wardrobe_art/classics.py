"""Mixable clothing drawn on the same piglet landmarks as the standard sets."""
from accessories import COAT, SEAM, GOLD, CREAM, path, line, dot, rect, star, group, clip

IVORY = '#fffbef'
BISCUIT = '#d6ae86'
RED = '#df5d63'
NAVY = '#425675'
BRASS = '#e8a943'
COCOA = '#865a43'
SKY = '#779bae'
ICE = '#eaf7f7'
INDIGO = '#574e88'


def chef_hat():
    return group('translate(89 46) rotate(-11)',
                 path('M-34 4Q-58 1 -47 -21Q-41 -32 -27 -28Q-11 -47 8 -36Q22 -42 32 -27'
                      'Q53 -28 53 -11Q54 4 36 5L32 13H-32Z', IVORY, BISCUIT)
                 + line('M-28 4Q-33 -4 -32 -12M-8 -1L-10 -16M15 0Q19 -5 19 -12M29 3Q39 -4 37 -11',
                        '#f2dec4', 4)
                 + path('M-36 2Q-1 -5 35 2L32 16Q-7 10 -33 17Z', '#fff2cf', BISCUIT)
                 + line('M-29 6Q-3 2 28 6', IVORY, 3))


def chef_coat():
    return (path(COAT, IVORY, BISCUIT)
            + line(SEAM, '#f3d4ae', 3)
            + line('M164 91Q180 127 157 166', '#e1bb94')
            + path('M144 37Q206 43 225 82L214 87Q193 58 154 56Z', '#f9d4b6', BISCUIT)
            + path('M148 42Q165 84 204 81Q225 80 228 94L215 152Q196 149 177 155Q190 99 155 88Z',
                   '#ffebc4', BISCUIT)
            + path('M190 112L218 108Q218 133 204 134Q190 135 190 112Z', IVORY, BISCUIT)
            + line('M191 115L216 112', RED, 3)
            + path('M131 36Q154 54 157 95Q157 119 140 136L153 141Q174 103 169 78Q164 47 145 34Z',
                   RED,'#bd5557')
            + ''.join(dot(x,y,3.6,COCOA) for x,y in [(166,124),(179,122),(159,145),(172,143)]))


def astronaut_helmet():
    # Keep the eye line and muzzle clear even when layered over eyewear.
    return (dot(84,110,79,'#b6eff923',SKY,9)
            + dot(84,110,79,'none',ICE,4)
            + line('M23 68Q42 37 81 36', '#ffffff', 6)
            + line('M21 81L18 88M49 175Q61 182 78 183', '#fffcf2', 4)
            + path('M123 44Q150 56 154 82Q143 66 122 59Z', '#ffffffaa')
            + rect(153,90,18,42,8,ICE,SKY)
            + rect(159,100,9,22,4,'#8acedd')
            + dot(163,107,2.5,IVORY))


def astronaut_suit():
    return (rect(212,76,34,74,10,'#b5ced5',SKY)
            + rect(237,89,13,46,6,ICE,SKY)
            + path(COAT, '#edf5f2', SKY)
            + line(SEAM,SKY,6)
            + line('M165 158Q192 146 220 152', '#c8dedf', 5)
            + path('M132 37Q176 74 145 120L132 151Q145 160 156 158Q194 64 151 35Z', '#bddce6', SKY)
            + rect(177,87,45,41,6,'#779eae','#51768d')
            + rect(182,92,35,15,3,'#cdf4fa')
            + line('M188 101L195 101L199 96L203 102L212 102',SKY)
            + dot(187,117,3.6,'#ff8a76') + dot(199,117,3.6,GOLD) + dot(211,117,3.6,'#b6f4d2')
            + dot(187,63,12,'#7d96bd',IVORY,3) + star(187,63,8,GOLD))


def detective_hat():
    cap = 'M45 61Q52 28 82 21Q122 13 139 53Q85 48 45 61Z'
    check = (''.join(line(f'M{x} 16l14 50','#865c42',5) for x in (46,67,88,109,130))
             + ''.join(line(f'M{x} 16l14 50','#efc88e',1.7) for x in (53,74,95,116))
             + line('M45 43L135 29M38 56L142 41','#f5d3a0',3))
    return (path(cap,'#bc8e61',COCOA) + clip(cap,check)
            + path('M106 50Q133 36 153 58Q157 70 126 63Z','#9a6845',COCOA)
            + path('M39 61Q71 45 105 49Q82 62 49 72Q24 76 39 61Z','#a16d46',COCOA)
            + path('M104 49Q120 43 135 50L139 67Q138 75 124 69L110 59Z','#926142',COCOA)
            + dot(128,60,3,GOLD)
            + path('M85 21Q70 10 80 9L88 14Q100 2 101 13L94 20Z','#916341',COCOA))


def detective_coat():
    return (path(COAT,'#c99d70',COCOA)
            + line('M181 81Q192 130 177 168','#986442',3)
            + path('M132 35Q194 23 226 78Q208 89 160 83Q156 50 132 35Z','#e6bd85',COCOA)
            + path('M128 35Q165 32 192 64L176 66L188 78L152 116Q163 62 128 35Z','#f4d29b',COCOA)
            + path('M136 133Q170 135 221 120L219 136Q164 150 130 146Z','#a16c46',COCOA)
            + rect(164,131,20,14,3,'none',GOLD,3)
            + line('M173 137L182 137',GOLD)
            + ''.join(dot(x,y,3.8,COCOA) for x,y in [(173,100),(194,97),(168,119),(190,116)]))


def angel_halo():
    return (group('translate(68 26) rotate(-12)',
                  '<ellipse rx="44" ry="11" fill="none" stroke="#dc913f" stroke-width="8"/>'
                  '<ellipse rx="44" ry="11" fill="none" stroke="#ffdb73" stroke-width="5"/>'
                  + line('M-39 1Q-37 7 -13 9M10 -10L28 -9',IVORY,3))
            + star(25,28,10,'#fff5af',BRASS,4) + star(103,29,7,'#fff5af',BRASS,4))


def pirate_bandana():
    return (path('M119 37Q147 30 166 57Q156 56 151 61L158 70Q134 70 119 37Z','#be4251','#9b4247')
            + path('M45 53Q84 14 134 33L138 52Q86 43 55 68Z',RED,'#aa4047')
            + line('M54 51Q90 26 130 37','#ff9b8f',3)
            + path('M126 35Q140 29 147 42Q148 58 129 53Z','#e34f53','#ab4148')
            + group('translate(94 42) rotate(-12)',
                    line('M-9 6L9 -6M-9 -6L9 6',CREAM,3)
                    + dot(0,-1,7,IVORY) + rect(-4,1,8,7,1,IVORY)
                    + dot(-3,-1,1.6,NAVY)+dot(3,-1,1.6,NAVY)))


def pirate_eyepatch():
    return (line('M32 116L51 106Q87 73 126 50','#39303a',4)
            + path('M35 106Q48 97 64 105Q66 125 49 126Q35 125 35 106Z','#403744','#2c2832')
            + line('M41 108Q46 105 53 106','#817581',2.5)
            + dot(59,108,1.8,GOLD))


def pirate_coat():
    return (path(COAT,NAVY,'#32394f')
            + path('M131 37Q165 68 151 117L133 156L159 167Q181 79 147 35Z',CREAM,'#d59a61')
            + path('M139 35Q179 32 190 72L169 66L182 81L159 145Q167 80 139 35Z','#b93f51',BRASS,3)
            + path('M128 149Q175 160 221 138L219 153Q159 174 128 163Z',RED,'#b63d55')
            + line(SEAM,GOLD,3)
            + path('M177 43Q212 45 222 76L193 78Z',BRASS,'#b57737')
            + ''.join(line(f'M{x} 75l4 10',GOLD,3) for x in range(194,221,6))
            + ''.join(dot(x,y,4,GOLD,BRASS) for x,y in [(190,100),(188,118),(184,136)]))


def crescent(x, y, size):
    return group(f'translate({x} {y}) scale({size})',
                 path('M5 -11A12 12 0 1 0 12 5Q-6 5 5 -11Z',GOLD,'#edb350',1.3))


def wizard_hat():
    return (path('M58 55Q76 36 74 14Q94 2 132 13L106 23L117 51Z','#7364a9',INDIGO)
            + path('M64 44Q85 32 111 35L117 48L62 55Z',GOLD,BRASS)
            + path('M36 65Q67 37 131 44Q149 47 144 57Q92 46 45 73Q29 78 36 65Z','#8977bb',INDIGO)
            + crescent(87,24,.72) + star(129,16,9,GOLD,BRASS)
            + star(104,24,4,IVORY,n=4) + dot(91,41,5,'#a6f3d8',BRASS))


def wizard_robe():
    return (path(COAT,'#7864ab',INDIGO)
            + line('M204 61Q193 117 215 154',INDIGO,3)
            + line(SEAM,GOLD,3)
            + path('M126 35Q153 31 186 62L165 62L175 79L157 120Q163 67 126 35Z','#51467f',INDIGO)
            + line('M128 36Q183 86 133 152',GOLD,4)
            + crescent(183,106,1.15)
            + ''.join(star(x,y,r,GOLD,n=4) for x,y,r in [(190,71,7),(212,89,10),(167,140,9),(193,129,4)])
            + dot(153,117,8,'#8de5ca',GOLD,3) + dot(151,115,2.5,IVORY))


CLASSICS = {f.__name__: f for f in (
    chef_hat, chef_coat, astronaut_helmet, astronaut_suit, detective_hat, detective_coat,
    angel_halo, pirate_bandana, pirate_eyepatch, pirate_coat, wizard_hat, wizard_robe,
)}
