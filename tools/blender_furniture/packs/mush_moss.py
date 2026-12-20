"""Mush Moss forest fantasy furniture. Hand-authored low-poly sculpt pack."""
from math import cos, pi, sin, tau

from kit import *
import core

# The shared palette exposes the semantic colors used by existing packs. These
# series-specific names keep the sculpt readable while still producing the
# required ac_* material slots without changing shared core files.
core.PALETTE.update({
    'wood_dark': core.PALETTE['walnut'], 'wood_warm': core.PALETTE['oak'],
    'foliage_green': core.PALETTE['green'], 'foliage_light': core.PALETTE['sage'],
    'glass_clear': core.PALETTE['glass'], 'water_clear': core.PALETTE['glass'],
    'acorn_brown': core.PALETTE['cocoa'], 'pastry_golden': core.PALETTE['pastry'],
})

SERIES_LABEL = '森林蘑菇与发光苔藓'
FRONT = (pi / 2, 0, 0)
PAIR = (-1, 1)


def shroom(x, y, z, s=1.0, cap='mush_red', stem='mush_cream', glow=False):
    """A plump mushroom with a domed cap and a few contrasting gills/spots."""
    cyl((x, y, z + .16*s), .105*s, .32*s, stem, 14)
    lathe((x, y, z + .34*s), [(0.02*s, 0), (.18*s, .02*s), (.27*s, .10*s),
          (.25*s, .16*s), (.13*s, .22*s)], cap, 20, aspect=.9)
    for a in (0.2, 1.8, 3.4, 5.0):
        ball((x + .16*s*cos(a), y - .18*s, z + .43*s + .06*s*sin(a)),
             (.045*s, .025*s, .05*s), 'mush_cream' if cap == 'mush_red' else 'moss_glow', n=8, k=5)


def moss_tuft(x, y, z, s=.18, m='moss_glow'):
    for i in range(4):
        a = i * tau / 4
        curve([(x, y, z), (x + .04*s*cos(a), y + .04*s*sin(a), z + .10*s),
               (x + .14*s*cos(a), y + .14*s*sin(a), z + .20*s)], .018*s, m, 5)


def stump(p, r, h, m='wood_dark'):
    lathe(p, [(r*.94, 0), (r, .04), (r*.90, h*.75), (r*.82, h)], m, 18, aspect=.9)
    ring((p[0], p[1], p[2] + h + .01), r*.72, .018, 'wood_warm', n=20)
    ring((p[0], p[1], p[2] + h + .018), r*.46, .012, 'acorn_brown', n=18)


def cap_cluster(cx, cy, z, count=3, spread=.22, glow=False):
    for i in range(count):
        a = i*tau/count + .2
        shroom(cx + spread*cos(a), cy + spread*sin(a), z,
               .72 + .18*(i % 2), 'moss_glow' if glow and i % 2 else 'mush_red',
               'mush_cream', glow and i % 2 == 0)


def tall_lamp():
    stump((0, 0, 0), .24, .54)
    rod((0, 0, .50), (0, 0, 1.48), .055, 'wood_dark', .038, 10)
    lathe((0, 0, 1.44), [(.09, 0), (.30, .08), (.39, .19), (.32, .26), (.12, .31)], 'moss_glow', 24, aspect=.92)
    ring((0, 0, 1.50), .26, .018, 'washi_glow', n=24)
    for a in range(0, 360, 45):
        ball((.23*cos(a*pi/180), -.25, 1.55+.04*sin(a*pi/180)), (.05, .028, .05), 'mush_cream', n=8, k=5)
    moss_tuft(-.16, -.04, .52, .8)
    finish('mush_tall_lamp', '动森经典发光高脚蘑菇落地灯', 'light', 'floor', 1680, 'toggle_light')


def giant_parasol():
    cyl((0, 0, .06), .31, .12, 'wood_dark', 18)
    rod((0, 0, .10), (0, 0, 1.60), .035, 'wood_warm', .025, 10)
    lathe((0, 0, 1.55), [(0.02, 0), (.52, .07), (.78, .18), (.80, .25)], 'mush_red', 28, aspect=.96, pleats=.04)
    for a in range(0, 360, 45):
        ball((.46*cos(a*pi/180), -.45, 1.67), (.105, .04, .10), 'mush_cream', n=8, k=5)
    finish('mush_giant_parasol', '红白斑点巨型蘑菇遮阳伞', 'outdoor', 'floor', 1320)


def low_table():
    stump((0, 0, 0), .50, .40, 'wood_warm')
    lathe((0, 0, .42), [(0.03, 0), (.46, .05), (.58, .12), (.52, .20)], 'mush_red', 24, aspect=.94)
    ring((0, 0, .55), .44, .025, 'mush_cream', n=24)
    for a in range(0, 360, 60):
        ball((.30*cos(a*pi/180), -.30, .55), (.09, .035, .09), 'mush_cream', n=8, k=5)
    finish('mush_low_table', '圆润大蘑菇菌盖矮圆桌', 'living', 'floor', 980, support_top_y=.56)


def low_stool():
    for a in range(0, 360, 120):
        rod((.22*cos(a*pi/180), .22*sin(a*pi/180), .03), (0, 0, .28), .055, 'wood_dark', .038, 8)
    lathe((0, 0, .30), [(.05, 0), (.29, .05), (.35, .16), (.28, .23)], 'mush_red', 22, aspect=.9)
    for a in (0, 2, 4):
        ball((.18*cos(a*pi/3), -.19, .38), (.06, .03, .06), 'mush_cream', n=8, k=5)
    finish('mush_low_stool', '胖乎乎红白斑点蘑菇矮凳', 'living', 'floor', 640, 'sit')


def log_bench():
    for y in (-.25, .25):
        curve([(-.76, y, .26), (-.30, y+.04, .42), (.30, y-.02, .33), (.78, y, .39)], .14, 'wood_dark', 9)
    box((0, 0, .47), (1.74, .66, .20), 'wood_warm', .08, seg=3)
    for x in (-.55, 0, .55):
        moss_tuft(x, -.31, .55, .8)
    cap_cluster(-.46, -.02, .53, 3, .13, True)
    finish('mush_log_bench', '荧光苔藓与菇群原木横倒树干椅', 'living', 'floor', 1540, 'sit')


def cluster_partition():
    for x, h in ((-.62, 1.35), (-.21, 1.58), (.22, 1.40), (.62, 1.70)):
        rod((x, 0, .04), (x, .02, h), .055, 'wood_dark', .08, 9)
        lathe((x, 0, h), [(.04, 0), (.21, .05), (.30, .16), (.24, .23)], 'mush_red' if x < 0 else 'moss_glow', 18)
        ball((x, -.18, h+.11), (.065, .035, .065), 'mush_cream', n=8, k=5)
    box((0, .04, .72), (1.52, .10, .08), 'wood_warm', .03)
    for x in (-.5, 0, .5):
        leaf((x, -.06, .55), (x+.15, -.08, .95), .15, 'foliage_green')
    finish('mush_cluster_partition', '森林蘑菇菌落多层隔断屏风', 'room_divider', 'floor', 1850)


def hollow_tree_shelf():
    arch((0, .04, .02), 1.28, 1.72, .30, 'wood_dark', .30)
    box((0, -.12, .24), (1.08, .38, .07), 'wood_warm', .02)
    for z in (.58, .92, 1.26):
        box((0, -.12, z), (1.04, .38, .065), 'wood_warm', .02)
        moss_tuft(-.43, -.28, z+.04, .6)
    for x in (-.30, .28):
        shroom(x, -.30, .34, .6, 'mush_red')
    finish('mush_hollow_tree_shelf', '树洞镂空原木精灵大书架', 'study', 'floor', 2260)


def canopy_bed():
    box((0, 0, .18), (1.60, 2.02, .30), 'wood_dark', .09)
    box((0, -.05, .39), (1.47, 1.86, .18), 'moss_glow', .09)
    for x in (-.72, .72):
        for y in (-.84, .84):
            rod((x, y, .30), (x*1.04, y*1.02, 1.85), .036, 'wood_warm', .05, 8)
    for y in (-.82, .82):
        curve([(-.76, y, 1.72), (-.35, y-.05, 1.92), (.35, y+.05, 1.92), (.76, y, 1.72)], .045, 'foliage_green', 7)
    box((0, .83, 1.50), (1.52, .06, .72), 'foliage_light', .04)
    for x in (-.45, 0, .45): leaf((x, -.82, 1.56), (x+.18, -.85, 1.90), .17, 'foliage_green')
    finish('mush_forest_canopy_bed', '柔软青苔与树叶篷顶精灵木床', 'bedroom', 'floor', 2720, 'lie')


def ruined_arch():
    arch((0, .05, .03), 1.48, 1.72, .32, 'stone_moss', .42)
    arch((0, -.13, .05), 1.22, 1.48, .08, 'stone', .22)
    for p in ((-.58, -.18, .50), (.58, -.18, .72), (-.46, -.18, 1.17), (.44, -.18, 1.38)):
        moss_tuft(*p, .8)
    shroom(-.52, -.30, .04, .56, 'mush_red')
    shroom(.50, -.30, .04, .42, 'moss_glow', 'mush_cream')
    finish('mush_ruined_moss_arch', '青苔覆盖古老遗迹石拱门', 'decor', 'floor', 2140)


def ruined_pillar():
    lathe((0, 0, .02), [(.27, 0), (.32, .10), (.27, .70), (.22, .92)], 'stone_moss', 18)
    lathe((0, 0, .91), [(.20, 0), (.33, .08), (.37, .15), (.31, .22)], 'stone', 18)
    for a in (0, 2, 4): moss_tuft(.20*cos(a*pi/3), .20*sin(a*pi/3), .30+.12*a, .9)
    finish('mush_ruined_pillar', '发光苔藓缠绕断柱石台', 'display', 'floor', 1280, support_top_y=1.12)


def glowing_boulder():
    ball((0, 0, .36), (1.18, .86, .72), 'stone_moss', n=18, k=10)
    for p in ((-.35, -.39, .45), (.0, -.42, .64), (.36, -.38, .48)):
        moss_tuft(*p, 1.1)
    for x in (-.32, .2):
        shroom(x, -.36, .50, .45, 'moss_glow', 'mush_cream')
    finish('mush_glowing_moss_boulder', '荧光发光青苔大石块座椅', 'living', 'floor', 1190, 'sit')


def glowing_pond():
    ring((0, 0, .08), .70, .10, 'stone_moss', n=28)
    lathe((0, 0, .07), [(0.01, 0), (.57, .02), (.67, .05)], 'water_clear', 28, aspect=.82)
    for x, y in ((-.45, -.28), (.4, -.2), (.25, .3), (-.2, .35)):
        ball((x, y, .14), (.20, .14, .12), 'stone', n=10, k=6)
        moss_tuft(x, y-.05, .18, .6)
    shroom(.05, -.18, .08, .44, 'moss_glow')
    finish('mush_glowing_pond', '森林荧光苔藓泉眼魔法小水池', 'outdoor', 'floor', 1480)


def moss_jar_shelf():
    box((0, 0, .12), (1.24, .44, .24), 'wood_dark', .05)
    box((0, .12, .90), (1.28, .10, 1.68), 'wood_warm', .05)
    for x in (-.42, 0, .42):
        cyl((x, -.18, .60), .18, .48, 'glass', 20)
        ring((x, -.18, .84), .18, .016, 'wood_warm', n=20)
        moss_tuft(x, -.18, .40, .9)
    box((0, -.02, 1.75), (1.36, .48, .09), 'wood_dark', .03)
    finish('mush_moss_jar_shelf', '巨型发光苔藓玻璃缸展示柜', 'display', 'floor', 2480)


def acorn_cabinet():
    lathe((0, 0, .06), [(.48, 0), (.55, .11), (.52, .85), (.40, 1.24)], 'wood_warm', 22, aspect=.75)
    lathe((0, -.02, 1.24), [(.40, 0), (.46, .12), (.34, .30), (.02, .38)], 'acorn_brown', 22, aspect=.78)
    for x in (-.20, .20):
        box((x, -.36, .60), (.31, .05, .58), 'wood_dark', .02)
        ring((x, -.40, .61), .045, .012, 'gold', n=12)
    finish('mush_acorn_cabinet', '大橡果造型森林储物木柜', 'storage', 'floor', 2380, support_top_y=1.26)


def stump_table():
    stump((0, 0, 0), .58, .48, 'wood_dark')
    lathe((0, 0, .49), [(.02, 0), (.50, .04), (.57, .10), (.50, .16)], 'wood_warm', 24, aspect=.85)
    for r in (.23, .38): ring((0, 0, .59), r, .012, 'acorn_brown', n=24)
    for x in (-.22, .22): shroom(x, -.33, .58, .33, 'mush_red')
    finish('mush_stump_table', '枯木树桩雕刻自然茶几', 'living', 'floor', 1040, support_top_y=.60)


def forest_rug():
    lathe((0, 0, .025), [(0.01, 0), (.82, .03), (.88, .06)], 'moss_glow', 32, aspect=.72)
    ring((0, 0, .07), .72, .035, 'wood_dark', n=32)
    for a in range(0, 360, 90):
        shroom(.48*cos(a*pi/180), .34*sin(a*pi/180), .08, .34, 'mush_red', 'mush_cream')
    for a in range(0, 360, 90): leaf((.15*cos(a*pi/180), .11*sin(a*pi/180), .10),
                                      (.3*cos(a*pi/180), .24*sin(a*pi/180), .18), .08, 'foliage_green')
    finish('mush_forest_rug', '荧光菌丝与红蘑菇森林圆地毯', 'living', 'floor', 860)


def branch_mirror():
    for side in PAIR:
        curve([(side*.43, 0, .03), (side*.65, .06, .40), (side*.52, .04, .82), (side*.38, .08, 1.30)], .045, 'wood_dark', 8)
    ring((0, -.02, .86), .40, .055, 'wood_warm', FRONT, n=28)
    cyl((0, -.09, .86), .34, .025, 'glass_clear', 28, FRONT)
    for p in ((-.42, -.12, .42), (.42, -.12, .58), (-.32, -.12, 1.26)):
        leaf(p, (p[0]*.55, p[1]-.04, p[2]+.18), .12, 'foliage_light')
    finish('mush_branch_mirror', '螺旋树枝藤蔓落地全身镜', 'bedroom', 'floor', 1760)


def fairy_desk():
    stump((-.55, .08, 0), .22, .64)
    stump((.55, .08, 0), .22, .64)
    box((0, 0, .70), (1.46, .62, .16), 'wood_warm', .06)
    box((0, .26, 1.02), (1.38, .09, .58), 'wood_dark', .04)
    for x in (-.48, 0, .48):
        box((x, -.33, .71), (.28, .035, .29), 'moss_glow', .025)
        ring((x, -.36, .71), .05, .012, 'wood_warm', n=12)
    leaf((-.5, -.33, 1.17), (-.25, -.38, 1.33), .15, 'foliage_green')
    finish('mush_fairy_desk', '巨型树桩雕花精灵写字桌', 'study', 'floor', 2180, support_top_y=.78)


def vine_swing():
    box((0, .04, .08), (1.32, .54, .12), 'wood_warm', .05)
    for x in (-.48, .48):
        curve([(x, .10, .13), (x*.9, .12, .65), (x*.75, .10, 1.38)], .025, 'foliage_green', 8)
    box((0, 0, .18), (1.08, .62, .12), 'wood_dark', .05)
    for x in (-.4, 0, .4): leaf((x, -.32, .30), (x+.12, -.36, .52), .13, 'foliage_light')
    finish('mush_vine_swing', '苔藓与蕨类双人树藤秋千椅', 'living', 'floor', 1880, 'sit')


def branch_coat_rack():
    stump((0, 0, 0), .22, .30)
    curve([(0, 0, .28), (0, .02, .92), (-.28, .05, 1.45), (-.56, .02, 1.62)], .055, 'wood_dark', 8)
    curve([(0, 0, .74), (.32, .04, 1.08), (.50, .04, 1.23)], .038, 'wood_warm', 8)
    for x, z in ((-.55, 1.62), (.50, 1.23), (-.18, 1.38)):
        ball((x, -.04, z), (.12, .10, .13), 'acorn_brown', n=10, k=6)
        shroom(x+.07, -.12, z+.01, .24, 'mush_red')
    finish('mush_branch_coat_rack', '森林松果与蘑菇原木衣帽架', 'storage', 'floor', 1320)


def firefly_stump_lamp():
    stump((0, 0, 0), .36, .74)
    for a in (0, 2, 4):
        rod((0, 0, .58), (.38*cos(a*pi/3), .38*sin(a*pi/3), 1.25), .025, 'wood_dark', .012, 8)
        ball((.38*cos(a*pi/3), .38*sin(a*pi/3), 1.26), (.10, .10, .10), 'washi_glow', n=12, k=7)
    moss_tuft(-.18, -.22, .72, 1.2)
    finish('mush_firefly_stump_lamp', '发光魔法萤火虫大树桩灯柱', 'light', 'floor', 1580, 'toggle_light')


def fairy_treehouse():
    stump((0, 0, 0), .38, .62)
    box((0, 0, .86), (1.0, .78, .55), 'wood_warm', .08)
    arch((0, -.40, .68), .42, .55, .06, 'wood_dark')
    for x in (-.38, .38): rod((x, .28, 1.08), (x, .28, 1.66), .035, 'wood_dark', .02, 8)
    box((0, .24, 1.62), (1.0, .72, .08), 'foliage_green', .04)
    shroom(-.35, -.43, .62, .30, 'mush_red')
    shroom(.35, -.43, .62, .26, 'moss_glow')
    finish('mush_fairy_treehouse', '森林精灵迷你双层树屋落地摆件', 'decor', 'floor', 1960)


def moss_jar():
    cyl((0, 0, .22), .25, .44, 'glass_clear', 20)
    ring((0, 0, .45), .25, .02, 'wood_warm', n=20)
    cyl((0, 0, .50), .12, .08, 'wood_dark', 16)
    moss_tuft(0, -.01, .12, 1.1)
    shroom(-.10, -.08, .12, .28, 'moss_glow')
    finish('mush_glowing_moss_jar', '软木塞发光苔藓玻璃魔药瓶', 'decor', 'tabletop', 520)


def glow_cluster_lamp():
    for x, y, s in ((-.20, 0, .75), (0, .04, 1.0), (.20, 0, .68)):
        shroom(x, y, .05, s, 'moss_glow', 'mush_cream')
    box((0, .08, .06), (.68, .32, .08), 'wood_dark', .03)
    finish('mush_glow_cluster_lamp', '三朵发光蓝绿迷你菌菇夜灯', 'light', 'tabletop', 760, 'toggle_light')


def mushroom_teapot():
    ball((0, 0, .25), (.62, .50, .43), 'mush_cream', n=16, k=9)
    lathe((0, 0, .47), [(0.03, 0), (.25, .04), (.34, .10)], 'mush_red', 20, aspect=.9)
    for a in (-.6, .6): ball((.15*a, -.02, .52), (.06, .04, .06), 'mush_cream', n=8, k=5)
    curve([(.29, 0, .30), (.52, .05, .38), (.50, .04, .56), (.28, 0, .56)], .035, 'mush_red', 7)
    curve([(-.30, .02, .40), (-.51, .04, .40), (-.51, .04, .22), (-.29, .02, .18)], .035, 'mush_red', 7)
    finish('mush_mushroom_teapot', '红白斑点蘑菇造型陶瓷茶壶', 'kitchen', 'tabletop', 680)


def firefly_lantern():
    cyl((0, 0, .14), .23, .10, 'wood_dark', 16)
    cyl((0, 0, .40), .18, .48, 'glass_clear', 20)
    ring((0, 0, .17), .19, .02, 'wood_warm', n=20)
    ring((0, 0, .65), .19, .02, 'wood_warm', n=20)
    curve([(-.18, 0, .66), (-.30, 0, .90), (0, 0, 1.02), (.30, 0, .90), (.18, 0, .66)], .022, 'wood_dark', 7)
    for x, z in ((-.08, .38), (.10, .50), (.03, .28)):
        ball((x, -.18, z), (.055, .035, .055), 'washi_glow', n=8, k=5)
    finish('mush_firefly_lantern', '玻璃罩萤火虫闪烁提灯', 'light', 'tabletop', 720, 'toggle_light')


def acorn_basket():
    lathe((0, 0, .05), [(.24, 0), (.38, .06), (.42, .28), (.32, .40)], 'straw', 20, aspect=.78)
    curve([(-.35, 0, .28), (-.40, .02, .64), (0, .04, .82), (.40, .02, .64), (.35, 0, .28)], .028, 'wood_warm', 8)
    for x, y, z in ((-.18, -.05, .38), (.08, -.10, .35), (.18, .10, .40)):
        ball((x, y, z), (.16, .14, .20), 'acorn_brown', n=10, k=6)
    shroom(-.08, -.18, .12, .27, 'mush_red')
    finish('mush_acorn_basket', '迷你松果与橡果藤编秋收篮', 'decor', 'tabletop', 540)


def mini_cottage():
    box((0, 0, .24), (.64, .54, .48), 'wood_warm', .06)
    shape((0, 0, .48), [(-.40, 0), (0, .35), (.40, 0)], .58, 'mush_red')
    arch((0, -.29, .08), .20, .34, .035, 'wood_dark')
    box((-.22, -.30, .30), (.11, .04, .12), 'washi_glow', .015)
    box((.22, -.30, .30), (.11, .04, .12), 'washi_glow', .015)
    moss_tuft(-.27, -.30, .04, .7); moss_tuft(.28, -.30, .04, .7)
    finish('mush_mini_fairy_cottage', '苔藓石头上的迷你森林精灵屋', 'decor', 'tabletop', 580)


def incense_house():
    box((0, 0, .18), (.50, .46, .36), 'terracotta_warm', .05)
    shape((0, 0, .38), [(-.32, 0), (0, .30), (.32, 0)], .46, 'mush_red')
    for x in (-.14, .14): box((x, -.24, .25), (.09, .03, .11), 'mush_cream', .01)
    curve([(0, 0, .60), (.04, .02, .74), (-.04, .04, .86)], .018, 'washi_glow', 7)
    finish('mush_incense_house', '蘑菇造型陶瓷小香薰炉', 'decor', 'tabletop', 470)


def berry_platter():
    lathe((0, 0, .04), [(0.02, 0), (.43, .03), (.52, .08)], 'foliage_green', 24, aspect=.8)
    for x, y, z, m in ((-.22, -.12, .14, 'berry'), (.0, -.05, .15, 'orange'), (.22, -.06, .13, 'acorn_brown'),
                       (-.10, .16, .15, 'berry'), (.15, .18, .14, 'pastry')):
        ball((x, y, z), (.16, .14, .14), m, n=10, k=6)
    for x in (-.30, .28): leaf((x, .02, .09), (x*.7, .10, .18), .12, 'foliage_light')
    finish('mush_berry_nut_platter', '树叶托盘上的森林浆果与坚果', 'kitchen', 'tabletop', 430)


def crystal_cluster():
    ball((0, 0, .14), (.58, .40, .22), 'stone_moss', n=12, k=7)
    for x, y, z, s in ((-.25, -.08, .38, .42), (0, .04, .53, .55), (.26, -.02, .40, .35)):
        shape((x, y, z), [(-.09*s, 0), (-.04*s, .30*s), (0, .56*s), (.08*s, .26*s), (.10*s, 0)], .10*s, 'moss_glow')
    moss_tuft(-.34, -.10, .22, .9)
    finish('mush_crystal_moss_cluster', '发光荧光水晶与青苔石簇', 'decor', 'tabletop', 650)


def stump_clock():
    stump((0, 0, .02), .34, .16, 'wood_dark')
    cyl((0, -.15, .24), .27, .055, 'wood_warm', 24, FRONT)
    ring((0, -.19, .24), .22, .018, 'acorn_brown', FRONT, n=24)
    for a in range(0, 360, 45): ball((.18*cos(a*pi/180), -.21, .24+.18*sin(a*pi/180)), (.025, .018, .025), 'mush_cream', n=6, k=4)
    rod((0, -.22, .24), (.10, -.23, .34), .012, 'wood_dark', n=6)
    rod((0, -.22, .24), (-.02, -.23, .13), .009, 'wood_dark', n=6)
    finish('mush_stump_clock', '树桩切面年轮造型桌面小钟', 'decor', 'tabletop', 490)


def hedgehog():
    ball((0, 0, .25), (.62, .40, .42), 'cocoa', n=14, k=8)
    ball((.27, -.18, .27), (.26, .22, .27), 'cream', n=12, k=7)
    for x in (-.12, .12): ball((.30+x, -.37, .37), (.04, .025, .04), 'dark', n=8, k=5)
    for x in (-.22, .22): ball((x, -.12, .06), (.12, .12, .08), 'dark', n=8, k=5)
    shroom(-.23, -.28, .08, .24, 'mush_red')
    finish('mush_hedgehog_figurine', '胖嘟嘟森林刺猬与小蘑菇陶偶', 'decor', 'tabletop', 560)


def botanical_grimoire():
    box((0, 0, .15), (.64, .46, .12), 'wood_dark', .025)
    box((0, -.02, .23), (.58, .40, .08), 'mush_cream', .018)
    ring((0, -.23, .24), .10, .012, 'gold', FRONT, n=18)
    leaf((-.18, -.24, .25), (-.02, -.27, .32), .09, 'foliage_green')
    cyl((.28, -.25, .20), .13, .02, 'glass_clear', 18, FRONT)
    ring((.28, -.27, .20), .13, .012, 'wood_warm', FRONT, n=18)
    rod((.22, -.28, .18), (.36, -.28, .31), .012, 'wood_dark', n=6)
    finish('mush_botanical_grimoire', '树皮精装魔法草药古书与放大镜', 'study', 'tabletop', 620)


def moss_snail_dish():
    lathe((0, 0, .03), [(0.02, 0), (.40, .03), (.46, .08)], 'foliage_light', 24, aspect=.72)
    ball((.08, -.04, .14), (.30, .22, .18), 'moss', n=14, k=8)
    ring((.08, -.15, .17), .11, .025, 'moss_glow', n=18)
    curve([(.22, -.02, .14), (.38, -.07, .15), (.43, -.06, .25)], .028, 'moss', 7)
    ball((.44, -.08, .26), (.07, .06, .08), 'moss', n=8, k=5)
    for x in (.42, .47): rod((x, -.13, .29), (x, -.18, .35), .008, 'dark', n=5)
    finish('mush_moss_snail_dish', '迷你青苔蜗牛与露珠荷叶盘', 'decor', 'tabletop', 450)


def cream_soup():
    lathe((0, 0, .04), [(0.02, 0), (.32, .05), (.39, .15), (.34, .24)], 'mush_cream', 24, aspect=.85)
    lathe((0, 0, .25), [(0.02, 0), (.29, .03), (.31, .06)], 'butter_yellow', 22, aspect=.9)
    ball((.38, .02, .18), (.23, .18, .12), 'pastry_golden', n=12, k=7)
    shroom(-.12, -.12, .20, .24, 'mush_red')
    for x in (-.18, .05, .20): curve([(x, -.05, .31), (x+.03, -.05, .43), (x-.01, -.04, .52)], .012, 'washi_glow', 6)
    finish('mush_cream_soup_bowl', '奶油蘑菇浓汤热腾腾面包碗', 'kitchen', 'tabletop', 520)


def glowing_orb():
    ring((0, 0, .24), .25, .025, 'wood_dark', n=24)
    ball((0, 0, .27), (.40, .40, .40), 'moss_glow', n=18, k=10)
    ring((0, 0, .27), .22, .014, 'washi_glow', n=24)
    for a in (0, 2, 4): moss_tuft(.16*cos(a*pi/3), .16*sin(a*pi/3), .31, .55)
    finish('mush_glowing_orb', '荧光苔藓迷你发光圆球摆件', 'light', 'tabletop', 560, 'toggle_light')


def sleeping_fox():
    ball((0, 0, .22), (.58, .36, .30), 'orange', n=14, k=8)
    ball((-.22, -.16, .34), (.30, .24, .25), 'orange', n=12, k=7)
    shape((-.37, -.15, .55), [(-.10, 0), (-.06, .20), (.02, .08), (.10, .20), (.14, 0)], .18, 'orange')
    ball((.28, .08, .23), (.38, .20, .17), 'orange', n=12, k=7)
    ball((-.34, -.35, .35), (.10, .04, .08), 'cream', n=8, k=5)
    shroom(.30, -.20, .06, .22, 'mush_red')
    finish('mush_sleeping_fox', '小狐狸蜷缩睡觉森林陶瓷偶', 'decor', 'tabletop', 610)


def foraging_basket():
    lathe((0, 0, .04), [(.22, 0), (.36, .08), (.39, .29)], 'straw', 20, aspect=.75)
    curve([(-.32, 0, .22), (-.36, .02, .55), (0, .05, .73), (.36, .02, .55), (.32, 0, .22)], .024, 'wood_warm', 8)
    for x, y in ((-.18, -.10), (0, -.14), (.18, -.08), (-.10, .10), (.12, .12)):
        shroom(x, y-.1, .22, .26 if x else .34, 'mush_red' if x < .1 else 'moss_glow')
    finish('mush_foraging_basket', '迷你采蘑菇小竹篮装满鲜菇', 'decor', 'tabletop', 590)


def twig_candle():
    stump((0, 0, .03), .18, .14, 'wood_dark')
    curve([(-.15, 0, .12), (-.24, .03, .38), (-.08, .02, .60), (.18, .04, .50)], .025, 'wood_warm', 8)
    for x, z in ((-.14, .32), (.08, .45), (.20, .50)):
        cyl((x, -.02, z), .07, .20, 'mush_cream', 14)
        curve([(x, -.02, z+.10), (x+.02, -.03, z+.18), (x, -.02, z+.23)], .012, 'washi_glow', 5)
    finish('mush_twig_candle_holder', '枯木枝干迷你森林小烛台', 'light', 'tabletop', 480, 'toggle_light')


def autumn_wreath():
    ring((0, 0, .0), .55, .10, 'wood_dark', FRONT, n=28)
    for a in range(0, 360, 45):
        x, z = .55*cos(a*pi/180), .55*sin(a*pi/180)
        leaf((x, .02, z), (x*.72, -.02, z*.72), .14, 'foliage_light')
    shroom(-.26, -.05, .17, .45, 'mush_red')
    shroom(.26, -.05, -.20, .34, 'mush_red')
    for x, z in ((-.35, .38), (.38, -.34), (.43, .24)): ball((x, -.04, z), (.08, .04, .10), 'pastry_golden', n=8, k=5)
    finish('mush_autumn_wreath', '动森经典红蘑菇与落叶森林门环', 'wall', 'wall', 720)


def glowing_moss_wall():
    box((0, .07, 0), (1.12, .12, 1.08), 'stone_moss', .08)
    for x, z in ((-.36, -.22), (0, .20), (.36, -.10), (-.15, -.40), (.28, .40)):
        moss_tuft(x, -.04, z, 1.3)
    for x, z in ((-.34, -.25), (.34, .14), (0, .42)): shroom(x, -.12, z, .34, 'moss_glow')
    finish('mush_glowing_moss_wall', '发光苔藓与蕨类悬浮墙面浮雕', 'wall', 'wall', 820)


def bracket_shelf():
    box((0, .10, .04), (1.20, .32, .10), 'wood_warm', .03)
    for x in (-.44, .44):
        curve([(x, .16, .08), (x, .04, -.18), (x, .06, -.40)], .035, 'wood_dark', 7)
    for x, z in ((-.38, .22), (0, .18), (.38, .24)): shroom(x, -.10, z, .34, 'mush_red' if x else 'moss_glow')
    finish('mush_bracket_fungi_shelf', '弧形树菌造型森林分层小壁架', 'wall', 'wall', 690)


def owl_clock():
    shape((0, .08, 0), [(-.48, -.42), (-.38, .42), (-.18, .62), (0, .48), (.18, .62), (.38, .42), (.48, -.42)], .16, 'wood_dark')
    cyl((0, -.04, .0), .30, .035, 'wood_warm', 24, FRONT)
    for x in (-.12, .12): ring((x, -.08, .12), .08, .018, 'mush_cream', FRONT, n=16)
    rod((0, -.10, 0), (.12, -.11, .10), .012, 'dark', n=6)
    rod((0, -.10, 0), (-.02, -.11, -.14), .009, 'dark', n=6)
    finish('mush_owl_wall_clock', '森林猫头鹰木雕复古挂墙钟', 'wall', 'wall', 760)


def hanging_sconce():
    rod((-.42, .08, .34), (.42, .08, .34), .035, 'wood_dark', n=8)
    for x, z in ((-.28, .15), (0, .06), (.28, .20)):
        rod((x, .08, .34), (x, -.02, z+.12), .018, 'foliage_green', n=6)
        shroom(x, -.12, z, .30, 'moss_glow')
    box((0, .12, .42), (.84, .16, .08), 'wood_warm', .025)
    finish('mush_hanging_shroom_sconce', '树枝悬吊发光小蘑菇串壁灯', 'wall', 'wall', 860, 'toggle_light')


def fungi_chart():
    box((0, .08, 0), (1.12, .12, 1.18), 'wood_dark', .045)
    box((0, -.01, 0), (.98, .03, 1.03), 'mush_cream', .018)
    for x, z, s in ((-.28, .22, .30), (.05, .34, .25), (.30, -.12, .35), (-.22, -.35, .22)):
        shroom(x, -.08, z, s, 'mush_red')
    for x, z in ((-.35, -.15), (.22, .38), (.35, -.38)): leaf((x, -.05, z), (x+.12, -.08, z+.20), .08, 'foliage_green')
    finish('mush_fungi_chart_frame', '森林昆虫与蘑菇手绘标本画框', 'wall', 'wall', 740)


def mossy_wall_mirror():
    arch((0, .08, 0), .86, 1.28, .16, 'wood_dark', .10)
    arch((0, -.02, -.01), .70, 1.08, .025, 'glass_clear')
    for side in PAIR:
        curve([(side*.42, .03, -.38), (side*.57, .03, .02), (side*.48, .03, .48), (side*.32, .03, .92)], .035, 'foliage_green', 7)
    moss_tuft(-.34, -.04, -.36, 1.1); moss_tuft(.34, -.04, .56, 1.1)
    finish('mush_mossy_wall_mirror', '缠绕苔藓藤蔓拱形精灵壁镜', 'wall', 'wall', 980)


def glowing_vine_mobile():
    ring((0, 0, .62), .46, .025, 'wood_warm', n=28)
    ring((0, 0, .66), .28, .018, 'foliage_green', n=22)
    rod((0, 0, 0), (0, 0, .62), .028, 'wood_dark', n=8)
    for a in (0, tau/3, 2*tau/3):
        x, y = .36*cos(a), .36*sin(a)
        curve([(x, y, .58), (x*.8, y*.8, .28), (x*.5, y*.5, .04)], .018, 'foliage_green', 7)
        shroom(x*.5, y*.5, -.02, .34, 'moss_glow')
    finish('mush_glowing_vine_mobile', '荧光发光藤蔓与蓝菇森林吊饰', 'ceiling', 'ceiling', 860)


def cap_pendant():
    rod((0, 0, 0), (0, 0, .54), .028, 'wood_dark', n=8)
    lathe((0, 0, .58), [(0.02, 0), (.25, .06), (.46, .17), (.54, .26)], 'mush_red', 28, aspect=.92)
    for a in range(0, 360, 45): ball((.32*cos(a*pi/180), -.35, .70), (.10, .035, .10), 'mush_cream', n=8, k=5)
    lathe((0, 0, .51), [(0.08, 0), (.24, .04)], 'washi_glow', 20, aspect=.8)
    finish('mush_cap_pendant_lamp', '巨型倒垂红白斑点蘑菇伞吊灯', 'ceiling', 'ceiling', 1040, 'toggle_light')


def firefly_ring_lamp():
    rod((0, 0, 0), (0, 0, .44), .025, 'wood_dark', n=8)
    ring((0, 0, .46), .48, .055, 'wood_warm', n=28)
    for a in range(0, 360, 60):
        x, y = .42*cos(a*pi/180), .42*sin(a*pi/180)
        curve([(x, y, .46), (x*.9, y*.9, .18), (x*.8, y*.8, .06)], .016, 'foliage_green', 6)
        ball((x*.8, y*.8, .05), (.10, .10, .15), 'glass_clear', n=12, k=7)
        ball((x*.8, y*.8-.06, .05), (.035, .035, .035), 'washi_glow', n=8, k=5)
    finish('mush_firefly_ring_lamp', '树枝圆环萤火虫玻璃瓶森林吊灯', 'ceiling', 'ceiling', 1120, 'toggle_light')


def build():
    # Ground 22
    tall_lamp(); giant_parasol(); low_table(); low_stool(); log_bench(); cluster_partition()
    hollow_tree_shelf(); canopy_bed(); ruined_arch(); ruined_pillar(); glowing_boulder(); glowing_pond()
    moss_jar_shelf(); acorn_cabinet(); stump_table(); forest_rug(); branch_mirror(); fairy_desk()
    vine_swing(); branch_coat_rack(); firefly_stump_lamp(); fairy_treehouse()
    # Tabletop 18
    moss_jar(); glow_cluster_lamp(); mushroom_teapot(); firefly_lantern(); acorn_basket(); mini_cottage()
    incense_house(); berry_platter(); crystal_cluster(); stump_clock(); hedgehog(); botanical_grimoire()
    moss_snail_dish(); cream_soup(); glowing_orb(); sleeping_fox(); foraging_basket(); twig_candle()
    # Wall 7
    autumn_wreath(); glowing_moss_wall(); bracket_shelf(); owl_clock(); hanging_sconce(); fungi_chart(); mossy_wall_mirror()
    # Ceiling 3
    glowing_vine_mobile(); cap_pendant(); firefly_ring_lamp()
