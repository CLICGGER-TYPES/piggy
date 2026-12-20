"""Dreamy Cute • table treasures, wall pieces and floating lights."""
from math import pi, sin, cos

from kit import (
    ball, box, curve, cyl, finish, heart, lathe, leaf, ring, rod, star, tube,
)
from packs.dreamy_cute_motifs import (
    FACE, FLAT, PAIR, SPECTRUM, bead, bow, cloud, crescent, dial, muzzle,
    orbit, pony, rainbow, scallop,
)


def gifts():
    lathe((0, 0, 0), [(.129, 0), (.144, .015), (.133, .055), (.145, .066)], "pink")
    ring((0, 0, .051), .137, .009, "gold")
    rod((0, 0, .044), (0, 0, .264), .017, "gold")
    for i, x, y, a in orbit(3, pi/2):
        px, py = .096*x, .096*y
        rod((px, py, .06), (px, py, .263), .005, "gold", n=6)
        m = ("mint", "blush", "sky")[i]
        bead((px, py, .143), (.113, .043, .061), m, (0, 0, a+pi/2))
        bead((px-.04*y, py+.04*x, .172), (.047, .045, .071), m)
        for side in PAIR:
            rod((px-.031*y*side, py+.031*x*side, .128),
                (px-.043*y*side, py+.043*x*side, .093), .008, "cream", n=5)
    lathe((0, 0, .235), [(.16, 0), (.16, .021), (.1, .045), (.031, .108)], "rose")
    for i, x, y, a in orbit(12):
        bead((.144*x, .144*y, .236), (.054, .081, .055), "white" if i%2 else "pink",
             (0, 0, a))
    star((0, 0, .36), .046, .028, "yellow")
    finish("music_box", "旋转木马八音盒", "music", "tabletop", price=770, interact="play")

    box((0, 0, .022), (.475, .118, .044), "lilac", .019)
    rainbow((0, 0, .072), .173, .0145, ("neon", "pink", "glow", "mint", "sky", "lilac"))
    finish("rainbow_light", "彩虹糖小夜灯", "decor", "tabletop", price=420, interact="toggle_light")

    cloud((0, 0, .058), .326, .129, "lilac")
    crescent((-.031, 0, .224), .157, .071, "glow")
    star((.042, 0, .226), .085, .058, "neon")
    rod((.047, 0, .121), (.047, 0, .178), .005, "gold")
    for i in PAIR:
        bead((.065*i, -.069, .06), (.023,)*3, "white")
    finish("moon_light", "弯月抱星水晶灯", "decor", "tabletop", price=480, interact="toggle_light")

    sweets()
    trinkets()
    small_worlds()
    perfumes()
    tiny_tea()


def sweets():
    cyl((0, 0, .007), .192, .014, "gold", 32)
    for j, r in enumerate((.165, .127, .089)):
        z = .014+.091*j
        cyl((0, 0, z+.042), r, .084, "blush" if j != 1 else "pink", 24)
        lathe((0, 0, z+.064), [(r+.006, 0), (r+.006, .016), (r-.004, .028)], "cream", 24)
        for i, x, y, a in orbit(8-j*2):
            bead((r*x, r*y, z+.065), (.029, .037, .047 if i%2 else .028), "cream", (0, 0, a))
    for i, x, y, a in orbit(5):
        bead((.057*x, .057*y, .314), (.053, .054, .072), "berry")
        bead((.057*x, .057*y, .345), (.033, .018, .011), "green", (0, 0, a))
    rod((0, 0, .288), (0, 0, .398), .009, "sky")
    bead((0, 0, .409), (.025, .025, .047), "glow")
    finish("birthday_cake", "草莓奶油庆生蛋糕", "kitchen", "tabletop", price=535)

    box((0, 0, .03), (.351, .219, .06), "lilac", .012)
    box((0, .127, .13), (.353, .024, .218), "lilac", .011, (-.23, 0, 0))
    box((0, .109, .129), (.318, .016, .182), "blush", .007, (-.23, 0, 0))
    bow((0, .078, .165), .118, "rose", "gold", True)
    for i, m in enumerate(SPECTRUM):
        x, y = i%3*.106-.106, i//3*.096-.053
        cyl((x, y, .084), .039, .016, "cream", 12)
        for side in PAIR:
            bead((x, y, .085+side*.017), (.093, .093, .028), m)
    finish("macarons", "马卡龙甜点礼盒", "cafe", "tabletop", price=325)


def trinkets():
    cyl((0, 0, .143), .117, .086, "sky", 28, FACE)
    dial((0, -.042, .143), .107)
    for i in PAIR:
        rod((i*.056, 0, .077), (i*.087, 0, .006), .01, "gold")
        rod((i*.047, 0, .215), (i*.086, 0, .29), .007, "gold")
        lathe((i*.072, 0, .261), [(.064, 0), (.056, .021), (.028, .035), (.008, .039)],
              "rose", 14, (0, i*.494, 0))
    rod((0, 0, .228), (0, 0, .286), .006, "gold")
    bead((0, 0, .289), (.044, .024, .019), "gold")
    finish("alarm_clock", "糖豆双铃小闹钟", "bedroom", "tabletop", price=385)

    box((0, 0, .117), (.424, .144, .23), "pink", .061)
    curve([(-.133, 0, .203), (-.121, 0, .276), (0, 0, .292),
           (.121, 0, .276), (.133, 0, .203)], .013, "gold")
    for i in PAIR:
        cyl((.139*i, -.074, .109), .059, .019, "lilac", 18, FACE)
        cyl((.139*i, -.083, .109), .041, .013, "violet", 18, FACE)
        bead((.139*i, -.093, .109), (.035,)*3, "pink")
        bead((.157*i, -.058, .199), (.034,)*3, "cream")
    heart((0, -.076, .12), .185, .168, .029, "rose")
    cyl((0, -.092, .124), .054, .01, "ice", 20, FACE)
    cyl((0, -.099, .124), .018, .01, "gold", 12, FACE)
    finish("heart_player", "桃心唱片随身听", "music", "tabletop", price=740, interact="play")

    for i in range(-3, 4):
        a = .241*i
        ball((.197*sin(a), .014, .044), (.089, .25-.009*i*i, .088),
             "rose" if i%2 else "pink", (0, 0, a))
        ball((.175*sin(a), .127, .135-.006*i*i), (.081, .059, .257-.009*i*i),
             "pink" if i%2 else "blush", (-.29, a, 0))
    ball((0, -.007, .083), (.271, .194, .058), "cream")
    ball((0, -.009, .152), (.115,)*3, "white", n=16, k=9)
    bead((0, -.112, .063), (.046,)*3, "gold")
    finish("pearl_case", "粉贝珍珠首饰盒", "bedroom", "tabletop", price=580)


def small_worlds():
    lathe((0, 0, 0), [(.104, 0), (.114, .016), (.101, .034), (.097, .073), (.111, .085)], "lilac")
    ring((0, 0, .073), .101, .009, "gold")
    pony((0, 0, .085), .157)
    ball((0, 0, .181), (.281,)*3, "glass", n=18, k=11)
    for i, x, y, a in orbit(7):
        bead((.086*x, .065*y, .126+i*.019), (.011,)*3, "white")
    finish("snow_globe", "独角兽水晶球", "toys", "tabletop", price=535)

    scallop((0, 0, .009), .269, .269, .017, 9, "sky", FLAT)
    lathe((0, 0, .017), [(.058, 0), (.067, .012), (.076, .108), (.075, .139),
          (.065, .139), (.063, .111), (.052, .026)], "white")
    cyl((0, 0, .144), .064, .006, "cocoa")
    ring((.077, 0, .089), .042, .012, "sky", FACE, 18)
    cloud((0, -.073, .089), .109, .014, "sky")
    for x, y in ((-.024, 0), (.013, -.025), (.02, .018)):
        box((x, y, .156), (.037, .036, .033), "blush", .011, (.235, .326, .42))
    finish("cloud_mug", "棉花糖可可杯", "kitchen", "tabletop", price=190)

    lathe((0, 0, 0), [(.111, 0), (.118, .017), (.092, .035), (.019, .049), (.016, .2)], "rose")
    cyl((0, 0, .302), .16, .032, "gold", 32, FACE)
    cyl((0, -.019, .302), .146, .012, "ice", 32, FACE)
    ring((0, -.023, .302), .149, .008, "pink", FACE, 32)
    bow((0, -.046, .45), .178, "pink", "gold", True)
    finish("bow_mirror", "粉缎蝴蝶结妆镜", "bedroom", "tabletop", price=390)

    lathe((0, 0, 0), [(.137, 0), (.139, .022), (.116, .049), (.101, .178), (.119, .206)], "rose")
    ring((0, 0, .19), .109, .015, "gold")
    ball((0, 0, .31), (.332,)*3, "glass", n=20, k=11)
    for j in range(3):
        for i, x, y, a in orbit(7, .41*j):
            bead((.096*x, .096*y, .247+j*.061), (.074,)*3, SPECTRUM[(i+2*j)%6])
    lathe((0, 0, .445), [(.102, 0), (.09, .021), (.038, .039)], "pink")
    bead((0, 0, .49), (.056,)*3, "gold")
    box((0, -.116, .098), (.122, .038, .144), "cream", .017)
    box((0, -.136, .061), (.084, .011, .044), "violet", .005)
    cyl((0, -.147, .13), .029, .028, "gold", 12, FACE)
    finish("capsule_machine", "糖豆扭蛋机", "toys", "tabletop", price=890, interact="play")

    lathe((0, 0, 0), [(.081, 0), (.119, .033), (.136, .121), (.132, .168),
          (.106, .209), (.064, .228), (.022, .232), (.019, .215)], "peach")
    ring((0, 0, .059), .127, .008, "cream")
    for i in PAIR:
        ball((i*.095, 0, .207), (.093, .062, .096), "peach")
        bead((i*.095, -.026, .21), (.053, .022, .057), "pink")
    muzzle((0, -.124, .145), .257)
    cyl((0, -.129, .049), .01, .009, "neon", 10, FACE)
    finish("bear_mist", "蜜桃熊香薰加湿器", "appliances", "tabletop", price=425)


def perfumes():
    lathe((0, 0, 0), [(.204, 0), (.215, .017), (.201, .028)], "gold", 24, aspect=.718)
    for i, (x, y, z, m) in enumerate(((-.122, -.024, .127, "sky"), (0, .06, .193, "lilac"),
                                       (.114, -.039, .104, "pink"))):
        profile = [(.044, .021), (.064, .047), (.058+i*.006, z), (.022, z+.036)]
        lathe((x, y, 0), profile, "glass", 10+i*3)
        lathe((x, y, 0), [(.042, .028), (.056, .046), (.054, z-.009)], m, 10+i*3)
        cyl((x, y, z+.046), .024, .037, "gold", 12)
        bead((x, y, z+.087), (.064, .054, .064), m)
    finish("perfume_trio", "晨雾香水三重奏", "bedroom", "tabletop", price=460)

    lathe((0, 0, 0), [(.069, 0), (.071, .012), (.028, .027), (.015, .069), (.018, .11),
          (.069, .144), (.107, .245), (.103, .262), (.095, .252), (.053, .149)], "glass")
    lathe((0, 0, 0), [(.043, .139), (.078, .207), (.089, .241)], "berry")
    for i, x, y, a in orbit(3):
        ball((.052*x, .052*y, .263), (.118,)*3, ("mint", "pink", "yellow")[i])
    for j in range(4):
        ring((0, 0, .305+.022*j), .047-.012*j, .021, "cream", n=16)
    bead((0, 0, .394), (.056,)*3, "red")
    rod((0, 0, .405), (.032, 0, .452), .004, "green")
    rod((.05, .035, .267), (.108, .035, .421), .019, "pastry")
    finish("sundae", "三色冰淇淋圣代", "cafe", "tabletop", price=250)

    lathe((0, 0, 0), [(.073, 0), (.10, .136), (.108, .15), (.108, .167)], "blush")
    ring((0, 0, .148), .104, .009, "gold")
    heart((0, -.093, .092), .08, .073, .024, "rose")
    for i, x, y, a in orbit(7):
        leaf((0, 0, .167), (.179*x, .179*y, .22), .066, "green" if i%2 else "sage")
    for j in range(2):
        for i, x, y, a in orbit(5-j*2, .461*j):
            px, py = (.106-.049*j)*x, (.106-.049*j)*y
            for k, u, v, b in orbit(3):
                bead((px+.029*u, py+.029*v, .256+.067*j+.016*cos(a-b)),
                     (.064, .064, .063), "blush" if k%2 else "pink")
    finish("hydrangea", "绣球花桃心陶盆", "plants", "tabletop", price=365)


def tiny_tea():
    scallop((0, 0, .011), .476, .425, .022, 11, "lilac", FLAT)
    ball((0, .044, .107), (.211, .198, .18), "pink")
    lathe((0, .044, .175), [(.078, 0), (.075, .017), (.019, .039)], "white")
    bead((0, .044, .224), (.042,)*3, "gold")
    ring((-.093, .044, .13), .052, .013, "yellow", FACE)
    rod((.066, .044, .094), (.144, .044, .172), .041, "pink", .018)
    ring((.143, .044, .171), .021, .006, "gold", (0, .8, 0), 12)
    star((0, -.058, .102), .04, .021, "yellow")
    for i in PAIR:
        x, y = .077*i, -.096
        lathe((x, y, .021), [(.035, 0), (.046, .056), (.038, .056), (.029, .012)], "cream", 14)
        ring((x+.046*i, y, .057), .019, .007, "sky", FACE, 12)
    finish("toy_tea", "星星过家家茶具", "toys", "tabletop", price=335)

    box((0, 0, .016), (.302, .162, .032), "pink", .015)
    lathe((-.058, 0, .03), [(.071, 0), (.078, .142), (.068, .142), (.059, .027)], "ice")
    rainbow((-.057, -.073, .086), .053, .0057, SPECTRUM[:4], 10)
    for i, x, y, a in orbit(6):
        h = .235+.015*(i%3)
        p = (-.058+.07*x, .068*y, h)
        rod((-.058+.032*x, .033*y, .044), p, .011, SPECTRUM[i], n=6)
        rod(p, (p[0]+.005*x, p[1]+.005*y, h+.027), .012, "oak", .001, 6)
    rod((.093, 0, .03), (.093, 0, .253), .005, "gold")
    box((.091, -.013, .192), (.106, .013, .087), "blush", .006, (0, .169, 0))
    star((.093, -.022, .252), .054, .024, "yellow")
    finish("pencil_cup", "彩虹星签笔筒", "study", "tabletop", price=260)


def hanging():
    cloud((0, 0, .506), 1.037, .097, "ice")
    cloud((0, -.048, .506), .947, .042, "white")
    for j in range(-2, 3):
        h = .114*abs(j)+.013*(j>0)
        rod((j*.179, 0, .372), (j*.179, 0, h), .008, "gold")
        star((j*.179, 0, h), .096, .045, "glow" if j%2 == 0 else "neon")
        bead((j*.179, 0, h+.134), (.041,)*3, "pink")
    finish("cloud_garland", "云朵星串壁灯", "wall_decor", "wall", price=660, interact="toggle_light")

    heart((0, 0, .397), .725, .698, .098, "rose")
    heart((0, -.053, .398), .623, .603, .055, "blush")
    dial((0, -.083, .422), .191)
    bow((0, -.101, .165), .215, "pink", "gold", True)
    for i in PAIR:
        for j in range(7):
            bead((i*(.35-.044*j), -.046, .502-.056*j), (.056,)*3, "cream")
    finish("heart_clock", "甜心蕾丝挂钟", "wall_decor", "wall", price=410)

    rainbow((0, .064, .189), .468, .036)
    box((0, -.035, .126), (1.201, .269, .081), "pink", .036)
    for i in PAIR:
        box((i*.398, .046, .038), (.086, .091, .162), "lilac", .029)
        star((i*.393, -.112, .097), .083, .032, "yellow")
    finish("rainbow_shelf", "彩虹拱门壁架", "wall_decor", "wall", price=570)

    bow((0, 0, .492), .94, "pink", "rose", True)
    for i in PAIR:
        curve([(i*.068, -.047, .483), (i*.245, -.083, .543),
               (i*.36, -.093, .58)], .015, "blush")
        star((i*.169, -.159, .47), .051, .034, "yellow")
    heart((0, -.207, .491), .136, .131, .054, "glow")
    finish("satin_bow", "缎带蝴蝶结壁饰", "wall_decor", "wall", price=350)

    box((0, 0, .446), (.986, .077, .88), "gold", .037)
    box((0, -.044, .446), (.926, .052, .819), "violet", .024)
    for i, x, y, a in orbit(11):
        star((.391*x, -.075, .443+.342*y), .038 if i%2 else .021, .014, "yellow")
    pony((0, -.128, .141), .584)
    finish("unicorn_art", "星空独角兽浮雕画", "wall_decor", "wall", price=650)

    ring((0, 0, .742), .32, .022, "gold", FACE, 32)
    crescent((-.062, 0, .744), .266, .061, "yellow")
    for i in range(9):
        a = i*2*pi/9
        b = (i+4)*2*pi/9
        rod((.32*cos(a), .017, .742+.32*sin(a)), (.32*cos(b), .017, .742+.32*sin(b)),
            .005, "cream", n=5)
    for i in range(-2, 3):
        x, z = .13*i, .11+.079*abs(i)
        rod((x, 0, .742-(.32**2-x*x)**.5), (x, 0, z), .007, "gold")
        bead((x, 0, z+.073), (.049,)*3, "rose")
        ball((x, 0, z-.045), (.085, .042, .216), "lilac" if i%2 else "sky", (0, i*.177, 0))
    star((.086, -.057, .743), .108, .047, "glow")
    finish("dreamcatcher", "月牙流苏捕梦网", "wall_decor", "wall", price=470)

    heart((0, 0, .385), .694, .636, .066, "violet")
    for width, color in ((.019, "neon"), (.013, "glow")):
        coords = []
        for i, u, v, a in orbit(36):
            coords.append((width*v**3, -.048, .423+width*(.82*u-.31*cos(2*a)
                                                            -.125*cos(3*a)-.062*cos(4*a))))
        tube([(x*15, y, .423+(z-.423)*15) for x, y, z in coords], .021, color, 8, True)
    finish("neon_heart", "霓虹糖心壁灯", "wall_decor", "wall", price=580, interact="toggle_light")

    cyl((0, 0, 1.065), .081, .059, "gold")
    rod((0, 0, .807), (0, 0, 1.059), .009, "gold")
    ring((0, 0, .801), .314, .016, "gold")
    for i, x, y, a in orbit(6):
        z = .147+i*.076
        if not i%2:
            rod((0, 0, .886), (.313*x, .313*y, .801), .006, "gold")
        rod((.313*x, .313*y, .804), (.313*x, .313*y, z), .006, "gold")
        bead((.313*x, .313*y, z+.12), (.035,)*3, "pink")
        if i%2:
            cloud((.313*x, .313*y, z), .243, .053, "white", (0, 0, a+.45))
        else:
            star((.313*x, .313*y, z), .103, .044, "yellow")
    rod((0, 0, .801), (0, 0, .444), .007, "gold")
    crescent((0, 0, .347), .19, .057, "glow")
    finish("moon_chime", "星月云朵风铃", "ceiling", "ceiling", price=630)

    cyl((0, 0, .853), .092, .052, "gold")
    rod((0, 0, .49), (0, 0, .852), .014, "gold")
    for j, m in enumerate(("blush", "cream", "pink")):
        for i, x, y, a in orbit(9, j*.311):
            r = .231-j*.067
            bead((r*x, r*y, .221+.094*j), (.119, .219-j*.044, .356-j*.044), m,
                 (0, -.617, a))
    ball((0, 0, .171), (.333,)*3, "glow")
    ring((0, 0, .476), .079, .019, "gold")
    finish("bud_lamp", "奶油花苞吊灯", "ceiling", "ceiling", price=710, interact="toggle_light")

    cyl((0, 0, 1.16), .081, .041, "cream")
    for i, x, y, a in orbit(6):
        z = .778+.166*(i%2)
        p = (.233*x, .233*y, z)
        rod((0, 0, 1.16), p, .006, "gold")
        ball(p, (.341, .341, .447), SPECTRUM[i], (0, .261, a), n=14, k=9)
        knot = (.184*x, .184*y, z-.217)
        rod(knot, (.17*x, .17*y, z-.254), .008, SPECTRUM[i], .026)
        rod(knot, (0, 0, .23), .005, "gold")
    bow((0, 0, .229), .308, "pink", "yellow", True)
    finish("balloons", "彩虹气球簇吊饰", "ceiling", "ceiling", price=630)

