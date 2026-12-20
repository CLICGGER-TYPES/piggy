"""Zen bamboo ground furniture, hand-built silhouettes for items 9-15."""
from kit import *


def kotatsu_table():
    """格纹花被暖桌被炉, a low lacquered table with a tucked quilt."""
    # four splayed hinoki legs and a thick rounded tabletop
    for x in (-.56, .56):
        for y in (-.34, .34):
            rod((x*.92, y*.92, .06), (x, y, .34), .052, 'hinoki', r2=.043, n=10)
    box((0, 0, .37), (1.34, .86, .12), 'walnut_dark', .055, seg=3)
    box((0, 0, .445), (1.24, .76, .055), 'lacquer_red', .028, seg=3)
    # thick quilt hanging below the top, with a warm checkerboard pattern
    box((0, 0, .285), (1.48, .98, .29), 'indigo_cloth', .11, seg=4)
    for x in (-.49, 0, .49):
        for y in (-.29, .29):
            box((x, y, .286), (.39, .25, .305),
                'tatami' if (int((x+.5)*10)+int((y+.3)*10)) % 2 else 'lacquer_red', .045, seg=2)
    box((0, -.02, .53), (1.12, .65, .045), 'hinoki', .025, seg=2)
    finish('kotatsu_table', '格纹花被暖桌被炉', 'living', support_top_y=.53, price=1980)


def bamboo_fence():
    """青竹编结庭院矮栅栏 with capped posts and woven cross rails."""
    # three distinct green bamboo posts with visible nodes
    for x in (-.72, 0, .72):
        cyl((x, 0, .43), .082, .86, 'bamboo_green', n=12)
        for z in (.16, .42, .68):
            ring((x, 0, z), .084, .012, 'bamboo_tan', n=12, k=5)
        ball((x, 0, .89), (.18, .18, .08), 'bamboo_tan', n=10, k=5)
    # woven split-rail lattice, with alternating tan/green diagonals
    for z in (.19, .57):
        rod((-.73, -.02, z), (.73, -.02, z+.04), .031, 'bamboo_tan', n=8)
        rod((-.73, .02, z+.04), (.73, .02, z), .027, 'bamboo_green', n=8)
    for x in (-.48, -.24, 0, .24, .48):
        rod((x, -.035, .06), (x+.18, -.035, .72), .017, 'bamboo_tan', n=6)
        rod((x, .035, .72), (x+.18, .035, .06), .015, 'bamboo_green', n=6)
    box((0, .045, .055), (1.62, .12, .08), 'stone_moss', .025)
    finish('bamboo_fence', '青竹编结庭院矮栅栏', 'outdoor', price=820)


def tea_parasol_bench():
    """红布茶席长凳与和纸油伞, a bench under a leaning parasol."""
    # low timber bench with red seat cushion and woven end aprons
    for x in (-.63, .63):
        box((x, 0, .28), (.13, .52, .56), 'hinoki', .035, seg=3)
        box((x, -.03, .45), (.18, .57, .08), 'walnut_dark', .024)
    box((0, 0, .57), (1.48, .61, .13), 'hinoki', .05, seg=3)
    box((0, -.015, .66), (1.33, .53, .16), 'lacquer_red', .075, seg=4)
    # seam piping and a small tea-knot at center
    curve([(-.58, -.29, .76), (0, -.31, .78), (.58, -.29, .76)], .014, 'washi_glow', 6, 3)
    ball((0, -.325, .75), (.11, .055, .1), 'bamboo_tan', n=9, k=6)
    # parasol pole rises at right and ends in a paper canopy
    rod((.55, .12, .67), (.88, .16, 2.05), .031, 'bamboo_tan', n=8)
    ring((.88, .16, 2.02), .46, .028, 'bamboo_tan', n=16, k=6)
    lathe((.88, .16, 2.02), [(0.06, 0), (.20, .08), (.43, .15), (.48, .19), (.39, .23)],
          'washi_glow', n=20)
    for i in range(8):
        a = i*pi/4
        rod((.88, .16, 2.06), (.88+.42*cos(a), .16+.42*sin(a), 2.12), .012, 'bamboo_tan', n=5)
    ball((.88, .16, 2.28), (.12, .12, .12), 'lacquer_red', n=10, k=6)
    finish('tea_parasol_bench', '红布茶席长凳与和纸油伞', 'outdoor', price=1460, interact='sit')


def bonsai_pine_stand():
    """室内迎客松盆景大座台 with a stout plinth, pot, and sculpted pine."""
    # stepped wooden pedestal with inset top
    box((0, 0, .13), (1.18, .82, .26), 'walnut_dark', .065, seg=3)
    box((0, 0, .30), (1.03, .7, .11), 'hinoki', .035, seg=3)
    box((0, 0, .38), (.9, .59, .07), 'tatami', .025)
    # stoneware bonsai dish and dark soil
    lathe((0, 0, .46), [(.35, 0), (.43, .035), (.43, .13), (.35, .17), (.22, .19)], 'stone_moss', n=20)
    lathe((0, 0, .555), [(.30, 0), (.33, .025), (.29, .05)], 'walnut_dark', n=20)
    # twisted trunk and layered pine pads
    rod((0, 0, .57), (.08, .02, 1.03), .055, 'walnut_dark', r2=.075, n=9)
    rod((.08, .02, 1.01), (-.13, .02, 1.25), .043, 'walnut_dark', r2=.025, n=8)
    rod((.08, .02, .94), (.31, -.02, 1.14), .037, 'walnut_dark', r2=.019, n=8)
    for p, s in [((-.13, .02, 1.3), (.56, .25, .25)), ((.18, .0, 1.22), (.66, .29, .26)),
                 ((.07, .02, 1.49), (.5, .25, .24)), ((-.12, .01, 1.65), (.34, .21, .23))]:
        ball(p, s, 'bamboo_green', n=12, k=7)
    for x, y in ((-.3, -.03), (.35, .04), (.02, .18)):
        ball((x, y, 1.36), (.075, .075, .075), 'bamboo_tan', n=8, k=5)
    finish('bonsai_pine_stand', '室内迎客松盆景大座台', 'decor', price=1780, support_top_y=.42)


def bamboo_floor_lamp():
    """竹编高脚和纸暖光落地灯 with a tall tripod and glowing woven shade."""
    # tripod feet flare outward from a bamboo stem
    for x, y in ((-.27, -.2), (.27, -.2), (0, .28)):
        rod((x, y, .06), (0, 0, 1.05), .035, 'bamboo_tan', r2=.025, n=8)
    cyl((0, 0, .97), .045, 1.86, 'bamboo_green', n=10)
    for z in (.32, .79, 1.27):
        ring((0, 0, z), .052, .012, 'bamboo_tan', n=10, k=5)
    # tall cylindrical washi shade with woven ribs
    lathe((0, 0, 1.68), [(.28, -.38), (.34, -.30), (.35, .30), (.28, .38)], 'washi_glow', n=20)
    for i in range(12):
        a = i*pi/6
        rod((.31*cos(a), .31*sin(a), 1.32), (.31*cos(a), .31*sin(a), 2.05), .012, 'bamboo_tan', n=5)
    ring((0, 0, 1.31), .31, .018, 'bamboo_tan', n=18, k=5)
    ring((0, 0, 2.05), .31, .018, 'bamboo_tan', n=18, k=5)
    ball((0, 0, 1.72), (.14, .14, .14), 'washi_glow', n=10, k=6)
    finish('bamboo_floor_lamp', '竹编高脚和纸暖光落地灯', 'lighting', price=1220)


def noren_frame():
    """靛蓝和风暖帘门框木架, a freestanding timber frame with split noren cloth."""
    # two rounded posts and an overhead lintel
    for x in (-.54, .54):
        box((x, 0, .92), (.14, .16, 1.84), 'walnut_dark', .045, seg=3)
        box((x, -.03, .17), (.27, .33, .18), 'hinoki', .05, seg=3)
    box((0, 0, 1.82), (1.24, .18, .17), 'walnut_dark', .05, seg=3)
    box((0, .02, 1.9), (1.03, .08, .09), 'hinoki', .025)
    # indigo curtain panels, each with a cream crest stripe
    for x in (-.32, 0, .32):
        box((x, -.105, 1.21), (.29, .035, 1.05), 'indigo_cloth', .026, seg=3)
        box((x, -.13, 1.61), (.27, .018, .10), 'washi_glow', .006)
        for z in (.82, .92):
            curve([(x-.13, -.14, z), (x, -.15, z-.05), (x+.13, -.14, z)], .012, 'washi_glow', 5, 2)
    # top hanging rings make the curtain read as an actual noren
    for x in (-.48, -.16, .16, .48):
        ring((x, -.11, 1.76), .045, .012, 'bamboo_tan', n=10, k=5)
    finish('noren_frame', '靛蓝和风暖帘门框木架', 'partition', price=1680)


def onsen_bench():
    """桧木温泉更衣长板凳 with slatted hinoki seat and towel roll."""
    # sturdy slatted frame
    for x in (-.62, .62):
        for y in (-.2, .2):
            box((x, y, .25), (.13, .13, .5), 'hinoki', .03, seg=3)
    box((0, 0, .53), (1.42, .56, .12), 'hinoki', .045, seg=3)
    for x in (-.5, -.25, 0, .25, .5):
        box((x, -.02, .62), (.19, .5, .06), 'bamboo_tan', .018)
    # lower support rails and a folded indigo towel
    rod((-.62, -.2, .2), (.62, -.2, .2), .025, 'walnut_dark', n=7)
    rod((-.62, .2, .2), (.62, .2, .2), .025, 'walnut_dark', n=7)
    box((.35, -.22, .72), (.42, .22, .12), 'indigo_cloth', .035, seg=3)
    for z in (.69, .75):
        rod((.15, -.34, z), (.55, -.34, z), .012, 'washi_glow', n=6)
    finish('onsen_bench', '桧木温泉更衣长板凳', 'bathroom', price=1120, interact='sit', support_top_y=.65)


def build():
    kotatsu_table()
    bamboo_fence()
    tea_parasol_bench()
    bonsai_pine_stand()
    bamboo_floor_lamp()
    noren_frame()
    onsen_bench()
