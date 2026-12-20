"""Zen bamboo ground furniture, hand-built silhouettes 01-08."""
from kit import *

SERIES_LABEL = '日式温泉与和风竹林'


def hinoki_bath():
    # Broad cedar tub, three visible binding hoops, clear water and bath scoop.
    lathe((0, 0, .38), [(0.67, -.38), (.73, -.32), (.76, -.16), (.76, .28), (.68, .40)], 'hinoki', 28)
    for z in (-.20, .14, .37):
        ring((0, 0, z), .735, .028, 'bamboo_tan', n=30, k=6)
    lathe((0, 0, .43), [(0.02, 0), (.57, .02), (.65, .055), (.64, .09)], 'water_clear', 30)
    ring((0, 0, .50), .57, .018, 'water_clear', n=28, k=5)
    # Rim planks and a small wooden bath scoop resting across the front.
    for x in (-.48, -.24, 0, .24, .48):
        box((x, -.67, .43), (.205, .105, .045), 'hinoki', .018, seg=2)
    rod((.38, -.72, .54), (.72, -.74, .68), .025, 'bamboo_tan', n=8)
    ball((.76, -.75, .70), (.14, .10, .035), 'hinoki', n=10, k=5)
    # steam curls make the hot-water reading unmistakable.
    for x in (-.22, .05, .28):
        curve([(x, .02, .53), (x-.06, .01, .69), (x+.04, .01, .82), (x-.02, .01, .96)], .022, 'washi_glow', 7, 3)
    finish('hinoki_bath', '桧木热气温泉泡澡木桶', 'bath', price=2600, interact='sit')


def rock_garden():
    # Low cedar tray with raked pale sand and three mossy stones.
    box((0, 0, .07), (1.55, 1.05, .14), 'walnut_dark', .045, seg=3)
    box((0, 0, .155), (1.38, .88, .06), 'linen_oat', .025)
    for y in (-.29, -.15, -.01, .13, .27):
        curve([(-.59, y, .195), (-.30, y+.055, .205), (0, y-.04, .205), (.30, y+.055, .205), (.59, y, .195)], .012, 'stone_moss', 5, 3)
    ball((-.38, .02, .29), (.34, .25, .30), 'stone_moss', n=14, k=8)
    ball((.08, -.12, .28), (.26, .22, .25), 'stone_moss', n=14, k=8)
    ball((.39, .16, .24), (.21, .18, .20), 'stone_moss', n=14, k=8)
    for p in ((-.42, .02, .43), (.08, -.12, .40), (.39, .16, .34)):
        ring(p, .08, .012, 'moss_glow', n=12, k=5)
    finish('rock_garden', '青石枯山水砂纹微景箱', 'garden', price=1400)


def stone_lantern():
    # Tiered Japanese garden lantern with hexagonal light chamber and finial.
    box((0, 0, .10), (.70, .58, .20), 'stone_moss', .06, seg=3)
    box((0, 0, .27), (.49, .43, .15), 'stone_moss', .035, seg=3)
    lathe((0, 0, .70), [(.16, .34), (.16, .92), (.21, 1.00)], 'stone_moss', 6)
    # Six-sided chamber has a warm inset face and thick cap.
    cyl((0, -.01, 1.02), .34, .31, 'stone_moss', n=6)
    cyl((0, -.185, 1.04), .19, .018, 'washi_glow', n=6, rot=(pi/2, 0, 0))
    lathe((0, 0, 1.23), [(.39, 1.18), (.43, 1.25), (.24, 1.34)], 'stone_moss', 6)
    lathe((0, 0, 1.43), [(.13, 1.34), (.10, 1.45), (.055, 1.55)], 'stone_moss', 8)
    ball((0, 0, 1.60), (.16, .16, .13), 'stone_moss', n=12, k=7)
    finish('stone_lantern', '日式六角雕花庭院石灯笼', 'garden', price=1900)


def shishi_odoshi():
    # Blue-gray basin, angled bamboo tube, pivot and a curved splash stream.
    lathe((0, 0, .16), [(.34, .04), (.46, .10), (.52, .18), (.48, .26)], 'stone_moss', 24)
    lathe((0, 0, .30), [(.06, .27), (.35, .29), (.40, .33)], 'water_clear', 24)
    rod((.02, .05, .37), (.30, .13, 1.03), .105, 'bamboo_tan', r2=.075, n=12)
    ring((.16, .09, .67), .108, .014, 'bamboo_green', n=14, k=5, rot=(0, .35, 0))
    rod((.02, .05, .40), (.02, .05, .86), .028, 'bamboo_green', n=8)
    rod((-.13, .05, .77), (.17, .05, .77), .022, 'walnut_dark', n=8)
    ball((.23, .13, 1.00), (.12, .12, .10), 'bamboo_tan', n=10, k=6)
    curve([(.31, .13, .86), (.38, .12, .70), (.43, .10, .52), (.45, .06, .36)], .018, 'water_clear', 7, 4)
    for x in (-.16, .0, .16):
        leaf((x, .19, .25), (x+.04, .21, .45), .09, 'bamboo_green')
    finish('shishi_odoshi', '流水竹筒惊鹿青石水钵', 'garden', price=1600)


def chabudai_table():
    # Low tea table, broad rounded top with four splayed legs and inlaid tatami mat.
    for x in (-.56, .56):
        for y in (-.34, .34):
            rod((x*.82, y*.82, .02), (x, y, .39), .055, 'hinoki', r2=.075, n=10)
    box((0, 0, .39), (1.35, .84, .12), 'walnut_dark', .065, seg=3)
    box((0, 0, .46), (1.20, .70, .025), 'tatami', .012)
    for x in (-.52, -.26, 0, .26, .52):
        rod((x, -.34, .478), (x, .34, .478), .008, 'bamboo_tan', n=5)
    for y in (-.25, 0, .25):
        rod((-.60, y, .481), (.60, y, .481), .007, 'bamboo_tan', n=5)
    finish('chabudai_table', '和风低矮实木茶道方桌', 'living', price=1700, support_top_y=.48)


def zaisu_chair():
    # Floor zaisu with indigo cushion and a shaped low back frame.
    box((0, -.02, .13), (.66, .59, .16), 'hinoki', .05, seg=3)
    box((0, -.03, .245), (.58, .52, .12), 'indigo_cloth', .075, seg=4)
    box((0, .245, .72), (.63, .105, .92), 'hinoki', .04, seg=3, rot=(-.12, 0, 0))
    box((0, .182, .72), (.48, .045, .70), 'indigo_cloth', .025, seg=3, rot=(-.12, 0, 0))
    for x in (-.24, .24):
        rod((x, .18, .34), (x, .28, 1.13), .018, 'bamboo_tan', n=7)
    for z in (.47, .71, .95):
        rod((-.28, .17, z), (.28, .17, z), .018, 'hinoki', n=7)
    finish('zaisu_chair', '和风靛蓝坐垫无腿靠背椅', 'living', price=1250, interact='sit')


def shoji_screen():
    # Three folding panels, dark wood grid and translucent washi infill.
    for i, x in enumerate((-1.0, 0, 1.0)):
        ang = (-.12 if i == 0 else .12 if i == 2 else 0)
        box((x, 0, 1.02), (.92, .075, 1.96), 'walnut_dark', .028, seg=3, rot=(0, ang, 0))
        box((x, -.045, 1.02), (.77, .025, 1.72), 'washi_glow', .012, seg=2, rot=(0, ang, 0))
        for z in (.30, .72, 1.14, 1.56):
            rod((x-.37, -.07, z), (x+.37, -.07, z), .018, 'walnut_dark', n=6)
        for xx in (-.24, 0, .24):
            rod((x+xx, -.075, .18), (x+xx, -.075, 1.86), .016, 'bamboo_tan', n=6)
    rod((-1.46, .03, .09), (1.46, .03, .09), .032, 'walnut_dark', n=8)
    finish('shoji_screen', '和纸木格三折障子屏风', 'decor', price=2200)


def kaidan_tansu():
    # Staircase tansu: three ascending drawer blocks with brass pulls.
    blocks = [(-.52, .28, .58, .72, .45), (0, .49, .58, .72, .92), (.52, .70, .58, .72, 1.39)]
    for x, z, w, d, h in blocks:
        box((x, z*.0, z/2), (w, d, z), 'walnut_dark', .035, seg=3)
        box((x, -.37, z-.07), (w*.82, .045, .30), 'hinoki', .018)
        for zz in (z-.15, z+.05):
            rod((x-.16, -.405, zz), (x+.16, -.405, zz), .012, 'bamboo_tan', n=6)
        ball((x, -.43, z-.05), (.052, .038, .052), 'gold_antique', n=8, k=5)
    box((0, .02, .05), (1.72, .82, .10), 'hinoki', .03)
    finish('kaidan_tansu', '阶梯式日式原木箪笥柜', 'storage', price=2450, support_top_y=1.41)


def build():
    hinoki_bath()
    rock_garden()
    stone_lantern()
    shishi_odoshi()
    chabudai_table()
    zaisu_chair()
    shoji_screen()
    kaidan_tansu()
