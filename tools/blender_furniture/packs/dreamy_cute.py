"""Dreamy Cute • a nursery of pearl, sorbet, shell and starlight motifs."""
from math import cos, pi, sin, tau

SERIES_LABEL = '梦幻甜点少女'

from kit import ball, box, curve, cyl, finish, heart, lathe, ring, rod, star, tube
from packs.dreamy_cute_motifs import (
    FACE, FLAT, PAIR, SPECTRUM, bead, bead_feet, bow, cloud, crescent, muzzle,
    orbit, pony, rainbow, scallop,
)


def bed():
    bead_feet(.633, .895, .21)
    box((0, 0, .248), (1.56, 2.14, .224), "rose", .083)
    box((0, -.008, .425), (1.51, 2, .258), "cream", .117)
    cloud((0, .983, .865), 1.733, .175, "pink")
    cloud((0, .904, .855), 1.588, .056, "white")
    box((0, .98, .498), (1.52, .159, .542), "pink", .076)
    star((0, .855, 1.063), .126, .047, "gold")
    for i in PAIR:
        box((i*.367, .626, .603), (.682, .455, .228), "blush", .106, (.156, 0, 0))
        box((i*.740, -.303, .438), (.126, 1.442, .351), "lilac", .061)
    box((0, -.32, .555), (1.619, 1.47, .269), "lilac", .129)
    box((0, .288, .669), (1.594, .263, .132), "sky", .065)
    for x, y, r in ((-.515, -.26, .096), (.37, -.74, .112), (.446, -.136, .163),
                    (.006, -.33, .102), (-.381, -.729, .084)):
        star((x, y, .693), r, .025, "white" if x > .1 else "yellow", FLAT)
    crescent((-.099, -.343, .697), .269, .026, "yellow", FLAT)
    finish("cloud_bed", "云端星月公主床", "bedroom", "floor", price=2380, interact="lie")


def soft_seats():
    bead_feet(.724, .345, .208)
    box((0, 0, .243), (1.76, .902, .235), "rose", .106)
    for i in range(-3, 4):
        a = i*.283
        ball((.362*i*.703, .309-.046*i*i, .714-.047*i*i*.44),
             (.488, .362, 1.029-.039*i*i), "blush" if i%2 else "pink",
             (-.168, a, 0), 12, 8)
    for i in PAIR:
        box((i*.372, -.105, .408), (.745, .773, .22), "blush", .103)
        ball((i*.79, -.146, .512), (.364, .78, .434), "pink", (.192, 0, 0))
    bead((0, .049, .618), (.348, .283, .348), "white")
    finish("shell_sofa", "粉贝珍珠双人沙发", "living", "floor", price=1860, interact="sit")

    ball((0, 0, .29), (1.055, 1.01, .609), "sky", n=16, k=10)
    for i in range(-2, 3):
        ball((i*.191, .302-.085*i*i, .486-.033*i*i), (.38, .418, .716-.045*i*i),
             "ice" if i%2 else "sky", (-.291, i*.206, 0))
    ball((0, -.189, .439), (.782, .69, .288), "white", (.145, 0, 0))
    star((.008, .054, .673), .144, .101, "yellow")
    for i in PAIR:
        bead((i*.409, -.245, .37), (.164, .229, .251), "sky")
    finish("beanbag", "棉花糖懒人沙发", "leisure", "floor", price=795, interact="sit")


def vanity():
    bead_feet(.574, .253, .68, "cream")
    box((0, 0, .639), (1.275, .554, .215), "rose", .05)
    box((0, 0, .748), (1.44, .684, .104), "cream", .046)
    for i in PAIR:
        box((i*.309, -.296, .645), (.587, .062, .156), "pink", .03)
        heart((i*.309, -.343, .646), .089, .082, .048, "gold")
        rod((i*.398, .265, .782), (i*.398, .265, 1.313), .032, "gold", .021)
        bead((i*.398, .265, 1.324), (.084,)*3, "gold")
        rod((i*.398, .265, 1.219), (i*.325, .265, 1.219), .029, "gold")
    ball((0, .262, 1.209), (.76, .146, .949), "pink", n=20, k=10)
    ball((0, .21, 1.209), (.663, .084, .851), "ice", n=20, k=9)
    heart((0, .175, 1.654), .191, .168, .067, "rose")
    finish("heart_vanity", "桃心雕花梳妆台", "bedroom", "floor", price=1790, support_top_y=.8)

    lathe((0, 0, 0), [(.225, 0), (.234, .021), (.206, .049), (.119, .07),
          (.083, .179), (.14, .287), (.228, .32)], "cream")
    ring((0, 0, .18), .089, .017, "gold")
    ball((0, 0, .352), (.642, .642, .245), "pink", n=20, k=9)
    ring((0, 0, .354), .319, .011, "blush")
    bow((0, -.32, .33), .331, tails=True)
    finish("bow_stool", "蝴蝶结软绒圆凳", "bedroom", "floor", price=440, interact="sit")


def cabinetry():
    bead_feet(.446, .226, .379, "sky")
    cloud((0, .077, .341), 1.436, .068, "sky", FLAT)
    cloud((0, .077, .392), 1.5, .076, "white", FLAT)
    finish("cloud_table", "奶霜云朵茶几", "living", "floor", price=720, support_top_y=.43)

    bead_feet(.508, .22, .153)
    box((0, 0, .967), (1.226, .587, 1.712), "lilac", .08)
    for i in PAIR:
        box((i*.281, -.299, .956), (.548, .089, 1.537), "blush", .04)
        box((i*.281, -.347, .941), (.447, .025, 1.411), "cream", .012)
        bead((i*.088, -.392, .921), (.09, .088, .09), "gold")
        star((i*.291, -.373, 1.37), .106, .029, "pink")
    box((0, -.028, 1.795), (1.326, .714, .131), "rose", .064)
    for i in range(-3, 4):
        ball((i*.186, -.32, 1.784), (.22, .202, .283), "pink" if i%2 else "white")
    bow((0, -.398, 1.856), .359)
    finish("candy_wardrobe", "糖果屋波浪衣橱", "bedroom", "floor", price=1860)

    for i, color in enumerate(("mint", "sky", "lilac")):
        x = (i-1)*.421
        for j in range(i+1):
            z = .381*j
            for side in PAIR:
                box((x+.188*side, 0, z+.186), (.047, .412, .373), color, .018, seg=1)
            box((x, 0, z+.027), (.42, .419, .054), color, .02, seg=1)
            box((x, .179, z+.209), (.356, .046, .329), "cream", .011, seg=1)
        box((x, 0, .381*(i+1)), (.444, .427, .051), color, .022)
    rainbow((.416, .066, 1.178), .206, .019, SPECTRUM[:4], 10)
    finish("rainbow_steps", "彩虹阶梯展示架", "study", "floor", price=1030)

    bead_feet(.228, .21, .392, "pink")
    box((0, -.015, .407), (.572, .534, .139), "blush", .061)
    for i in PAIR:
        rod((i*.19, .199, .414), (i*.19, .244, .851), .033, "pink")
    heart((0, .247, .837), .716, .645, .124, "rose")
    heart((0, .189, .833), .578, .517, .047, "blush")
    bow((0, .114, .662), .205)
    finish("heart_chair", "桃心软垫餐椅", "living", "floor", price=535, interact="sit")

    lathe((0, 0, 0), [(.362, 0), (.369, .028), (.325, .075), (.15, .117),
          (.092, .242), (.092, .506), (.153, .594), (.383, .661)], "mint")
    for z in (.226, .496):
        ring((0, 0, z), .104, .019, "gold")
    scallop((0, 0, .695), 1.238, 1.238, .09, 8, "blush", FLAT)
    cyl((0, 0, .726), .326, .028, "yellow", 32)
    finish("petal_table", "雏菊花瓣圆桌", "living", "floor", price=940, support_top_y=.74)


def dressers():
    box((0, 0, .067), (.906, .41, .134), "lilac", .066)
    for y, m, r, w in ((0, "gold", .392, .06), (-.031, "lilac", .34, .037)):
        pts = [(-r, y, .105)] + [(r*cos(i*pi/18), y, 1.34+r*sin(i*pi/18))
                                     for i in range(18, -1, -1)] + [(r, y, .105)]
        tube(pts, w, m, 8)
    box((0, 0, .739), (.708, .048, 1.229), "ice", .021)
    cyl((0, 0, 1.34), .351, .048, "ice", 32, FACE)
    crescent((.013, -.068, 1.706), .219, .069, "yellow")
    for i in PAIR:
        star((i*.381, -.078, 1.241+.123*i), .117, .044, "glow")
    finish("moon_mirror", "星月拱门穿衣镜", "bedroom", "floor", price=1280)

    bead_feet(.342, .188, .152)
    box((0, 0, .681), (.848, .485, 1.14), "cream", .053)
    for j, m in enumerate(SPECTRUM[1:]):
        box((0, -.259, .265+.207*j), (.769, .086, .193), m, .04)
        for i in PAIR:
            bead((i*.236, -.328, .265+.207*j), (.076,)*3, "cream")
    box((0, 0, 1.25), (.914, .579, .084), "blush", .038)
    finish("sorbet_chest", "果子糖五斗柜", "bedroom", "floor", price=1220, support_top_y=1.292)


def plush():
    ball((0, 0, .519), (.931, .739, 1.028), "caramel", n=16, k=10)
    ball((0, -.292, .456), (.662, .214, .633), "cream")
    ball((0, -.055, 1.169), (1.164, .896, .923), "caramel", n=20, k=12)
    for i in PAIR:
        ball((i*.397, -.004, 1.514), (.419, .282, .425), "caramel")
        bead((i*.409, -.112, 1.531), (.255, .098, .271), "blush")
        ball((i*.468, -.088, .572), (.341, .385, .621), "caramel", (-.36, -i*.46, 0))
        ball((i*.349, -.355, .248), (.475, .514, .493), "caramel")
        bead((i*.349, -.573, .249), (.283, .104, .31), "blush")
    muzzle((0, -.478, 1.178), 1.133)
    bow((0, -.394, .81), .551, "rose", "gold", True)
    finish("teddy", "焦糖大熊抱抱偶", "toys", "floor", price=1470)

    pony((0, 0, 0), 1.31)
    finish("unicorn", "彩虹鬃毛独角兽", "toys", "floor", price=1390)

    ball((0, 0, .363), (.587, .526, .713), "blush", n=16, k=9)
    ball((0, -.038, .861), (.86, .664, .693), "white", n=16, k=10)
    for i in PAIR:
        ball((i*.412, -.019, .748), (.282, .358, .813), "white", (-.25, -i*.277, 0))
        ball((i*.434, -.166, .736), (.167, .091, .664), "blush", (-.25, -i*.277, 0))
        ball((i*.208, -.203, .416), (.173, .21, .344), "white", (-.564, -.214*i, 0))
        ball((i*.182, -.211, .117), (.236, .349, .235), "white")
    muzzle((0, -.346, .849), .797)
    bow((.31, -.204, 1.089), .302, "lilac")
    heart((0, -.312, .338), .274, .263, .122, "rose")
    finish("lop_bunny", "垂耳兔软绒玩偶", "toys", "floor", price=890)


def playroom():
    lathe((0, 0, 0), [(.276, 0), (.276, .046), (.212, .073), (.128, .094),
                     (.094, .125)], "mint")
    rod((0, 0, .105), (0, 0, 1.25), .023, "gold")
    lathe((0, 0, .923), [(.112, 0), (.149, .147), (.159, .178)], "caramel")
    ring((0, 0, 1.102), .155, .016, "cream")
    for i, x, y, a in orbit(8):
        if i%2:
            rod((.135*x, .135*y, 1.071), (.254*x, .254*y, 1.442), .009, "gold")
        ball((.168*x, .168*y, 1.599), (.502, .273, .864),
             "glow" if i%2 else "pink", (0, .204, a))
    ball((0, 0, 1.684), (.527, .527, .716), "glow")
    star((0, -.158, 1.012), .076, .04, "yellow")
    finish("balloon_lamp", "热气球落地灯", "living", "floor", price=1320, interact="toggle_light")

    cyl((0, 0, .048), .808, .096, "mint", 32)
    for i in range(12):
        a = i*pi/6+pi/12
        x, y = cos(a), sin(a)
        if y > -.85:
            box((x*.741, y*.741, .523), (.052, .408, .977),
                "blush" if i%2 else "cream", .016, (0, 0, a), 1)
        bead((x*.741, y*.741, 1.016), (.245, .429, .244),
             "rose" if i%2 else "pink", (0, 0, a))
    for side in PAIR:
        ball((side*.415, -.643, .551), (.19, .157, .988), "lilac")
        bow((side*.41, -.73, .465), .218)
    lathe((0, 0, 1.019), [(.864, 0), (.831, .108), (.647, .305),
          (.432, .459), (.19, .593), (.044, .716)], "sky", 24)
    star((0, 0, 1.79), .151, .067, "yellow")
    ball((0, .169, .167), (.725, .657, .212), "pink")
    finish("play_tent", "马卡龙圆顶帐篷", "play", "floor", price=1730)

    for j, m in enumerate(("violet", "lilac", "sky", "ice", "blush")):
        cyl((0, 0, .013+.001*j), 1.036-j*.15, .025, m, 40)
    for i, x, y, a in orbit(28):
        rod((x*1.023, y*1.023, .013), (x*1.124, y*1.124, .013), .017,
            "lilac" if i%2 else "cream", .012, 5)
    for i, x, y, a in orbit(9):
        star((x*.742, y*.742, .029), .092 if i%2 else .061, .009, "cream", FLAT)
    crescent((-.061, 0, .032), .372, .009, "yellow", FLAT)
    star((.162, 0, .032), .131, .01, "white", FLAT)
    finish("nebula_rug", "星云流苏圆地毯", "soft", "floor", price=760)


def study():
    bead_feet(.247, .18, .134)
    box((0, 0, .298), (.612, .45, .413), "pink", .069)
    box((0, 0, .508), (.676, .514, .084), "cream", .039)
    for z in (.205, .378):
        box((0, -.218, z), (.538, .095, .159), "blush", .042)
        bow((0, -.28, z), .184)
    finish("nightstand", "蝴蝶结床头柜", "bedroom", "floor", price=640, support_top_y=.55)

    for i in PAIR:
        tube([(j*.115, i*.177, .033+j*j*.0031) for j in range(-6, 7)], .033, "honey", 8)
        for j in PAIR:
            rod((.316*j, .179*i, .065), (.251*j, .145*i, .351), .039, "pink")
        cloud((0, .191*i, .495), .677, .067, "white")
    ball((0, 0, .364), (.884, .353, .241), "sky")
    ball((.378, 0, .564), (.255, .241, .64), "sky", (0, .206, 0))
    ball((.482, 0, .816), (.478, .282, .278), "sky", (0, .213, 0))
    for i in PAIR:
        bead((.453, i*.132, .848), (.046,)*3, "dark")
        bead((.351, i*.068, .968), (.088, .071, .137), "sky")
        star((0, .239*i, .462), .072, .037, "yellow")
    for j, m in enumerate(("rose", "pink", "lilac")):
        bead((.283-j*.037, 0, .844-j*.099), (.208, .219, .162), m)
    bead((-.484, 0, .317), (.267, .151, .175), "pink", (0, -.653, 0))
    finish("rocking_horse", "云朵摇摇木马", "play", "floor", price=1040, interact="sit")

    ring((0, 0, .057), .536, .057, "lilac", n=26, k=8)
    curve([(0, .5, .05), (0, .586, .676), (0, .55, 1.426), (0, .325, 1.811),
           (0, -.038, 1.888)], .049, "gold", 9, 4)
    for i in PAIR:
        rod((0, -.036, 1.878), (i*.386, -.05, 1.491), .017, "gold")
        rod((i*.386, -.05, 1.491), (i*.43, -.044, .481), .018, "gold")
    rod((-.471, -.05, 1.485), (.471, -.05, 1.485), .026, "rose")
    for i in range(-3, 4):
        ball((i*.123, .128, .82), (.187, .258, .934-.029*i*i),
             "pink" if i%2 else "white", (-.24, i*.069, 0))
    ball((0, -.066, .481), (.992, .663, .25), "blush")
    bow((0, -.146, 1.513), .29)
    finish("swing", "糖果条纹秋千椅", "leisure", "floor", price=1630, interact="sit")

    bead_feet(.64, .259, .735, "lilac")
    box((0, 0, .692), (1.374, .568, .171), "pink", .035)
    box((0, 0, .786), (1.529, .717, .088), "blush", .04)
    for side in PAIR:
        box((side*.345, -.293, .679), (.639, .06, .143), "lilac", .022)
        heart((side*.345, -.339, .675), .088, .077, .047, "gold")
    for i in range(-7, 8):
        bead((.096*i, -.337, .748), (.117, .061, .103), "white")
    finish("lace_desk", "蕾丝边甜心书桌", "study", "floor", price=1250, support_top_y=.83)


def build():
    from packs.dreamy_cute_gifts import gifts, hanging

    bed()
    soft_seats()
    vanity()
    cabinetry()
    dressers()
    plush()
    playroom()
    study()
    gifts()
    hanging()

