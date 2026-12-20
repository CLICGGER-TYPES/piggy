"""Elegant royal French salon, fifty individually sculpted low-poly pieces."""
from kit import *

SERIES_LABEL = '优雅宫廷法式沙龙'
PAIR = (-1, 1)
FRONT = (pi/2, 0, 0)


def bead(p, r, material='gold_antique', n=8):
    ball(p, (2*r, 2*r, 2*r), material, n=n, k=6)


def _leg_set(w, d, h, material='gold_antique', r=.035):
    for sx in PAIR:
        for sy in PAIR:
            rod((sx*w*.38, sy*d*.38, 0), (sx*w*.5, sy*d*.5, h), r, material, r*.7, 8)


def _tufted(x, y, z, w, d, h, material='velvet_burgundy'):
    box((x, y, z), (w, d, h), material, .08, seg=3)
    for sx in (-.32, 0, .32):
        for sy in (-.28, .28):
            bead((x+sx*w, y+sy*d, z+h*.51), .018, 'gold_antique', n=7)


def _gold_frame(w, d, h, material='gold_antique'):
    box((0, -d*.5, h*.5), (w, .045, h), material, .022)
    box((0, -d*.5-.006, h*.5), (w*.86, .018, h*.82), 'marble_white', .018)


def _rosette(p, r=.12, material='gold_antique'):
    for i in range(8):
        a = i*tau/8
        bead((p[0]+r*.55*cos(a), p[1], p[2]+r*.55*sin(a)), r*.20, material, n=7)
    bead(p, r*.27, material, n=9)


def elegant_salon_sofa():
    _leg_set(1.55, .65, .20)
    box((0, 0, .30), (1.86, .80, .22), 'marble_white', .10, seg=3)
    _tufted(0, 0, .48, 1.70, .66, .20, 'velvet_burgundy')
    for sx in PAIR:
        box((sx*.78, 0, .78), (.20, .72, .76), 'velvet_burgundy', .09, seg=3)
        curve([(sx*.88, -.28, .55), (sx*.97, -.25, .78), (sx*.90, .02, 1.03)], .035, 'gold_antique')
    box((0, .24, .86), (1.72, .22, .34), 'cream', .08)
    for sx in PAIR:
        _rosette((sx*.43, -.36, .78), .10)
    finish('salon_sofa', '法式象牙白鎏金雕花大沙发', 'living', price=4200, interact='sit')


def elegant_throne_chair():
    _leg_set(.65, .58, .28)
    box((0, 0, .34), (.78, .68, .16), 'gold_antique', .07)
    _tufted(0, -.02, .49, .64, .55, .18, 'velvet_navy')
    box((0, .20, 1.04), (.62, .18, 1.03), 'velvet_navy', .08, seg=3)
    arch((0, .10, .66), .72, .88, .12, 'gold_antique', .07)
    box((0, -.31, .95), (.52, .035, .52), 'velvet_navy', .05)
    star((0, -.34, 1.42), .14, .06, 'gold_antique')
    finish('throne_chair', '宫廷丝绒单人高背国王扶手椅', 'living', price=3300, interact='sit')


def elegant_chaise_lounge():
    _leg_set(1.40, .62, .22)
    box((.12, 0, .31), (1.62, .73, .18), 'marble_white', .09)
    box((.13, 0, .48), (1.49, .64, .22), 'velvet_emerald', .12, seg=3)
    box((-.58, 0, .82), (.35, .67, .76), 'velvet_emerald', .11, seg=3, rot=(0, -.25, 0))
    curve([(-.73, -.29, .55), (-.78, -.10, .83), (-.56, .15, 1.05), (.74, .18, .65)], .035, 'gold_antique')
    for sx in PAIR:
        bead((sx*.67, -.34, .49), .045, 'gold_antique')
    finish('chaise_lounge', '弧形巴洛克贵妃躺椅', 'living', price=3600, interact='lie')


def elegant_marble_coffee_table():
    _leg_set(1.10, .58, .43, 'gold_antique', .045)
    lathe((0, 0, .48), [(.67, 0), (.72, .035), (.68, .075)], 'marble_white', 28, aspect=.54)
    ring((0, 0, .53), .66, .025, 'gold_antique', n=32)
    for sx in PAIR:
        curve([(sx*.40, -.20, .08), (sx*.58, -.23, .28), (sx*.62, -.18, .48)], .025, 'gold_antique')
    finish('marble_coffee_table', '大理石面鎏金弯腿咖啡长几', 'living', price=2400, support_top_y=.56)


def elegant_banquet_table():
    for sx in PAIR:
        lathe((sx*.62, 0, 0), [(.25, 0), (.23, .10), (.12, .20), (.13, .70), (.22, .78)], 'gold_antique', 18, aspect=.72)
    box((0, 0, .79), (1.72, .72, .12), 'marble_white', .06, seg=3)
    box((0, 0, .86), (1.62, .62, .035), 'gold_antique', .02)
    for sx in PAIR:
        for sy in PAIR:
            bead((sx*.72, sy*.25, .88), .045, 'gold_antique')
    finish('banquet_table', '法式宫廷长宴会餐桌', 'kitchen', price=4100, support_top_y=.88)


def elegant_medallion_chair():
    _leg_set(.48, .47, .38)
    lathe((0, 0, .43), [(.34, 0), (.38, .04), (.37, .12)], 'gold_antique', 24)
    _tufted(0, 0, .54, .55, .50, .16, 'velvet_emerald')
    box((0, .18, .94), (.53, .12, .72), 'cream', .07)
    ring((0, .11, .98), .19, .027, 'gold_antique', FRONT, n=18)
    _rosette((0, .03, .98), .09, 'gold_antique')
    finish('medallion_chair', '椭圆雕花丝绒垫法式餐椅', 'kitchen', price=1750, interact='sit')


def elegant_royal_bed():
    _leg_set(1.40, 1.78, .24)
    box((0, 0, .30), (1.76, 2.05, .20), 'marble_white', .07)
    box((0, 0, .48), (1.62, 1.91, .22), 'velvet_navy', .10, seg=3)
    box((0, .91, 1.02), (1.78, .16, 1.05), 'marble_white', .06)
    arch((0, .88, 1.13), 1.64, 1.18, .09, 'gold_antique', .08)
    for sx in PAIR:
        rod((sx*.69, .95, .58), (sx*.69, .95, 1.48), .028, 'gold_antique')
        star((sx*.69, .95, 1.62), .11, .05, 'gold_antique')
    box((0, .25, .68), (1.52, .45, .16), 'cream', .07)
    finish('royal_bed', '象牙白鎏金皇冠床头双人床', 'bedroom', price=5200, interact='lie')


def elegant_triptych_vanity():
    _leg_set(1.18, .42, .58)
    box((0, 0, .62), (1.50, .56, .13), 'marble_white', .055)
    box((0, -.27, .43), (1.24, .05, .27), 'gold_antique', .02)
    for sx in PAIR:
        box((sx*.39, -.30, .43), (.38, .05, .24), 'velvet_burgundy', .015)
    arch((0, .08, .68), .58, .70, .045, 'gold_antique', .05)
    arch((-.49, .08, .70), .40, .58, .045, 'gold_antique', .045)
    arch((.49, .08, .70), .40, .58, .045, 'gold_antique', .045)
    for x in (-.49, 0, .49):
        cyl((x, .04, .94), .17, .018, 'glass', 18, FRONT)
    finish('triptych_vanity', '法式三折镜公主梳妆台', 'bedroom', price=3100, support_top_y=.69)


def elegant_tufted_stool():
    for a in range(8):
        t = a*tau/8
        rod((.20*cos(t), .20*sin(t), 0), (.30*cos(t), .30*sin(t), .34), .027, 'gold_antique')
    cyl((0, 0, .39), .37, .14, 'velvet_burgundy', 24)
    ring((0, 0, .47), .35, .022, 'gold_antique', n=24)
    for i in range(12):
        t = i*tau/12
        curve([(.33*cos(t), .33*sin(t), .39), (.40*cos(t), .40*sin(t), .23)], .013, 'gold_antique', 5)
    finish('tufted_stool', '丝绒流苏圆形宫廷梳妆凳', 'bedroom', price=1050, interact='sit')


def elegant_white_grand_piano():
    _leg_set(1.02, .72, .30)
    lathe((.15, .04, .52), [(.68, 0), (.74, .08), (.66, .31), (.48, .48)], 'enamel_white', 24, aspect=.72)
    box((-.38, -.24, .60), (.82, .10, .25), 'marble_white', .025)
    for i in range(9):
        box((-.70+i*.095, -.31, .66), (.075, .14, .025), 'dark' if i%3==1 else 'marble_white', .008)
    curve([(-.45, .18, .73), (.12, .26, .84), (.76, .11, .55)], .025, 'gold_antique')
    _rosette((.42, -.30, .72), .07, 'gold_antique')
    finish('white_grand_piano', '宫廷白色烤漆鎏金三角钢琴', 'music', price=4800, interact='sit')


def elegant_concert_harp():
    cyl((0, 0, .06), .38, .10, 'marble_white', 24)
    curve([(-.30, 0, .10), (-.37, 0, .62), (-.22, 0, 1.35), (.08, 0, 1.68)], .045, 'gold_antique', 8)
    curve([(.08, 0, 1.68), (.42, 0, 1.30), (.46, 0, .38), (.28, 0, .12)], .035, 'gold_antique', 8)
    for i in range(10):
        x = -.18+i*.055
        rod((x, -.03, .25), (x*.72+.22, -.03, 1.43-.05*i), .007, 'silver', n=5)
    _rosette((0, -.06, .97), .12, 'gold_antique')
    finish('concert_harp', '鎏金竖琴落地乐器摆件', 'music', price=2600)


def elegant_roman_pillar():
    cyl((0, 0, .08), .43, .16, 'marble_white', 28)
    lathe((0, 0, .18), [(.28, 0), (.22, .08), (.19, .72), (.29, .82)], 'marble_white', 20, pleats=.08)
    for i in range(10):
        a = i*tau/10
        curve([(.20*cos(a), .20*sin(a), .23), (.20*cos(a), .20*sin(a), .73)], .012, 'gold_antique', 5)
    box((0, 0, .88), (.72, .52, .11), 'gold_antique', .035)
    box((0, 0, .95), (.64, .46, .07), 'marble_white', .022)
    finish('roman_pillar', '大理石罗马槽纹雕花立柱台', 'decor', price=1750, support_top_y=1.0)


def elegant_vitrine_cabinet():
    _leg_set(.90, .38, .15)
    box((0, 0, .72), (1.10, .52, 1.35), 'marble_white', .055)
    box((0, -.28, .74), (.88, .025, 1.02), 'glass', .015)
    arch((0, -.30, 1.10), .82, .78, .035, 'gold_antique', .05)
    for sx in PAIR:
        rod((sx*.43, -.32, .30), (sx*.43, -.32, 1.65), .025, 'gold_antique')
    box((0, -.31, .35), (.92, .035, .08), 'gold_antique', .015)
    finish('vitrine_cabinet', '法式弧形玻璃门金边橱柜', 'storage', price=3200, support_top_y=1.45)


def elegant_bombe_dresser():
    _leg_set(1.10, .42, .18)
    lathe((0, 0, .68), [(.54, 0), (.64, .12), (.62, .83)], 'marble_white', 24, aspect=.67)
    for z in (.40, .66, .92):
        box((0, -.43, z), (1.00, .055, .20), 'velvet_navy', .035)
        for sx in PAIR:
            bead((sx*.23, -.47, z), .025, 'gold_antique')
    box((0, 0, 1.08), (1.26, .58, .10), 'marble_white', .035)
    finish('bombe_dresser', '宫廷弧肚描金三抽屉边柜', 'storage', price=2900, support_top_y=1.13)


def elegant_gilt_screen():
    for j in (-1, 0, 1):
        a = j*.35
        x = j*.56
        box((x, 0, .92), (.52, .08, 1.72), 'velvet_burgundy', .025, rot=(0, 0, a))
        arch((x, -.06, .76), .48, 1.62, .045, 'gold_antique', .035)
        for z in (.18, .84, 1.58):
            box((x, -.10, z), (.54, .05, .035), 'gold_antique', .01, rot=(0, 0, a))
        for i in range(5):
            bead((x-.18+i*.09, -.13, 1.65), .018, 'gold_antique')
    finish('gilt_screen', '鎏金蕾丝顶落地宫廷屏风', 'living', price=2400)


def elegant_marble_urn_planter():
    cyl((0, 0, .08), .36, .16, 'marble_white', 24)
    lathe((0, 0, .16), [(.25, 0), (.33, .12), (.28, .43), (.20, .55)], 'marble_white', 24, pleats=.12)
    ring((0, 0, .59), .22, .025, 'gold_antique', n=24)
    for i in range(7):
        a = -1.0+i*.33
        leaf((0, 0, .56), (.34*sin(a), .04, .98+.10*cos(i)), .13, 'velvet_emerald')
        leaf((0, 0, .57), (.24*sin(a+.8), -.02, 1.16+.06*cos(i)), .10, 'sage')
    finish('marble_urn_planter', '大理石雕花白玫瑰花盆座', 'plants', price=1450)


def elegant_gold_tea_trolley():
    for sx in PAIR:
        for sy in PAIR:
            rod((sx*.45, sy*.24, 0), (sx*.45, sy*.24, .84), .028, 'gold_antique')
            cyl((sx*.45, sy*.24, .06), .07, .05, 'gold_antique', 12)
    for z, r in ((.30, .52), (.80, .56)):
        lathe((0, 0, z), [(r*.72, 0), (r, .05), (r*.86, .10)], 'marble_white', 24, aspect=.58)
        ring((0, 0, z+.09), r*.85, .018, 'gold_antique', n=28)
    finish('gold_tea_trolley', '宫廷双层金色下午茶推车', 'kitchen', price=2200, support_top_y=.90)


def elegant_medallion_rug():
    cyl((0, 0, .012), 1.02, .024, 'cream', 40)
    for r, m in ((.91, 'gold_antique'), (.76, 'velvet_burgundy'), (.58, 'gold_antique'), (.18, 'velvet_emerald')):
        ring((0, 0, .032), r, .015, m, n=32, k=5)
    for i in range(12):
        a = i*tau/12
        leaf((.18*cos(a), .18*sin(a), .04), (.46*cos(a+.18), .46*sin(a+.18), .04), .06, 'gold_antique')
    for i in range(32):
        a = i*tau/32
        rod((1.01*cos(a), 1.01*sin(a), .02), (1.12*cos(a), 1.12*sin(a), .02), .014, 'cream', n=5)
    finish('medallion_rug', '宫廷象牙白金线圆花毯', 'soft', price=980)


def elegant_crystal_floor_lamp():
    cyl((0, 0, .07), .37, .14, 'marble_white', 24)
    cyl((0, 0, .82), .045, 1.50, 'gold_antique', 14)
    for z in (.30, .58, .86, 1.12):
        ring((0, 0, z), .08, .018, 'glass', n=16, k=5)
        bead((0, 0, z), .045, 'glass', n=8)
    lathe((0, 0, 1.42), [(.18, 0), (.38, .12), (.44, .28)], 'cream', 24, pleats=.16)
    for i in range(12):
        t = i*tau/12
        rod((.42*cos(t), .42*sin(t), 1.36), (.42*cos(t), .42*sin(t), 1.23), .012, 'gold_antique')
    finish('crystal_floor_lamp', '水晶串珠镀金落地灯', 'lighting', price=1850, interact='toggle_light')


def elegant_cheval_mirror():
    _leg_set(.72, .35, .10)
    arch((0, .04, .10), .78, 1.78, .10, 'gold_antique', .06)
    box((0, -.05, .86), (.58, .025, 1.32), 'glass', .012)
    for sx in PAIR:
        rod((sx*.35, .02, .28), (sx*.35, .25, 1.33), .018, 'gold_antique')
    _rosette((0, -.08, 1.66), .09, 'gold_antique')
    finish('cheval_mirror', '复古金框落地椭圆试衣镜', 'bedroom', price=1600)


def elegant_palace_arch_frame():
    box((-.58, 0, .84), (.12, .25, 1.68), 'gold_antique', .025)
    box((.58, 0, .84), (.12, .25, 1.68), 'gold_antique', .025)
    arch((0, 0, .05), 1.28, 1.92, .18, 'gold_antique', .09)
    box((0, .02, .82), (1.08, .04, 1.38), 'glass', .01)
    for x in (-.38, 0, .38):
        rod((x, -.16, .17), (x, -.16, 1.62), .009, 'cream')
    finish('palace_arch_frame', '法式拱门金框落地大窗架', 'decor', price=2100)


def elegant_piggy_statue():
    cyl((0, 0, .07), .35, .14, 'marble_white', 24)
    ball((0, 0, .48), (.55, .40, .58), 'marble_white', n=16, k=9)
    ball((-.25, -.12, .67), (.18, .16, .18), 'marble_white', n=10)
    ball((.25, -.12, .67), (.18, .16, .18), 'marble_white', n=10)
    ball((0, -.21, .48), (.22, .10, .16), 'rose', n=10)
    for sx in PAIR:
        rod((sx*.15, -.09, .73), (sx*.21, -.10, .98), .025, 'gold_antique')
        star((sx*.21, -.11, 1.08), .09, .04, 'gold_antique')
    finish('piggy_statue', '大理石雕塑小猪天使半身像', 'decor', price=1900)


def elegant_royal_tea_service():
    cyl((0, 0, .018), .28, .036, 'gold_antique', 24)
    lathe((0, 0, .16), [(.19, 0), (.25, .08), (.22, .20), (.14, .27)], 'white', 20)
    ring((0, 0, .29), .15, .018, 'gold_antique', n=20)
    for sx in PAIR:
        lathe((sx*.31, 0, .10), [(.10, 0), (.13, .05), (.11, .18)], 'white', 16)
        ring((sx*.31, 0, .19), .10, .012, 'gold_antique', n=16)
    curve([(.16, -.02, .20), (.27, -.03, .24), (.28, -.03, .13)], .018, 'gold_antique')
    finish('royal_tea_service', '鎏金描边白瓷宫廷茶壶套装', 'decor', 'tabletop', price=620)


def elegant_velvet_crown():
    cyl((0, 0, .07), .28, .10, 'velvet_burgundy', 24)
    ring((0, 0, .12), .25, .028, 'gold_antique', n=24)
    for i in range(7):
        a = i*tau/7
        rod((.22*cos(a), .22*sin(a), .12), (.15*cos(a), .15*sin(a), .40), .018, 'gold_antique')
        star((.15*cos(a), .15*sin(a), .43), .05, .025, 'glass')
    ring((0, 0, .36), .14, .018, 'gold_antique', n=18)
    finish('velvet_crown', '丝绒垫皇冠宝石展示摆件', 'decor', 'tabletop', price=560)


def elegant_crystal_macaron_stand():
    cyl((0, 0, .03), .27, .06, 'silver', 20)
    rod((0, 0, .06), (0, 0, .67), .025, 'silver')
    for z, r in ((.18, .22), (.40, .18), (.61, .14)):
        cyl((0, 0, z), r, .035, 'glass', 20)
        for i, m in enumerate(('rose', 'rose', 'rose', 'rose')):
            a = i*tau/4
            ball((r*.48*cos(a), r*.48*sin(a), z+.07), (.10, .10, .055), m, n=8)
    star((0, 0, .76), .08, .035, 'gold_antique')
    finish('crystal_macaron_stand', '三层水晶银质马卡龙塔', 'decor', 'tabletop', price=720)


def elegant_swan_rose_vase():
    lathe((0, 0, .02), [(.20, 0), (.25, .08), (.18, .30), (.12, .40)], 'white', 20)
    curve([(.12, 0, .32), (.30, 0, .44), (.25, 0, .66), (.12, 0, .78)], .035, 'white', 7)
    curve([(.12, 0, .78), (.21, 0, .86), (.24, 0, .80)], .024, 'gold_antique', 6)
    for i in range(5):
        a = i*tau/5
        rod((0, 0, .38), (.12*cos(a), .12*sin(a), .70+.08*sin(a)), .012, 'forest')
        ball((.12*cos(a), .12*sin(a), .72+.08*sin(a)), (.10, .10, .07), 'velvet_burgundy', n=8)
    finish('swan_rose_vase', '金色天鹅造型陶瓷花瓶插玫瑰', 'decor', 'tabletop', price=680)


def elegant_cherub_clock():
    cyl((0, 0, .25), .20, .12, 'gold_antique', 20)
    ball((0, -.08, .50), (.31, .10, .31), 'white', n=12)
    ring((0, -.14, .50), .14, .018, 'gold_antique', FRONT, n=20)
    rod((0, -.16, .50), (.06, -.16, .58), .008, 'dark', n=5)
    for sx in PAIR:
        ball((sx*.23, 0, .47), (.16, .14, .30), 'white', n=10)
        star((sx*.22, -.10, .64), .05, .025, 'gold_antique')
    finish('cherub_clock', '巴洛克镀金天使造型座钟', 'decor', 'tabletop', price=780)


def elegant_perfume_tray():
    box((0, 0, .03), (.72, .42, .06), 'gold_antique', .04, seg=3)
    for x, r, h, m in ((-.22, .11, .26, 'glass'), (0, .10, .32, 'pink'), (.22, .12, .23, 'glass')):
        lathe((x, 0, .08), [(r*.72, 0), (r, .05), (r*.73, h*.72), (r*.45, h)], m, 16)
        cyl((x, 0, .08+h+.025), r*.22, .05, 'gold_antique', 12)
        star((x, -.05, .08+h+.07), .04, .02, 'gold_antique')
    finish('perfume_tray', '水晶切面香水瓶与金边托盘', 'decor', 'tabletop', price=740)


def elegant_hand_mirror_set():
    ring((-.16, 0, .28), .18, .028, 'gold_antique', n=22)
    cyl((-.16, 0, .28), .14, .018, 'glass', 20)
    rod((-.16, 0, .10), (-.16, 0, .01), .025, 'gold_antique')
    for i in range(7):
        rod((.10+i*.035, 0, .05), (.10+i*.035, 0, .27), .008, 'gold_antique', n=5)
        ball((.10+i*.035, 0, .29), (.018, .018, .05), 'white', n=6)
    box((.27, .02, .05), (.34, .20, .10), 'velvet_burgundy', .03)
    finish('hand_mirror_set', '鎏金手持化妆镜与珍珠梳', 'decor', 'tabletop', price=510)


def elegant_champagne_bucket():
    lathe((0, 0, .06), [(.25, 0), (.29, .06), (.22, .38)], 'silver', 20)
    ring((0, 0, .43), .22, .018, 'gold_antique', n=20)
    for x in (-.13, .13):
        lathe((x, 0, .06), [(.05, 0), (.07, .08), (.045, .31)], 'glass', 14)
        ring((x, 0, .37), .05, .01, 'gold_antique', n=12)
    finish('champagne_bucket', '银质香槟冰桶与双支高脚杯', 'decor', 'tabletop', price=660)


def elegant_boudoir_lamp():
    cyl((0, 0, .03), .22, .06, 'gold_antique', 20)
    cyl((0, 0, .26), .035, .45, 'gold_antique', 12)
    ball((0, 0, .55), (.22, .22, .22), 'glass', n=14, k=8)
    lathe((0, 0, .78), [(.13, 0), (.25, .10), (.30, .22)], 'cream', 20, pleats=.12)
    for i in range(10):
        a = i*tau/10
        bead((.29*cos(a), .29*sin(a), .60), .018, 'gold_antique', n=6)
    finish('boudoir_lamp', '水晶球金色流苏法式台灯', 'lighting', 'tabletop', price=590, interact='toggle_light')


def elegant_lace_fan_stand():
    cyl((0, 0, .05), .16, .10, 'gold_antique', 16)
    for i in range(9):
        a = -1.0+i*.25
        rod((0, 0, .10), (.34*sin(a), 0, .48+.30*cos(a)), .012, 'gold_antique', n=5)
    shape((0, 0, .48), [(-.34, 0), (-.26, .26), (0, .43), (.26, .26), (.34, 0)], .035, 'cream')
    for x in (-.24, -.12, 0, .12, .24):
        bead((x, -.03, .48+.35*(1-abs(x)/.34)), .018, 'gold_antique', n=6)
    finish('lace_fan_stand', '蕾丝羽扇与金色羽毛展示座', 'decor', 'tabletop', price=480)


def elegant_pearl_trinket_box():
    box((0, 0, .12), (.50, .36, .22), 'white', .06, seg=3)
    box((0, 0, .25), (.53, .39, .08), 'gold_antique', .04)
    ring((0, 0, .31), .16, .012, 'gold_antique', n=20)
    for i in range(10):
        a = i*tau/10
        bead((.18*cos(a), .14*sin(a), .34), .022, 'white', n=7)
    finish('pearl_trinket_box', '宫廷金边椭圆珍珠首饰盒', 'decor', 'tabletop', price=530)


def elegant_pair_candlesticks():
    for x in (-.18, .18):
        cyl((x, 0, .04), .13, .08, 'gold_antique', 16)
        lathe((x, 0, .08), [(.08, 0), (.06, .07), (.045, .22)], 'gold_antique', 14)
        cyl((x, 0, .47), .032, .43, 'white', 12)
        ring((x, 0, .23), .06, .012, 'gold_antique', n=14)
        ball((x, 0, .72), (.08, .08, .10), 'glow', n=8)
    finish('pair_candlesticks', '鎏金烛台与白色长蜡烛对组', 'lighting', 'tabletop', price=450, interact='toggle_light')


def elegant_sugar_creamer():
    for x, r, h in ((-.17, .15, .25), (.18, .10, .20)):
        lathe((x, 0, .03), [(r*.70, 0), (r, .05), (r*.72, h)], 'white', 18)
        ring((x, 0, .04+h), r*.74, .012, 'gold_antique', n=16)
        curve([(x+r*.65, 0, .15), (x+r, 0, .17), (x+r*.7, 0, .27)], .014, 'gold_antique')
    box((0, 0, .02), (.54, .30, .035), 'gold_antique', .015)
    finish('sugar_creamer', '白瓷鎏金双耳糖罐与奶盅', 'decor', 'tabletop', price=410)


def elegant_opera_glasses():
    for x in (-.14, .14):
        cyl((x, 0, .16), .10, .13, 'gold_antique', 16)
        ball((x, -.04, .31), (.18, .13, .13), 'gold_antique', n=12)
        cyl((x, -.10, .31), .08, .02, 'glass', 16, FRONT)
    rod((-.05, 0, .31), (.05, 0, .31), .016, 'gold_antique')
    box((0, .12, .10), (.44, .22, .16), 'velvet_burgundy', .04)
    finish('opera_glasses', '复古金色歌剧望远镜与丝绒袋', 'decor', 'tabletop', price=540)


def elegant_crystal_bonbon_dish():
    cyl((0, 0, .04), .13, .08, 'gold_antique', 16)
    lathe((0, 0, .12), [(.18, 0), (.30, .08), (.36, .16)], 'glass', 24, aspect=.70)
    ring((0, 0, .28), .35, .018, 'gold_antique', n=28)
    for i in range(8):
        a = i*tau/8
        ball((.22*cos(a), .22*sin(a), .22), (.10, .10, .07), 'rose' if i%2 else 'peach', n=8)
        leaf((.22*cos(a), .22*sin(a), .28), (.30*cos(a), .30*sin(a), .35), .045, 'gold_antique')
    finish('crystal_bonbon_dish', '宫廷玫瑰雕花玻璃糖果碗', 'decor', 'tabletop', price=470)


def elegant_gilt_violin_mini():
    ball((0, 0, .16), (.23, .13, .24), 'velvet_burgundy', n=12)
    ball((0, 0, .36), (.16, .11, .20), 'velvet_burgundy', n=12)
    rod((0, 0, .43), (0, 0, .83), .018, 'gold_antique')
    box((0, 0, .64), (.035, .05, .33), 'oak', .008)
    for x in (-.012, .012):
        rod((x, -.04, .45), (x, -.04, .84), .004, 'silver', n=5)
    box((.28, .04, .09), (.46, .24, .11), 'velvet_burgundy', .03)
    finish('gilt_violin_mini', '鎏金小提琴与丝绒展示架', 'music', 'tabletop', price=560)


def elegant_tabletop_mirror():
    cyl((0, 0, .04), .18, .08, 'marble_white', 16)
    rod((0, 0, .08), (0, 0, .38), .018, 'gold_antique')
    ring((0, 0, .52), .27, .028, 'gold_antique', n=24)
    cyl((0, 0, .52), .23, .018, 'glass', 22)
    for i in range(14):
        a = i*tau/14
        bead((.30*cos(a), .30*sin(a), .52), .018, 'cream', n=6)
    finish('tabletop_mirror', '精美蕾丝蕾边金框小桌镜', 'decor', 'tabletop', price=430)


def elegant_rose_hatbox():
    cyl((0, 0, .12), .31, .24, 'cream', 24)
    ring((0, 0, .25), .31, .022, 'gold_antique', n=24)
    curve([(-.31, -.02, .15), (0, -.04, .20), (.31, -.02, .15)], .018, 'gold_antique')
    for i in range(7):
        a = i*tau/7
        leaf((0, 0, .26), (.17*cos(a), .17*sin(a), .37), .06, 'forest')
        ball((.17*cos(a), .17*sin(a), .39), (.10, .10, .07), 'velvet_burgundy', n=8)
    finish('rose_hatbox', '白玫瑰与金丝带圆礼盒', 'decor', 'tabletop', price=520)


def elegant_ribbon_wall_mirror():
    ring((0, 0, .62), .43, .045, 'gold_antique', FRONT, n=28)
    cyl((0, 0, .62), .35, .025, 'glass', 28, FRONT)
    shape((0, 0, 1.10), [(-.18, 0), (-.38, .17), (-.16, .28), (0, .11), (.16, .28), (.38, .17), (.18, 0), (0, .11)], .035, 'velvet_burgundy', FRONT)
    rod((-.38, 0, .26), (-.38, 0, .05), .016, 'gold_antique')
    rod((.38, 0, .26), (.38, 0, .05), .016, 'gold_antique')
    finish('ribbon_wall_mirror', '法式蝴蝶结鎏金椭圆壁镜', 'wall', 'wall', price=1100)


def elegant_royal_pig_portrait():
    box((0, 0, .64), (.78, .06, 1.05), 'gold_antique', .035)
    box((0, 0, .64), (.66, .02, .91), 'velvet_navy', .012)
    ball((0, 0, .55), (.36, .04, .38), 'white', n=12)
    ball((-.13, -.02, .79), (.15, .04, .16), 'white', n=10)
    ball((.13, -.02, .79), (.15, .04, .16), 'white', n=10)
    ball((0, -.04, .52), (.13, .03, .10), 'rose', n=8)
    star((0, -.05, .92), .12, .03, 'gold_antique')
    finish('royal_pig_portrait', '宫廷皇冠小猪鎏金油画肖像', 'wall', 'wall', price=980)


def elegant_baroque_medallion():
    ring((0, 0, .57), .40, .07, 'gold_antique', FRONT, n=28)
    ring((0, 0, .57), .29, .025, 'marble_white', FRONT, n=24)
    _rosette((0, -.02, .57), .12, 'gold_antique')
    for i in range(8):
        a = i*tau/8
        leaf((.26*cos(a), 0, .57+.26*sin(a)), (.43*cos(a), 0, .57+.43*sin(a)), .06, 'gold_antique')
    finish('baroque_medallion', '巴洛克金箔浮雕装饰墙牌', 'wall', 'wall', price=760)


def elegant_velvet_drape_valance():
    box((0, 0, .92), (1.48, .04, .14), 'gold_antique', .018)
    for x in (-.62, -.31, 0, .31, .62):
        curve([(x, 0, .88), (x*.92, 0, .55), (x*.76, 0, .18)], .09, 'velvet_burgundy', 6)
        bead((x*.76, 0, .16), .045, 'gold_antique', n=8)
    shape((0, 0, 1.14), [(-.74, 0), (-.42, .16), (0, .20), (.42, .16), (.74, 0), (.60, -.17), (0, -.24), (-.60, -.17)], .035, 'cream', FRONT)
    finish('velvet_drape_valance', '丝绒垂幔流苏法式装饰帘', 'wall', 'wall', price=1150)


def elegant_crystal_wall_sconce():
    box((0, 0, .58), (.20, .04, .46), 'gold_antique', .025)
    for sx in PAIR:
        rod((0, 0, .60), (sx*.24, 0, .78), .025, 'gold_antique')
        lathe((sx*.29, 0, .81), [(.08, 0), (.15, .08), (.18, .24)], 'white', 16, pleats=.12)
        bead((sx*.29, 0, .55), .06, 'glass', n=8)
        rod((sx*.29, 0, .55), (sx*.29, 0, .30), .012, 'glass', n=6)
    finish('crystal_wall_sconce', '水晶垂坠双头镀金壁灯', 'lighting', 'wall', price=820, interact='toggle_light')


def elegant_porcelain_wall_plates():
    for x, z, r in ((-.28, .72, .25), (.28, .72, .25), (0, .34, .30)):
        cyl((x, 0, z), r, .035, 'white', 24, FRONT)
        ring((x, 0, z), r*.86, .018, 'gold_antique', FRONT, n=22)
        for i in range(6):
            a = i*tau/6
            leaf((x+r*.16*cos(a), 0, z+r*.16*sin(a)), (x+r*.62*cos(a), 0, z+r*.62*sin(a)), .04, 'velvet_emerald')
    finish('porcelain_wall_plates', '法式金边瓷盘花卉挂墙组', 'wall', 'wall', price=930)


def elegant_gilt_wall_clock():
    ring((0, 0, .62), .40, .06, 'gold_antique', FRONT, n=28)
    cyl((0, 0, .62), .31, .03, 'white', 24, FRONT)
    for i in range(12):
        a = i*tau/12
        rod((.23*cos(a), 0, .62+.23*sin(a)), (.28*cos(a), 0, .62+.28*sin(a)), .009, 'gold_antique', n=5)
    rod((0, -.03, .62), (.11, -.03, .72), .008, 'dark', n=5)
    rod((0, -.04, .62), (-.06, -.04, .47), .008, 'dark', n=5)
    for sx in PAIR:
        leaf((sx*.37, 0, .47), (sx*.53, 0, .26), .07, 'gold_antique')
    finish('gilt_wall_clock', '鎏金卷草纹古典挂墙钟', 'wall', 'wall', price=880)


def elegant_grand_chandelier():
    rod((0, 0, 1.48), (0, 0, .92), .035, 'gold_antique')
    cyl((0, 0, .88), .17, .08, 'gold_antique', 20)
    for tier, (z, r, n) in enumerate(((.78, .24, 6), (.58, .43, 8), (.36, .60, 10))):
        ring((0, 0, z), r, .028, 'gold_antique', n=12)
        for i in range(n):
            a = i*tau/n
            rod((r*cos(a), r*sin(a), z), (.75*r*cos(a), .75*r*sin(a), z-.20), .016, 'gold_antique')
            bead((.75*r*cos(a), .75*r*sin(a), z-.26), .075, 'glass', n=5)
    ball((0, 0, .54), (.20, .20, .20), 'glow', n=12)
    finish('grand_chandelier', '多层璀璨宫廷水晶大吊灯', 'lighting', 'ceiling', price=2600, interact='toggle_light')


def elegant_silk_drum_light():
    rod((0, 0, .94), (0, 0, .48), .025, 'gold_antique')
    cyl((0, 0, .40), .46, .10, 'gold_antique', 28)
    lathe((0, 0, .38), [(.40, 0), (.46, .10)], 'cream', 28, pleats=.16)
    ring((0, 0, .28), .42, .024, 'gold_antique', n=28)
    for i in range(16):
        a = i*tau/16
        bead((.43*cos(a), .43*sin(a), .32), .018, 'glass', n=6)
    ball((0, 0, .30), (.18, .18, .12), 'glow', n=10)
    finish('silk_drum_light', '丝绸百褶金环法式宫廷吸顶灯', 'lighting', 'ceiling', price=1900, interact='toggle_light')


def elegant_gilt_birdcage_lamp():
    rod((0, 0, 1.28), (0, 0, .80), .025, 'gold_antique')
    ring((0, 0, .70), .36, .025, 'gold_antique', n=24)
    ring((0, 0, .34), .28, .022, 'gold_antique', n=24)
    for i in range(12):
        a = i*tau/12
        curve([(.36*cos(a), .36*sin(a), .70), (.29*cos(a), .29*sin(a), .48), (.28*cos(a), .28*sin(a), .34)], .012, 'gold_antique', 5)
    cyl((0, 0, .56), .07, .24, 'glow', 14)
    for i in range(5):
        a = i*tau/5
        leaf((0, 0, .41), (.18*cos(a), .18*sin(a), .22), .05, 'velvet_emerald')
    finish('gilt_birdcage_lamp', '鎏金鸟笼造型玫瑰吊挂灯饰', 'lighting', 'ceiling', price=1750, interact='toggle_light')


def build():
    elegant_salon_sofa()
    elegant_throne_chair()
    elegant_chaise_lounge()
    elegant_marble_coffee_table()
    elegant_banquet_table()
    elegant_medallion_chair()
    elegant_royal_bed()
    elegant_triptych_vanity()
    elegant_tufted_stool()
    elegant_white_grand_piano()
    elegant_concert_harp()
    elegant_roman_pillar()
    elegant_vitrine_cabinet()
    elegant_bombe_dresser()
    elegant_gilt_screen()
    elegant_marble_urn_planter()
    elegant_gold_tea_trolley()
    elegant_medallion_rug()
    elegant_crystal_floor_lamp()
    elegant_cheval_mirror()
    elegant_palace_arch_frame()
    elegant_piggy_statue()
    elegant_royal_tea_service()
    elegant_velvet_crown()
    elegant_crystal_macaron_stand()
    elegant_swan_rose_vase()
    elegant_cherub_clock()
    elegant_perfume_tray()
    elegant_hand_mirror_set()
    elegant_champagne_bucket()
    elegant_boudoir_lamp()
    elegant_lace_fan_stand()
    elegant_pearl_trinket_box()
    elegant_pair_candlesticks()
    elegant_sugar_creamer()
    elegant_opera_glasses()
    elegant_crystal_bonbon_dish()
    elegant_gilt_violin_mini()
    elegant_tabletop_mirror()
    elegant_rose_hatbox()
    elegant_ribbon_wall_mirror()
    elegant_royal_pig_portrait()
    elegant_baroque_medallion()
    elegant_velvet_drape_valance()
    elegant_crystal_wall_sconce()
    elegant_porcelain_wall_plates()
    elegant_gilt_wall_clock()
    elegant_grand_chandelier()
    elegant_silk_drum_light()
    elegant_gilt_birdcage_lamp()
