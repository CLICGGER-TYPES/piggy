"""Hand-sculpted bath, spa and washroom furnishings."""
from math import cos, sin, tau, pi
from kit import *

SERIES_LABEL = '静谧浴室与温泉 SPA'
FRONT = (pi / 2, 0, 0)


def _tub(w, d, h, shell='porcelain_blue', water='water_clear'):
    lathe((0, 0, 0.08), [(w * .43, 0), (w * .50, .08), (w * .48, h * .7),
                          (w * .42, h)], shell, 28, aspect=d / w)
    lathe((0, 0, h * .83), [(w * .37, 0), (w * .39, .035), (w * .34, .065)], water, 28,
          aspect=d / w)
    ring((0, 0, h), w * .44, .025, 'chrome', n=28)


def _legs(w, d, z, mat='chrome'):
    for x in (-w * .36, w * .36):
        for y in (-d * .36, d * .36):
            cyl((x, y, z * .42), .045, z * .84, mat, 10)


def _bottle(x, y, z, body, cap='chrome', tall=.28):
    lathe((x, y, z), [(.055, 0), (.065, .025), (.064, tall * .72), (.045, tall)], body, 14)
    cyl((x, y, z + tall + .018), .043, .035, cap, 12)
    ring((x, y, z + tall * .42), .058, .009, 'soap_foam', n=14)


def _tile_panel(w, h, mat='porcelain_blue'):
    box((0, 0, h / 2), (w, .07, h), mat, .018)
    for x in (-w * .25, 0, w * .25):
        box((x, -.041, h * .5), (.012, .012, h * .92), 'chrome', .002)
    for z in (h * .25, h * .5, h * .75):
        box((0, -.042, z), (w * .92, .012, .012), 'chrome', .002)


def spa_clawfoot_bathtub():
    _tub(1.55, .72, .72, 'enamel_white')
    _legs(1.42, .62, .50, 'gold_antique')
    rod((.54, -.22, .72), (.54, -.22, 1.08), .028, 'chrome')
    ring((.54, -.23, 1.10), .09, .018, 'chrome', FRONT, n=18)
    finish('spa_clawfoot_bathtub', '白瓷金脚复古独立浴缸', 'bath', price=2800, interact='sit', support_top_y=.76)


def spa_foot_soak_tub():
    box((0, 0, .08), (1.15, .94, .16), 'hinoki', .045)
    lathe((0, 0, .16), [(.50, 0), (.56, .10), (.55, .62), (.48, .75)], 'hinoki', 26, aspect=.78)
    cyl((0, 0, .73), .39, .025, 'water_clear', 28)
    ring((0, 0, .75), .45, .025, 'bamboo_tan', n=28)
    box((-.20, -.18, .77), (.38, .15, .025), 'hinoki', .012)
    finish('spa_foot_soak_tub', '桧木深泡日式温泉浴桶', 'bath', price=2600, interact='sit', support_top_y=.78)


def spa_whirlpool_tub():
    _tub(1.45, .95, .67, 'marble_white', 'water_clear')
    for a in range(8):
        t = a * tau / 8
        x, y = .34 * cos(t), .24 * sin(t)
        ring((x, y, .65), .035, .012, 'chrome', n=12)
    box((0, .34, .40), (.34, .08, .18), 'chrome', .015)
    finish('spa_whirlpool_tub', '大理石八喷口按摩浴缸', 'bath', price=3600, interact='sit', support_top_y=.70)


def spa_glass_shower():
    box((0, 0, .04), (1.18, 1.06, .08), 'marble_white', .025)
    for x in (-.56, .56): rod((x, .0, .08), (x, .0, 1.85), .035, 'chrome')
    box((0, .0, 1.82), (1.18, .06, .06), 'chrome', .015)
    box((0, -.50, .95), (1.12, .025, 1.72), 'glass', .012)
    ring((0, -.55, 1.35), .25, .018, 'chrome', FRONT, n=24)
    cyl((0, .12, 1.76), .16, .035, 'chrome', 20)
    for a in range(8):
        t = a * tau / 8
        rod((0, .12, 1.73), (.10 * cos(t), .02 + .10 * sin(t), 1.54), .008, 'water_clear', n=6)
    finish('spa_glass_shower', '透明玻璃步入式淋浴房', 'bath', price=3200, interact='sit', support_top_y=.12)


def spa_teak_bath_bench():
    box((0, 0, .48), (1.48, .44, .12), 'hinoki', .025)
    for x in (-.57, 0, .57):
        box((x, 0, .52), (.07, .38, .06), 'hinoki', .01)
    for x in (-.60, .60):
        for y in (-.14, .14): rod((x, y, .04), (x, y, .45), .035, 'bamboo_tan')
    finish('spa_teak_bath_bench', '柚木蒸汽房长凳', 'bath', price=1100, interact='sit', support_top_y=.56)


def spa_bath_caddy_table():
    box((0, 0, .68), (1.08, .32, .10), 'bamboo_tan', .025)
    for x in (-.40, -.13, .13, .40):
        box((x, 0, .74), (.025, .25, .025), 'hinoki', .004)
    box((-.24, 0, .78), (.22, .16, .06), 'soap_foam', .012)
    cyl((.24, 0, .82), .08, .08, 'glass', 16)
    ring((.24, 0, .87), .075, .012, 'chrome', n=16)
    finish('spa_bath_caddy_table', '跨浴缸竹制置物托盘桌', 'bath', price=350, support_top_y=.80)

def spa_pedestal_sink():
    lathe((0, 0, .10), [(.19, 0), (.22, .10), (.15, .58), (.25, .68)], 'porcelain_blue', 22)
    lathe((0, -.01, .74), [(.36, 0), (.39, .06), (.34, .17), (.27, .21)], 'enamel_white', 24, aspect=.72)
    cyl((0, -.01, .95), .23, .018, 'water_clear', 24)
    rod((.22, .08, .84), (.22, .08, 1.10), .024, 'chrome')
    ring((.22, -.01, 1.11), .065, .014, 'chrome', FRONT, n=16)
    finish('spa_pedestal_sink', '独立白瓷柱盆', 'bath', price=1200, support_top_y=.96)


def spa_double_vanity():
    box((0, 0, .72), (1.82, .55, .12), 'walnut_dark', .035)
    for x in (-.68, .68):
        box((x, .18, .39), (.45, .34, .60), 'walnut_dark', .025)
        lathe((x, -.08, .80), [(.28, 0), (.31, .05), (.29, .14), (.22, .19)], 'marble_white', 22, aspect=.78)
        cyl((x, -.08, .97), .18, .018, 'water_clear', 20)
        rod((x + .18, .08, .85), (x + .18, .08, 1.10), .02, 'chrome')
    box((0, -.30, 1.05), (1.78, .06, .035), 'marble_white', .01)
    finish('spa_double_vanity', '双盆大理石浴室柜', 'bath', price=2900, support_top_y=.88)


def spa_smart_toilet():
    box((0, .08, .10), (.58, .78, .20), 'porcelain_blue', .12)
    lathe((0, -.08, .30), [(.29, 0), (.32, .08), (.29, .32), (.22, .42)], 'enamel_white', 22, aspect=.90)
    ring((0, -.34, .47), .22, .022, 'porcelain_blue', FRONT, n=22)
    box((0, .34, .54), (.55, .18, .54), 'enamel_white', .08)
    cyl((0, .45, .72), .035, .035, 'chrome', 12)
    finish('spa_smart_toilet', '智能感应白瓷马桶', 'bath', price=900, interact='sit', support_top_y=.50)


def spa_front_washer():
    box((0, 0, .58), (.78, .64, 1.16), 'enamel_white', .045)
    ring((0, -.34, .62), .25, .035, 'chrome', FRONT, n=28)
    cyl((0, -.35, .62), .20, .018, 'glass', 24, FRONT)
    box((-.24, -.35, 1.00), (.22, .025, .08), 'blue', .008)
    for x in (-.24, .24): cyl((x, -.34, 1.08), .025, .025, 'chrome', 10, FRONT)
    finish('spa_front_washer', '前开门白瓷浴室洗衣机', 'bath', price=1250, support_top_y=1.18)

def spa_towel_ladder():
    for x in (-.34, .34): rod((x, 0, .05), (x, 0, 1.55), .028, 'bamboo_tan')
    for z in (.34, .67, 1.0, 1.33): rod((-.34, 0, z), (.34, 0, z), .022, 'bamboo_tan')
    for y, z in ((-.03, .86), (.02, 1.08)):
        box((0, y, z), (1.12, .05, .18), 'linen_oat', .025)
    finish('spa_towel_ladder', '竹木阶梯浴巾梯架', 'storage', price=650, support_top_y=.20)


def spa_laundry_hamper():
    lathe((0, 0, .10), [(.28, 0), (.34, .08), (.36, .58), (.31, .70)], 'linen_oat', 22)
    ring((0, 0, .80), .32, .025, 'bamboo_tan', n=24)
    curve([(-.22, 0, .70),(-.32, 0, .93),(0, 0, 1.02),(.32, 0, .93),(.22, 0, .70)], .022, 'bamboo_tan', 8, 3)
    for z in (.30, .50): ring((0, -.02, z), .33, .012, 'bamboo_tan', n=22)
    finish('spa_laundry_hamper', '藤编带盖洗衣篮', 'storage', price=480, support_top_y=.80)


def spa_pebble_bathmat():
    box((0, 0, .025), (1.25, .76, .05), 'linen_oat', .08)
    for x in (-.42, 0, .42):
        for y in (-.25, 0, .25):
            ball((x, y, .07), (.20, .14, .04), 'soap_foam', n=10, k=6)
    box((0, 0, .06), (1.08, .06, .012), 'teal', .004)
    finish('spa_pebble_bathmat', '鹅卵石纹浴室脚垫', 'bath', price=260, support_top_y=.07)


def spa_frosted_screen():
    for x in (-.58, 0, .58):
        box((x, 0, .88), (.055, .10, 1.76), 'chrome', .012)
    for x, r in ((-.29, .18), (.29, .18)):
        box((x, 0, .88), (.54, .06, 1.70), 'soap_foam', .018)
        ring((x, -.04, 1.26), r, .012, 'porcelain_blue', FRONT, n=18)
    rod((-.61, 0, 1.78), (.61, 0, 1.78), .025, 'chrome')
    finish('spa_frosted_screen', '三折磨砂玻璃浴室屏风', 'bath', price=1180, support_top_y=.10)

def spa_sauna_heater():
    box((0, 0, .05), (.52, .52, .10), 'marble_white', .03)
    cyl((0, 0, .78), .19, 1.46, 'stone', 20)
    for z in (.36, .64, .92, 1.20): ring((0, -.18, z), .12, .018, 'chrome', FRONT, n=18)
    box((0, -.20, 1.43), (.26, .035, .15), 'glass', .01)
    finish('spa_sauna_heater', '石材蒸汽桑拿加热柱', 'bath', price=1300, interact='toggle_light', support_top_y=.30)


def spa_ironing_board():
    box((0, 0, .82), (1.32, .42, .08), 'linen_oat', .15)
    for x in (-.38, .38):
        rod((x, 0, .04), (x * .82, 0, .78), .025, 'chrome')
    box((0, .16, .86), (.28, .06, .04), 'chrome', .01)
    box((0, -.02, .86), (.36, .08, .03), 'soap_foam', .008)
    finish('spa_ironing_board', '折叠式浴室亚麻熨衣板', 'storage', price=520, support_top_y=.88)

def spa_massage_table():
    box((0, 0, .67), (1.75, .68, .12), 'walnut_dark', .035)
    box((0, .12, .78), (1.62, .57, .17), 'linen_oat', .06)
    for x in (-.65, .65):
        for y in (-.23, .23): rod((x, y, .05), (x * .9, y * .9, .65), .035, 'chrome')
    ring((-.53, -.30, .78), .13, .025, 'linen_oat', FRONT, n=20)
    finish('spa_massage_table', '专业头孔按摩理疗床', 'seating', price=1900, interact='sit', support_top_y=.88)


def spa_zen_water_planter():
    lathe((0, 0, .08), [(.28, 0), (.34, .08), (.31, .34)], 'stone_moss', 20)
    cyl((0, 0, .38), .24, .025, 'stone_moss', 20)
    for i in range(5):
        a = i * tau / 5
        rod((0, 0, .40), (.30 * cos(a), .24 * sin(a), 1.10 + .12 * (i % 2)), .022, 'bamboo_green')
        leaf((.15 * cos(a), .12 * sin(a), .72), (.42 * cos(a), .34 * sin(a), 1.08), .11, 'sage')
    finish('spa_zen_water_planter', '禅意水培竹石盆', 'plants', price=420, support_top_y=.44)


def spa_bathrobe_stand():
    cyl((0, 0, .07), .24, .14, 'marble_white', 22)
    rod((0, 0, .14), (0, 0, 1.34), .026, 'chrome')
    for a in (0, tau / 3, 2 * tau / 3):
        rod((0, 0, 1.12), (.28 * cos(a), .28 * sin(a), 1.23), .022, 'gold_antique')
        ring((.30 * cos(a), .30 * sin(a), 1.24), .07, .014, 'gold_antique', n=16)
    box((0, -.04, .60), (.16, .04, .42), 'linen_oat', .018)
    finish('spa_bathrobe_stand', '黄铜三臂浴袍落地架', 'storage', price=520, support_top_y=.18)

def spa_brass_towel_stand():
    cyl((0, 0, .06), .25, .12, 'marble_white', 22)
    rod((0, 0, .12), (0, 0, 1.20), .025, 'gold_antique')
    for z in (.68, .90, 1.12):
        rod((-.23, 0, z), (.23, 0, z), .022, 'gold_antique')
        box((0, -.03, z + .02), (.38, .035, .16), 'linen_oat', .018)
    finish('spa_brass_towel_stand', '黄铜多层落地浴巾架', 'storage', price=540, support_top_y=.14)

def spa_linen_tower():
    box((0, 0, .92), (.72, .42, 1.84), 'walnut_dark', .035)
    for z in (.36, .76, 1.16, 1.56):
        box((0, -.23, z), (.56, .025, .26), 'linen_oat', .018)
    for x in (-.25, .25):
        rod((x, -.26, .18), (x, -.26, 1.67), .012, 'bamboo_tan', n=7)
    box((0, -.25, 1.78), (.62, .035, .04), 'bamboo_tan', .008)
    finish('spa_linen_tower', '高立式浴巾与亚麻收纳塔', 'storage', price=980, support_top_y=.62)

def spa_skincare_trolley():
    for x in (-.38, .38):
        for y in (-.18, .18):
            rod((x, y, .05), (x, y, .78), .025, 'chrome')
    for z, w in ((.18, .82), (.46, .74), (.74, .68)):
        box((0, 0, z), (w, .48, .07), 'bamboo_tan', .018)
    for x in (-.28, .28):
        cyl((x, -.28, .09), .09, .05, 'chrome', 16, FRONT)
    _bottle(-.22, 0, .80, 'mint', 'chrome', .22)
    _bottle(.02, 0, .80, 'peach', 'chrome', .25)
    _bottle(.24, 0, .80, 'teal', 'chrome', .20)
    finish('spa_skincare_trolley', '三层浴室洗护用品推车', 'storage', price=680, support_top_y=.84)


def spa_vanity_mirror():
    box((0, 0, .06), (.62, .30, .10), 'marble_white', .025)
    for x in (-.22, .22): rod((x, 0, .10), (x * .85, 0, .43), .018, 'gold_antique')
    ring((0, -.03, .62), .28, .025, 'gold_antique', FRONT, n=28)
    cyl((0, -.055, .62), .23, .018, 'glass', 28, FRONT)
    ring((0, -.07, .62), .19, .008, 'glow', FRONT, n=24)
    finish('spa_vanity_mirror', '黄铜支架圆镜台面梳妆镜', 'bath', 'tabletop', price=720, support_top_y=.90)

def spa_soap_dispenser_tray():
    box((0, 0, .06), (.62, .28, .08), 'marble_white', .025)
    for x, m, h in ((-.20, 'mint', .24), (0, 'peach', .28), (.20, 'teal', .22)):
        _bottle(x, 0, .11, m, 'chrome', h)
    finish('spa_soap_dispenser_tray', '大理石托盘三瓶按压洗手液', 'bath', 'tabletop', price=280, support_top_y=.43)

def spa_wooden_brush_set():
    lathe((0, 0, .08), [(.11, 0), (.14, .06), (.13, .24), (.10, .29)], 'porcelain_blue', 18)
    ring((0, 0, .38), .11, .015, 'chrome', n=18)
    for x in (-.04, .02, .07):
        rod((x, 0, .25), (x, 0, .54 + .04 * (x * 10)), .012, 'sage', n=7)
        ball((x, 0, .56 + .04 * (x * 10)), (.05, .035, .08), 'soap_foam', n=8, k=5)
    finish('spa_wooden_brush_set', '木柄浴刷套装', 'bath', 'tabletop', price=140, support_top_y=.39)


def spa_toothbrush_set():
    lathe((0, 0, .07), [(.12, 0), (.15, .06), (.14, .24), (.11, .29)], 'cream', 18)
    ring((0, 0, .37), .11, .014, 'bamboo_tan', n=18)
    for x, z in ((-.045, .53), (.02, .58), (.08, .50)):
        rod((x, 0, .23), (x, 0, z), .012, 'bamboo_tan', n=7)
        ball((x, 0, z + .055), (.045, .035, .08), 'soap_foam', n=8, k=5)
    finish('spa_toothbrush_set', '奶油陶瓷杯与竹牙刷架', 'bath', 'tabletop', price=180, support_top_y=.40)

def spa_hair_dryer_stand():
    box((0, 0, .10), (.25, .20, .08), 'chrome', .025)
    cyl((0, 0, .30), .17, .30, 'white', 18, (pi / 2, 0, 0))
    cyl((0, -.18, .20), .055, .32, 'blue', 12, (pi / 2, 0, 0))
    ring((0, -.34, .30), .12, .018, 'chrome', FRONT, n=20)
    curve([(0, .04, .14),(.12, .13, .05),(.26, .12, .04)], .012, 'chrome', 7, 3)
    finish('spa_hair_dryer_stand', '带底座浴室吹风机', 'bath', 'tabletop', price=420, support_top_y=.18)


def spa_reed_diffuser():
    box((0, 0, .06), (.16, .12, .12), 'gold_antique', .018)
    lathe((0, 0, .15), [(.08, 0), (.10, .05), (.09, .22), (.06, .28)], 'glass', 16)
    cyl((0, 0, .34), .035, .06, 'gold_antique', 12)
    ball((0, 0, .39), (.08, .08, .06), 'gold_antique', n=10, k=6)
    ring((0, -.06, .24), .05, .009, 'rose', FRONT, n=16)
    finish('spa_reed_diffuser', '芦苇藤条香氛扩香瓶', 'bath', 'tabletop', price=280, support_top_y=.41)


def spa_skincare_bottles():
    for x, m, h in ((-.13, 'mint', .30), (0, 'peach', .34), (.13, 'teal', .27)):
        _bottle(x, 0, .08, m, 'chrome', h)
    box((0, .02, .06), (.46, .25, .08), 'soap_foam', .02)
    finish('spa_skincare_bottles', '护肤洗护瓶组合', 'bath', 'tabletop', price=240, support_top_y=.47)


def spa_bath_salt_jar():
    lathe((0, 0, .08), [(.12, 0), (.16, .06), (.15, .23), (.11, .28)], 'glass', 18)
    cyl((0, 0, .38), .13, .08, 'bamboo_tan', 18)
    for z, m in ((.18, 'pink'), (.24, 'ice'), (.30, 'glow')): ring((0, -.02, z), .12, .012, m, n=18)
    rod((.19, -.12, .30), (.28, -.17, .46), .012, 'bamboo_tan', n=7)
    finish('spa_bath_salt_jar', '彩虹浴盐玻璃罐', 'bath', 'tabletop', price=220, support_top_y=.43)


def spa_aroma_mist_diffuser():
    cyl((0, 0, .10), .14, .20, 'soap_foam', 18)
    cyl((0, 0, .22), .11, .025, 'glow', 16)
    cyl((0, 0, .38), .018, .18, 'cocoa', 8)
    ball((0, 0, .50), (.08, .06, .16), 'glow', n=10, k=6)
    ring((0, 0, .12), .14, .012, 'gold_antique', n=18)
    finish('spa_aroma_mist_diffuser', '水雾香薰扩香器', 'bath', 'tabletop', price=160, support_top_y=.52)


def spa_hot_stones_oil():
    cyl((0, 0, .09), .09, .18, 'bamboo_tan', 14)
    ball((0, 0, .30), (.26, .22, .28), 'straw', n=14, k=8)
    curve([(0, 0, .39),(.17, -.02, .52),(.24, .02, .42)], .012, 'bamboo_tan', 7, 3)
    finish('spa_hot_stones_oil', '热石按摩精油套装', 'bath', 'tabletop', price=90, support_top_y=.12)


def spa_folded_towels_sponge():
    for i, m in enumerate(('linen_oat', 'ice', 'sage')):
        box((0, 0, .09 + i * .085), (.56 - i * .03, .38 - i * .02, .075), m, .025)
    for y in (-.16, .16): box((0, y, .34), (.50, .025, .02), 'bamboo_tan', .005)
    finish('spa_folded_towels_sponge', '叠放浴巾与海绵', 'bath', 'tabletop', price=130, support_top_y=.34)


def spa_bath_bomb_bowl():
    lathe((0, 0, .07), [(.22, 0), (.28, .06), (.27, .16), (.21, .20)], 'porcelain_blue', 22)
    ring((0, 0, .28), .22, .018, 'gold_antique', n=22)
    for x, y, m in ((-.11, -.04, 'pink'), (.03, -.05, 'sky'), (.12, .04, 'yellow'), (-.02, .08, 'mint'), (.02, .01, 'lilac')):
        ball((x, y, .28), (.13, .12, .11), m, n=10, k=6)
    finish('spa_bath_bomb_bowl', '彩虹浴球装饰陶瓷碗', 'bath', 'tabletop', price=150, support_top_y=.30)

def spa_rubber_duck_set():
    ball((0, 0, .20), (.30, .24, .28), 'yellow', n=14, k=8)
    ball((0, .02, .42), (.20, .18, .20), 'yellow', n=14, k=8)
    ball((-.07, -.16, .43), (.025, .018, .025), 'dark', n=8, k=5)
    ball((.07, -.16, .43), (.025, .018, .025), 'dark', n=8, k=5)
    shape((0, -.21, .39), [(-.08, 0), (0, -.04), (.08, 0), (0, .04)], .04, 'orange', FRONT)
    finish('spa_rubber_duck_set', '浴缸橡皮鸭组合', 'bath', 'tabletop', price=75, interact='sit', support_top_y=.08)


def spa_piggy_soap_dish():
    lathe((0, 0, .07), [(.20, 0), (.27, .05), (.25, .12)], 'porcelain_blue', 22, aspect=.70)
    ball((0, 0, .20), (.25, .18, .12), 'pink', n=12, k=7)
    ball((0, -.06, .28), (.15, .13, .13), 'pink', n=12, k=7)
    for x in (-.08, .08): ball((x, -.13, .31), (.025, .018, .025), 'dark', n=8, k=5)
    shape((0, -.15, .26), [(-.05, 0), (0, -.025), (.05, 0), (0, .025)], .035, 'rose', FRONT)
    finish('spa_piggy_soap_dish', '小猪造型陶瓷香皂碟', 'bath', 'tabletop', price=160, support_top_y=.34)

def spa_spa_candles():
    for x, h, m in ((-.20, .20, 'pink'), (0, .27, 'glow'), (.20, .23, 'mint')):
        cyl((x, 0, .08), .09, h, 'glass', 16)
        cyl((x, 0, .08 + h), .065, .018, m, 14)
        cyl((x, 0, .19 + h), .012, .08, 'cocoa', 8)
        ball((x, 0, .25 + h), (.045, .035, .09), 'glow', n=8, k=5)
    finish('spa_spa_candles', '三支玻璃杯水疗香薰蜡烛', 'bath', 'tabletop', price=300, support_top_y=.52)

def spa_eucalyptus_vase():
    lathe((0, 0, .08), [(.12, 0), (.16, .06), (.14, .27), (.10, .32)], 'glass', 18)
    ring((0, 0, .40), .11, .014, 'sage', n=18)
    for x, y, z in ((-.06, 0, .46), (0, .02, .50), (.06, 0, .44), (.02, .02, .56)):
        rod((0, 0, .36), (x, y, z), .012, 'sage', n=7)
        leaf((x, y, z), (x + .10, y, z + .08), .055, 'sage')
        leaf((x, y, z), (x - .08, y + .01, z + .04), .05, 'moss')
    finish('spa_eucalyptus_vase', '玻璃花瓶尤加利叶束', 'bath', 'tabletop', price=180, support_top_y=.44)

def spa_tissue_basket():
    box((0, 0, .13), (.46, .30, .26), 'linen_oat', .035)
    box((0, -.01, .27), (.22, .12, .02), 'soap_foam', .008)
    for x in (-.12, -.04, .04, .12):
        box((x, -.13, .16), (.025, .012, .14), 'ice', .004)
    finish('spa_tissue_basket', '藤编浴室抽纸篮', 'bath', 'tabletop', price=170, support_top_y=.27)


def spa_bathroom_scale():
    box((0, 0, .38), (.48, .38, .10), 'hinoki', .025)
    for x in (-.18, .18):
        for y in (-.12, .12): rod((x, y, .06), (x * .88, y * .88, .36), .022, 'bamboo_tan')
    box((0, 0, .47), (.35, .24, .025), 'linen_oat', .008)
    finish('spa_bathroom_scale', '蓝屏浴室体重秤', 'seating', 'tabletop', price=240, interact='sit', support_top_y=.50)


def spa_medicine_cabinet():
    box((0, .02, .72), (1.12, .12, 1.22), 'marble_white', .035)
    box((0, -.06, .72), (.91, .025, 1.02), 'glass', .012)
    for z in (.42, .72, 1.02): box((0, -.08, z), (.86, .018, .012), 'chrome', .002)
    for x in (-.28, .28): cyl((x, -.10, .72), .025, .02, 'chrome', 10, FRONT)
    finish('spa_medicine_cabinet', '镜面门浴室药品柜', 'storage', 'wall', price=920, support_top_y=.12)


def spa_led_round_mirror():
    cyl((0, .02, .72), .48, .08, 'walnut_dark', 28, FRONT)
    ring((0, -.04, .72), .43, .025, 'gold_antique', FRONT, n=28)
    cyl((0, -.065, .72), .36, .018, 'glass', 28, FRONT)
    ring((0, -.08, .72), .33, .012, 'glow', FRONT, n=28)
    finish('spa_led_round_mirror', '黄铜边框 LED 圆形浴室镜', 'decor', 'wall', price=950, interact='toggle_light', support_top_y=.10)

def spa_towel_ring():
    ring((0, -.04, .72), .24, .022, 'chrome', FRONT, n=24)
    box((-.05, -.06, .70), (.10, .035, .08), 'chrome', .008)
    box((0, -.08, .53), (.35, .035, .28), 'sage', .025)
    box((0, -.09, .43), (.30, .025, .06), 'linen_oat', .012)
    finish('spa_towel_ring', '圆环挂钩与浅绿毛巾', 'storage', 'wall', price=260, support_top_y=.08)

def spa_heated_towel_rail():
    box((0, .02, .72), (1.18, .08, .08), 'walnut_dark', .02)
    for x in (-.40, 0, .40):
        rod((x, -.03, .76), (x, -.03, 1.16), .018, 'chrome')
        ring((x, -.05, 1.18), .065, .012, 'gold_antique', FRONT, n=16)
    box((0, -.06, .60), (1.02, .025, .16), 'linen_oat', .02)
    finish('spa_heated_towel_rail', '加热浴巾挂杆', 'storage', 'wall', price=430, support_top_y=.16)


def spa_eucalyptus_wall_bundle():
    box((0, .02, .58), (1.18, .08, .16), 'walnut_dark', .025)
    for x in (-.45, -.15, .15, .45):
        cyl((x, -.06, .58), .035, .045, 'gold_antique', 12, FRONT)
        ring((x, -.09, .64), .07, .016, 'gold_antique', FRONT, n=18)
    for x, m in ((-.45, 'linen_oat'), (-.15, 'ice'), (.15, 'sage'), (.45, 'pink')):
        box((x, -.10, .30), (.20, .035, .35), m, .025)
    finish('spa_eucalyptus_wall_bundle', '尤加利墙面花束', 'storage', 'wall', price=360, support_top_y=.18)


def spa_ocean_bath_art():
    _tile_panel(1.26, 1.05, 'porcelain_blue')
    ring((0, -.08, .54), .30, .018, 'teal', FRONT, n=28)
    for a in range(8):
        t = a * tau / 8
        ball((.30 * cos(t), -.10, .54 + .30 * sin(t)), (.08, .035, .08), 'soap_foam', n=8, k=5)
    finish('spa_ocean_bath_art', '海浪浴室装饰画', 'decor', 'wall', price=520, support_top_y=.08)


def spa_globe_vanity_sconce():
    box((0, .02, .58), (.70, .10, .70), 'enamel_white', .035)
    ring((0, -.05, .58), .24, .025, 'chrome', FRONT, n=24)
    for a in range(6):
        t = a * tau / 6
        rod((0, -.09, .58), (.18 * cos(t), -.09, .58 + .18 * sin(t)), .015, 'chrome', n=7)
    ring((0, -.11, .58), .06, .012, 'blue', FRONT, n=18)
    finish('spa_globe_vanity_sconce', '球形梳妆台壁灯', 'bath', 'wall', price=580, interact='toggle_light', support_top_y=.10)


def spa_halo_ceiling_light():
    box((0, 0, 0.02), (.34, .26, .04), 'chrome', .012)
    rod((0, 0, .02), (0, 0, .48), .025, 'chrome')
    ring((0, 0, .53), .34, .035, 'chrome', n=28)
    cyl((0, 0, .51), .25, .018, 'water_clear', 28)
    for a in range(12):
        t = a * tau / 12
        rod((.23 * cos(t), .23 * sin(t), .50), (.23 * cos(t), .23 * sin(t), .32), .007, 'water_clear', n=5)
    finish('spa_halo_ceiling_light', '光环式天花浴室灯', 'bath', 'ceiling', price=980, interact='toggle_light', support_top_y=.06)


def spa_droplet_pendant():
    rod((0, 0, .02), (0, 0, .46), .018, 'chrome')
    lathe((0, 0, .48), [(.10, 0), (.30, .18), (.38, .28), (.28, .40)], 'glass', 24)
    cyl((0, 0, .68), .08, .06, 'gold_antique', 16)
    ball((0, 0, .54), (.13, .13, .13), 'glow', n=12, k=7)
    finish('spa_droplet_pendant', '水滴玻璃浴室吊灯', 'light', 'ceiling', price=760, interact='toggle_light', support_top_y=.08)


def spa_capiz_shell_lamp():
    box((0, 0, .03), (1.26, .90, .06), 'chrome', .025)
    box((0, 0, .065), (1.08, .72, .025), 'glass', .008)
    for x in (-.48, 0, .48): box((x, 0, .085), (.018, .70, .012), 'white', .003)
    for y in (-.30, 0, .30): box((0, y, .085), (1.04, .018, .012), 'white', .003)
    finish('spa_capiz_shell_lamp', '贝壳片浴室吊灯', 'decor', 'ceiling', price=880, support_top_y=.10)


def build():
    spa_clawfoot_bathtub(); spa_whirlpool_tub(); spa_glass_shower(); spa_double_vanity()
    spa_smart_toilet(); spa_massage_table(); spa_sauna_heater(); spa_linen_tower()
    spa_towel_ladder(); spa_laundry_hamper(); spa_front_washer(); spa_ironing_board()
    spa_foot_soak_tub(); spa_frosted_screen(); spa_skincare_trolley(); spa_teak_bath_bench()
    spa_pebble_bathmat(); spa_brass_towel_stand(); spa_zen_water_planter(); spa_pedestal_sink()
    spa_bath_caddy_table(); spa_bathrobe_stand()
    spa_rubber_duck_set(); spa_reed_diffuser(); spa_soap_dispenser_tray(); spa_bath_bomb_bowl()
    spa_hot_stones_oil(); spa_toothbrush_set(); spa_folded_towels_sponge(); spa_vanity_mirror()
    spa_hair_dryer_stand(); spa_bathroom_scale(); spa_bath_salt_jar(); spa_aroma_mist_diffuser()
    spa_tissue_basket(); spa_skincare_bottles(); spa_wooden_brush_set(); spa_spa_candles()
    spa_piggy_soap_dish(); spa_eucalyptus_vase()
    spa_led_round_mirror(); spa_medicine_cabinet(); spa_heated_towel_rail(); spa_eucalyptus_wall_bundle()
    spa_towel_ring(); spa_globe_vanity_sconce(); spa_ocean_bath_art()
    spa_droplet_pendant(); spa_capiz_shell_lamp(); spa_halo_ceiling_light()
