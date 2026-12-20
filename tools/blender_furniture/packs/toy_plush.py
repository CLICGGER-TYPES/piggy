"""Toy plush nursery collection. Fifty hand-authored, low-poly, rounded toys."""
from math import cos, pi, sin, tau

SERIES_LABEL = '萌宠毛绒与童趣玩具屋'

from kit import arch, ball, box, curve, cyl, finish, heart, lathe, ring, rod, shape, star, tube


def _face(x, y, z, color='cream', eye='dark', muzzle='blush'):
    """Small expressive face used only as a detail, with explicit cheeks and eyes."""
    ball((x, y, z), (.28, .075, .20), muzzle, n=12, k=7)
    ball((x-.095, y-.045, z+.055), (.038, .025, .052), eye, n=10, k=6)
    ball((x+.095, y-.045, z+.055), (.038, .025, .052), eye, n=10, k=6)
    ball((x, y-.052, z-.015), (.055, .025, .04), color, n=10, k=6)


def _feet(x, y, z, color):
    ball((x-.18, y, z), (.28, .34, .18), color)
    ball((x+.18, y, z), (.28, .34, .18), color)


def _ear(x, y, z, color, flip=1):
    ball((x+flip*.24, y, z+.19), (.25, .20, .33), color, (0, flip*.22, flip*.18))


def _plush_body(color, belly, face_z=1.05, scale=1.0):
    ball((0, 0, .52*scale), (1.02*scale, .78*scale, 1.05*scale), color, n=16, k=10)
    ball((0, -.34*scale, .53*scale), (.66*scale, .10*scale, .57*scale), belly, n=14, k=8)
    ball((0, -.02*scale, 1.13*scale), (1.05*scale, .84*scale, .88*scale), color, n=18, k=11)
    _feet(.35*scale, -.22*scale, .16*scale, color)
    _feet(-.35*scale, -.22*scale, .16*scale, color)
    _face(0, -.47*scale, face_z*scale, color, 'dark', belly)


def toy_wooden_block_bed():
    box((0, 0, .16), (1.70, 2.10, .30), 'oak', .08)
    box((0, -.03, .39), (1.56, 1.84, .22), 'blue', .07)
    box((0, .91, .82), (1.58, .18, .78), 'red', .06)
    box((-.52, .92, 1.10), (.36, .20, .32), 'yellow', .04)
    box((.52, .92, 1.10), (.36, .20, .32), 'mint', .04)
    for x, c in ((-.56, 'pink'), (-.19, 'yellow'), (.19, 'sky'), (.56, 'violet')):
        box((x, -.72, .55), (.30, .30, .27), c, .04)
    star((0, .80, 1.14), .13, .05, 'cream')
    finish('toy_wooden_block_bed', '动森原木彩色积木单人床', 'bedroom', 'floor', 1180, 'lie')


def toy_wooden_block_shelf():
    for x, c in ((-.58, 'red'), (0, 'yellow'), (.58, 'blue')):
        box((x, 0, .88), (.18, .46, 1.72), c, .04)
    box((0, 0, 1.75), (1.42, .50, .16), 'oak', .05)
    for z, c in ((.28, 'pink'), (.74, 'mint'), (1.20, 'sky')):
        box((0, -.02, z), (1.22, .46, .10), 'oak', .025)
        ball((-.37, -.28, z+.16), (.23, .16, .30), c)
        ball((.02, -.28, z+.16), (.23, .16, .30), 'yellow' if c != 'yellow' else 'rose')
        box((.39, -.28, z+.16), (.20, .13, .31), 'violet', .03)
    finish('toy_wooden_block_shelf', '彩色积木拼装书架', 'storage', 'floor', 1020)


def toy_wooden_block_table():
    cyl((0, 0, .08), .75, .16, 'oak', 24)
    for x, y, c in ((-.48, -.42, 'red'), (.48, -.42, 'blue'), (-.48, .42, 'yellow'), (.48, .42, 'mint')):
        box((x, y, .46), (.22, .22, .78), c, .04)
    cyl((0, 0, .86), .79, .13, 'cream', 24)
    for i, c in enumerate(('pink', 'sky', 'yellow', 'mint', 'violet')):
        ball(((i-2)*.22, -.02, .96), (.19, .19, .14), c)
    finish('toy_wooden_block_table', '彩色积木矮圆桌', 'living', 'floor', 760, support_top_y=.93)


def toy_wooden_block_stool():
    cyl((0, 0, .48), .42, .18, 'yellow', 20)
    for a, c in ((0, 'red'), (2*pi/3, 'blue'), (4*pi/3, 'mint')):
        x, y = .27*cos(a), .27*sin(a)
        box((x, y, .24), (.12, .12, .48), c, .025)
    ball((0, -.02, .60), (.66, .66, .18), 'pink', n=18, k=7)
    star((0, -.34, .62), .11, .03, 'cream')
    finish('toy_wooden_block_stool', '彩色积木小板凳', 'living', 'floor', 420, 'sit')


def toy_elephant_slide():
    ball((0, .38, .70), (1.10, .72, 1.18), 'sky', n=18, k=11)
    ball((0, -.08, .88), (1.25, .28, .76), 'pink', n=16, k=9)
    ball((-.45, .02, 1.08), (.44, .58, .55), 'lilac')
    ball((.45, .02, 1.08), (.44, .58, .55), 'mint')
    ball((0, -.40, 1.18), (.64, .20, .47), 'ice')
    _face(0, -.53, 1.20, 'sky', 'dark', 'pink')
    tube([(-.18, -.55, .94), (-.22, -.65, .55), (-.04, -.91, .18), (.30, -1.00, .08)], .13, 'yellow', 10)
    box((0, .35, .12), (1.35, .78, .20), 'red', .07)
    finish('toy_elephant_slide', '室内彩虹小象造型大滑梯', 'play', 'floor', 1680)


def toy_ball_pit():
    cyl((0, 0, .30), 1.02, .60, 'pink', 32)
    cyl((0, 0, .64), 1.02, .10, 'cream', 32)
    for x, y, z, c in ((-.55,-.26,.53,'sky'),(-.17,-.54,.57,'yellow'),(.28,-.35,.56,'mint'),(.58,.05,.57,'violet'),(-.38,.24,.58,'red'),(.05,.17,.56,'orange'),(.48,.37,.55,'blue'),(-.70,.38,.54,'rose')):
        ball((x,y,z), (.35,.35,.35), c, n=12, k=8)
    finish('toy_ball_pit', '马卡龙彩色海洋球游戏池', 'play', 'floor', 980)


def toy_play_kitchen():
    box((0, 0, .56), (1.55, .55, 1.12), 'mint', .07)
    box((0, -.31, .99), (1.48, .10, .12), 'cream', .03)
    box((-.42, -.35, .57), (.53, .08, .62), 'pink', .04)
    box((.40, -.35, .57), (.53, .08, .62), 'sky', .04)
    cyl((.03, -.40, 1.03), .22, .06, 'silver', 20, (pi/2,0,0))
    for x in (-.37, .37):
        cyl((x, -.41, 1.18), .07, .05, 'red', 14, (pi/2,0,0))
        rod((x, -.42, 1.23), (x, -.42, 1.37), .025, 'gold')
    box((0, .01, 1.35), (1.56, .58, .13), 'yellow', .04)
    box((0, .24, 1.73), (1.26, .10, .67), 'red', .04)
    box((0, .17, 1.62), (.76, .06, .36), 'cream', .025)
    finish('toy_play_kitchen', '迷你儿童木质过家家厨房', 'kitchen', 'floor', 1340, support_top_y=1.42)


def toy_train_table():
    box((0, 0, .48), (1.55, 1.25, .82), 'oak', .08)
    cyl((0, 0, .93), .77, .13, 'green', 28)
    ring((0, 0, 1.02), .52, .035, 'walnut', n=32, k=8)
    ring((0, 0, 1.03), .29, .025, 'walnut', n=24, k=8)
    box((-.52, -.18, 1.18), (.35, .18, .22), 'red', .03)
    cyl((-.52, -.18, 1.35), .12, .18, 'blue', 14)
    box((-.12, -.18, 1.18), (.28, .18, .22), 'yellow', .03)
    box((.20, -.18, 1.18), (.28, .18, .22), 'sky', .03)
    finish('toy_train_table', '实木轨道环绕电动小火车桌', 'play', 'floor', 1560)


def toy_puppet_theater():
    box((0, .05, .12), (1.62, .72, .24), 'oak', .06)
    box((-.69, .05, 1.00), (.18, .72, 1.78), 'red', .05)
    box((.69, .05, 1.00), (.18, .72, 1.78), 'red', .05)
    box((0, .05, 1.86), (1.58, .72, .18), 'red', .05)
    arch((0, -.02, .40), 1.16, .96, .18, 'rose', .18)
    box((0, -.13, .54), (.98, .08, .18), 'gold', .02)
    for x, c in ((-.35,'blue'), (0,'yellow'), (.35,'mint')):
        ball((x, -.22, 1.28), (.28,.10,.32), c)
        _face(x, -.29, 1.30, c, 'dark', 'blush')
    star((0, -.34, 1.78), .11, .04, 'yellow')
    finish('toy_puppet_theater', '童话红顶木偶剧场舞台框', 'play', 'floor', 1420)


def toy_giant_panda_plush():
    _plush_body('white', 'white', 1.12, 1.18)
    _ear(-.42, -.01, 1.58, 'dark', -1); _ear(.42, -.01, 1.58, 'dark', 1)
    ball((-.17,-.48,1.19),(.16,.06,.13),'dark'); ball((.17,-.48,1.19),(.16,.06,.13),'dark')
    heart((0,-.51,.64),.20,.18,.04,'rose')
    finish('toy_giant_panda_plush', '巨型圆滚滚胖熊猫毛绒玩偶', 'toys', 'floor', 1750)


def toy_giant_shiba_plush():
    _plush_body('caramel', 'cream', 1.10, 1.18)
    _ear(-.42, -.02, 1.59, 'caramel', -1); _ear(.42, -.02, 1.59, 'caramel', 1)
    ball((0,-.53,1.18),(.30,.09,.18),'cream'); ball((0,-.58,1.20),(.08,.04,.06),'dark')
    for side in (-1,1): ball((side*.49,-.38,.72),(.18,.18,.38),'caramel')
    finish('toy_giant_shiba_plush', '巨型柴犬旺财抱枕毛绒偶', 'toys', 'floor', 1720)


def toy_giant_dino_plush():
    ball((0, 0, .68), (1.15, .78, 1.28), 'green', n=18, k=11)
    ball((0, -.30, 1.27), (.90, .70, .73), 'moss', n=16, k=10)
    for x in (-.42, .42):
        ball((x,-.02,1.73),(.28,.26,.56),'green')
        star((x,-.16,1.98),.12,.04,'yellow')
        ball((x,-.05,.18),(.32,.38,.20),'green')
    _face(0,-.44,1.31,'green','dark','yellow')
    tube([(-.55,.15,1.00),(-.83,.25,1.34),(-.70,.30,1.67)],.13,'green',8)
    for x in (-.30, 0, .30): ball((x,-.48,.83),(.10,.05,.13),'yellow')
    finish('toy_giant_dino_plush', '巨型绿色恐龙毛绒大公仔', 'toys', 'floor', 1790)


def toy_giant_penguin_plush():
    ball((0,0,.72),(1.05,.78,1.42),'dark',n=18,k=11)
    ball((0,-.39,.78),(.72,.10,1.12),'white',n=16,k=10)
    ball((-.43,-.02,.78),(.30,.35,.72),'dark'); ball((.43,-.02,.78),(.30,.35,.72),'dark')
    ball((0,-.49,1.34),(.17,.08,.12),'orange')
    ball((-.30,-.25,.13),(.34,.42,.18),'orange'); ball((.30,-.25,.13),(.34,.42,.18),'orange')
    ball((-.30,-.33,1.55),(.14,.14,.14),'white'); ball((.30,-.33,1.55),(.14,.14,.14),'white')
    ball((-.30,-.39,1.55),(.04,.04,.05),'dark'); ball((.30,-.39,1.55),(.04,.04,.05),'dark')
    finish('toy_giant_penguin_plush', '巨型企鹅圆肚毛绒大抱偶', 'toys', 'floor', 1680)


def toy_giant_piggy_plush():
    _plush_body('pink', 'blush', 1.12, 1.16)
    _ear(-.43,0,1.57,'pink',-1); _ear(.43,0,1.57,'pink',1)
    ball((0,-.53,1.16),(.34,.08,.24),'blush'); ball((-.11,-.58,1.16),(.05,.03,.05),'dark'); ball((.11,-.58,1.16),(.05,.03,.05),'dark')
    heart((0,-.53,.66),.22,.20,.04,'rose')
    finish('toy_giant_piggy_plush', '巨型粉色小猪公仔落地玩偶', 'toys', 'floor', 1620)


def toy_chest_box():
    box((0,0,.48),(1.35,.84,.90),'oak',.08)
    box((0,-.02,.96),(1.40,.89,.17),'red',.05)
    box((0,-.47,.56),(1.02,.05,.54),'yellow',.025)
    box((0,-.50,.56),(.13,.03,.50),'blue',.02)
    for x,c in ((-.34,'pink'),(0,'mint'),(.34,'sky')): box((x,-.53,.56),(.20,.03,.20),c,.02)
    rod((-.48,.05,1.12),(.48,.05,1.12),.035,'gold')
    finish('toy_chest_box', '彩色翻盖实木大玩具收纳箱', 'storage', 'floor', 990, support_top_y=1.05)


def toy_springy_duck_ride():
    cyl((0,0,.08),.30,.16,'red',20)
    curve([(0,0,.15),(0,0,.42),(.02,0,.76),(0,0,.98)],.07,'silver',8,4)
    ball((0,-.02,1.22),(.80,.58,.62),'yellow',n=16,k=9)
    ball((-.30,-.08,1.55),(.25,.22,.36),'yellow'); ball((.30,-.08,1.55),(.25,.22,.36),'yellow')
    _face(0,-.35,1.27,'yellow','dark','orange')
    box((0,.02,.96),(.96,.60,.13),'blue',.04)
    finish('toy_springy_duck_ride', '弹簧摇摇小鸭游乐骑乘木马', 'play', 'floor', 1280, 'sit')


def toy_block_castle():
    box((0,0,.12),(1.70,1.15,.24),'oak',.05)
    for x,c in ((-.62,'pink'),(.62,'sky')): box((x,0,.88),(.42,.82,1.55),c,.05)
    box((0,0,.72),(.80,.82,1.18),'yellow',.05)
    for x in (-.62, .62):
        cyl((x,0,1.75),.24,.35,'red',12)
        cone = None
    cyl((0,0,1.44),.24,.44,'violet',12)
    arch((0,-.44,.24),.62,.72,.10,'cream',.14)
    star((-.62,-.43,1.22),.10,.03,'yellow'); star((.62,-.43,1.22),.10,.03,'yellow')
    finish('toy_block_castle', '彩色积木拼搭童话小城堡', 'play', 'floor', 1490)


def toy_animal_bookcase():
    box((0,0,.84),(1.30,.46,1.55),'orange',.06)
    for z,c in ((.28,'mint'),(.72,'sky'),(1.16,'pink')):
        box((0,-.27,z),(1.10,.06,.11),'cream',.02)
        box((-.50,-.29,z+.16),(.22,.10,.28),c,.04)
        box((.50,-.29,z+.16),(.22,.10,.28),'yellow',.04)
    ball((-.40, -.03, 1.70), (.35,.26,.35),'caramel'); ball((.40,-.03,1.70),(.35,.26,.35),'sky')
    _face(-.40,-.18,1.70,'caramel','dark','cream'); _face(.40,-.18,1.70,'sky','dark','white')
    finish('toy_animal_bookcase', '卡通动物造型彩色矮书架', 'storage', 'floor', 1110)


def toy_playmat_rug():
    box((0,0,.035),(2.05,1.52,.07),'pink',.10)
    for x,c in ((-.70,'red'),(-.35,'yellow'),(0,'mint'),(.35,'sky'),(.70,'violet')):
        box((x,0,.083),(.29,1.35,.025),c,.02)
    for x,y,c in ((-.65,-.42,'blue'),(0,-.42,'yellow'),(.65,-.42,'red'),(-.65,.42,'mint'),(0,.42,'pink'),(.65,.42,'orange')):
        star((x,y,.10),.12,.025,c)
    for x in (-.72,-.36,0,.36,.72):
        shape((x,-.77,.11),[(0,.11),(.08,.0),(.16,.11),(.08,.22)],.025,'cream')
    finish('toy_playmat_rug', '彩色字母与小路拼图爬行地毯', 'soft', 'floor', 820)


def toy_claw_machine():
    box((0,0,.72),(1.30,.82,1.44),'red',.06)
    box((0,-.43,1.12),(1.05,.05,.91),'glass',.03)
    box((0,-.46,.28),(1.08,.10,.32),'yellow',.04)
    rod((0,.02,1.62),(0,.02,.88),.025,'silver')
    ring((0,.02,1.62),.18,.025,'silver',n=16,k=6)
    for x,y,c in ((-.34,-.18,'pink'),(.02,-.20,'sky'),(.34,-.10,'yellow'),(-.17,.18,'mint'),(.22,.20,'violet')):
        ball((x,y, .78),(.25,.25,.25),c)
    cyl((-.33,-.49,.28),.10,.07,'blue',14,(pi/2,0,0)); cyl((.33,-.49,.28),.10,.07,'blue',14,(pi/2,0,0))
    finish('toy_claw_machine', '复古投币红色大娃娃机', 'play', 'floor', 1410)


def toy_racecar_bed():
    box((0,0,.22),(1.74,2.04,.34),'red',.12)
    box((0,-.06,.45),(1.46,1.72,.18),'cream',.07)
    box((0,.90,.72),(1.52,.20,.66),'blue',.08)
    ball((-.70,-.70,.23),(.32,.32,.32),'dark'); ball((.70,-.70,.23),(.32,.32,.32),'dark')
    ball((-.70,.70,.23),(.32,.32,.32),'dark'); ball((.70,.70,.23),(.32,.32,.32),'dark')
    ring((-.70,-.70,.23),.12,.035,'silver',n=16,k=6); ring((.70,-.70,.23),.12,.035,'silver',n=16,k=6)
    star((0,-.93,.72),.14,.04,'yellow')
    finish('toy_racecar_bed', '彩色小汽车造型儿童趣床', 'bedroom', 'floor', 1380, 'lie')


def toy_balloon_column():
    cyl((0,0,.06),.30,.12,'pink',24)
    rod((0,0,.12),(0,0,1.85),.035,'gold')
    for x,y,z,c in ((-.22,0,1.55,'pink'),(.22,0,1.55,'sky'),(0,.20,1.78,'yellow'),(0,-.18,1.80,'mint'),(-.18,.18,1.98,'violet'),(.20,.18,1.98,'red'),(0,-.02,2.13,'orange')):
        ball((x,y,z),(.35,.30,.48),c,n=14,k=9)
        rod((x,y,z-.24),(0,0,1.83),.009,'silver',n=6)
    finish('toy_balloon_column', '彩色气球束立式派对装饰柱', 'decor', 'floor', 760)


def toy_dollhouse():
    box((0,0,.08),(1.20,.72,.16),'oak',.04)
    box((0,.05,.72),(1.08,.62,1.25),'pink',.05)
    shape((0,.05,1.58),[(-.65,0), (0,.52), (.65,0)],.62,'red')
    for x in (-.28,.28):
        box((x,-.29,.82),(.32,.05,.38),'sky',.02)
        box((x,-.30,1.31),(.32,.05,.34),'yellow',.02)
    arch((0,-.33,.15),.30,.55,.06,'cream',.08)
    box((0,-.34,.57),(.48,.05,.08),'mint',.02)
    box((0,-.34,.73),(.12,.05,.28),'oak',.02)
    finish('toy_dollhouse', '精致双层微缩木质娃娃屋', 'toys', 'tabletop', 1080)


def toy_tin_robot():
    box((0,0,.42),(.60,.42,.72),'silver',.08)
    ball((0,0,.93),(.48,.44,.43),'red',n=16,k=9)
    box((-.44,0,.48),(.18,.28,.55),'blue',.05); box((.44,0,.48),(.18,.28,.55),'blue',.05)
    cyl((-.22,-.03,.05),.13,.10,'red',12); cyl((.22,-.03,.05),.13,.10,'red',12)
    ball((-.12,-.24,.99),(.07,.04,.08),'yellow'); ball((.12,-.24,.99),(.07,.04,.08),'yellow')
    box((0,-.25,.84),(.20,.04,.06),'dark',.01)
    rod((0,0,1.15),(0,0,1.36),.025,'silver'); ball((0,0,1.40),(.10,.10,.10),'yellow')
    finish('toy_tin_robot', '复古铁皮发条机器人模型', 'toys', 'tabletop', 690)


def toy_stacking_rings():
    box((0,0,.05),(.62,.62,.10),'oak',.03); rod((0,0,.10),(0,0,.96),.035,'oak')
    for z,r,c in ((.18,.37,'red'),(.36,.31,'yellow'),(.54,.25,'mint'),(.70,.19,'sky'),(.84,.13,'violet')):
        ring((0,0,z),r,.085,c,n=24,k=8)
    ball((0,0,1.04),(.18,.18,.18),'pink')
    finish('toy_stacking_rings', '彩色木质彩虹套圈叠叠乐', 'toys', 'tabletop', 540)


def toy_wooden_train():
    box((0,0,.26),(.58,.42,.34),'red',.06); box((.48,0,.26),(.48,.40,.30),'blue',.05)
    cyl((-.22,-.23,.16),.12,.06,'dark',14,(pi/2,0,0)); cyl((.23,-.23,.16),.12,.06,'dark',14,(pi/2,0,0)); cyl((.55,-.23,.16),.12,.06,'dark',14,(pi/2,0,0))
    cyl((-.02,0,.52),.18,.22,'silver',14); box((-.22,0,.57),(.20,.20,.20),'yellow',.03)
    rod((-.02,0,.70),(-.02,0,.88),.025,'gold'); ball((-.02,0,.93),(.12,.12,.12),'orange')
    box((.70,0,.26),(.28,.36,.30),'mint',.04)
    finish('toy_wooden_train', '迷你木头红蓝小火车头与车厢', 'toys', 'tabletop', 560)


def toy_matryoshka_dolls():
    lathe((-.34,0,0),[(.10,0),(.23,.08),(.27,.42),(.17,.68),(.08,.78)],'red',18)
    lathe((0,0,0),[(.12,0),(.30,.10),(.35,.54),(.23,.84),(.10,.98)],'blue',18)
    lathe((.38,0,0),[(.12,0),(.34,.12),(.39,.62),(.25,.99),(.10,1.13)],'yellow',18)
    for x,z,c in ((-.34,.51,'cream'),(0,.62,'cream'),(.38,.73,'cream')):
        ball((x,-.27,z),(.16,.05,.18),c); ball((x-.05,-.30,z+.03),(.03,.02,.04),'dark'); ball((x+.05,-.30,z+.03),(.03,.02,.04),'dark')
    finish('toy_matryoshka_dolls', '彩色俄罗斯套娃三连组', 'toys', 'tabletop', 620)


def toy_calico_cat_plush():
    ball((0,0,.38),(.55,.46,.65),'white'); ball((0,-.05,.85),(.62,.50,.55),'white')
    _ear(-.23,-.01,1.12,'orange',-1); _ear(.23,-.01,1.12,'dark',1)
    ball((-.22,-.24,.82),(.18,.05,.20),'orange'); ball((.20,-.24,.96),(.16,.05,.16),'dark')
    _face(0,-.31,.88,'white','dark','pink'); _feet(-.20,-.25,.10,'white'); _feet(.20,-.25,.10,'white')
    tube([(.43,.05,.62),(.67,.18,.84),(.55,.22,1.02)],.035,'orange',8)
    finish('toy_calico_cat_plush', '软萌三花小猫毛绒桌面偶', 'toys', 'tabletop', 460)


def toy_capybara_plush():
    ball((0,0,.43),(.72,.55,.60),'caramel'); ball((0,-.14,.74),(.62,.48,.50),'caramel')
    ball((-.24,-.38,.78),(.06,.04,.05),'dark'); ball((.24,-.38,.78),(.06,.04,.05),'dark')
    ball((0,-.40,.68),(.18,.06,.11),'cocoa'); ball((-.18,-.34,.94),(.10,.05,.12),'orange'); ball((.18,-.34,.94),(.10,.05,.12),'orange')
    ball((-.28,-.20,.12),(.25,.30,.15),'caramel'); ball((.28,-.20,.12),(.25,.30,.15),'caramel')
    finish('toy_capybara_plush', '胖嘟嘟卡皮巴拉橘子毛绒偶', 'toys', 'tabletop', 480)


def toy_corgi_plush():
    ball((0,0,.40),(.58,.48,.62),'orange'); ball((0,-.02,.84),(.62,.50,.56),'orange')
    _ear(-.25,-.02,1.10,'orange',-1); _ear(.25,-.02,1.10,'orange',1)
    ball((0,-.30,.79),(.36,.08,.24),'white'); _face(0,-.36,.84,'orange','dark','white')
    ball((-.28,-.27,.13),(.24,.30,.16),'white'); ball((.28,-.27,.13),(.24,.30,.16),'white')
    ball((0,-.31,.55),(.14,.04,.18),'white')
    finish('toy_corgi_plush', '软萌小柯基毛绒桌面玩偶', 'toys', 'tabletop', 470)


def toy_windup_duck():
    ball((0,0,.35),(.64,.48,.56),'yellow'); ball((0,-.02,.76),(.50,.42,.42),'yellow')
    ball((0,-.32,.74),(.22,.06,.14),'orange'); ball((-.14,-.26,.87),(.06,.04,.06),'dark'); ball((.14,-.26,.87),(.06,.04,.06),'dark')
    cyl((0,.30,.35),.17,.06,'silver',18,(pi/2,0,0)); ring((0,.34,.35),.12,.02,'red',rot=(pi/2,0,0),n=16,k=6)
    ball((-.20,-.20,.10),(.20,.22,.12),'orange'); ball((.20,-.20,.10),(.20,.22,.12),'orange')
    finish('toy_windup_duck', '迷你发条铁皮小黄鸭', 'toys', 'tabletop', 430)


def toy_house_blocks():
    box((0,0,.20),(.82,.62,.34),'oak',.04)
    box((0,0,.61),(.72,.55,.60),'red',.04)
    shape((0,0,1.06),[(-.47,0),(0,.34),(.47,0)],.56,'blue')
    box((-.20,-.30,.64),(.18,.04,.20),'yellow',.01); box((.20,-.30,.64),(.18,.04,.20),'mint',.01)
    box((0,-.30,.25),(.20,.04,.35),'cream',.015)
    finish('toy_house_blocks', '彩色木质小房子积木拼装组', 'toys', 'tabletop', 390)


def toy_jack_in_box():
    box((0,0,.30),(.65,.65,.60),'red',.06); box((0,0,.62),(.70,.70,.10),'yellow',.035)
    for x,y in ((-.22,-.22),(.22,-.22),(-.22,.22),(.22,.22)): box((x,y,.67),(.12,.12,.12),'blue',.02)
    rod((0,0,.66),(0,0,1.10),.035,'silver'); ball((0,0,1.26),(.32,.28,.32),'cream')
    _face(0,-.18,1.28,'cream','dark','pink'); star((-.22,-.18,1.48),.08,.03,'red'); star((.22,-.18,1.48),.08,.03,'blue')
    finish('toy_jack_in_box', '复古红色小丑惊奇弹出盒', 'toys', 'tabletop', 520)


def toy_xylophone():
    box((0,0,.10),(1.10,.48,.16),'oak',.05)
    for i,c in enumerate(('red','orange','yellow','green','sky','violet')):
        x=(i-2.5)*.18; box((x,-.02,.23),(.16,.39,.08),c,.02)
    rod((-.58,-.40,.58),(-.18,.32,.58),.025,'oak'); rod((.58,-.40,.58),(.18,.32,.58),.025,'oak')
    ball((-.58,-.40,.58),(.10,.10,.10),'red'); ball((.58,-.40,.58),(.10,.10,.10),'blue')
    finish('toy_xylophone', '彩色木质小木琴与双敲槌', 'toys', 'tabletop', 440)


def toy_mini_ferris_wheel():
    box((0,0,.08),(.72,.34,.16),'oak',.04)
    rod((0,0,.18),(0,0,1.18),.035,'silver'); ring((0,0,.78),.48,.035,'red',rot=(pi/2,0,0),n=24,k=7)
    for i,c in enumerate(('yellow','sky','mint','pink','violet','orange')):
        a=i*tau/6; x=.48*cos(a); z=.78+.48*sin(a)
        rod((0,0,.78),(x,0,z),.014,'silver'); ball((x,0,z),(.18,.18,.18),c)
    finish('toy_mini_ferris_wheel', '迷你彩色摩天轮桌面模型', 'toys', 'tabletop', 670)


def toy_dino_egg_toy():
    ball((0,0,.44),(.70,.60,.82),'cream',n=18,k=11)
    for a in (0.2,1.7,3.3,4.8): rod((.3*cos(a),-.31,.55),(.3*cos(a)+.08,-.34,.66),.018,'green')
    ball((0,-.02,.91),(.34,.28,.43),'green'); _face(0,-.22,1.00,'green','dark','yellow')
    ball((-.12,-.15,.72),(.14,.14,.13),'green'); ball((.12,-.15,.72),(.14,.14,.13),'green')
    finish('toy_dino_egg_toy', '圆滚滚恐龙蛋与破壳小恐龙', 'toys', 'tabletop', 550)


def toy_blindbox_display():
    box((0,0,.08),(1.05,.58,.16),'pink',.04); box((0,.02,.61),(1.00,.54,1.05),'glass',.025)
    for x,c,mark in ((-.32,'sky','red'),(0,'yellow','blue'),(.32,'mint','violet')):
        box((x,-.28,.52),(.25,.22,.42),c,.035); box((x,-.40,.55),(.15,.02,.15),mark,.01)
        ball((x,-.42,.78),(.09,.03,.09),'cream')
    box((0,.30,.64),(1.02,.08,1.10),'violet',.025)
    finish('toy_blindbox_display', '透明展示盒里的手办盲盒三连', 'toys', 'tabletop', 640)


def toy_bead_maze():
    box((0,0,.08),(1.05,.58,.16),'oak',.04)
    tube([(-.42,0,.24),(-.28,0,.78),(.02,0,.42),(.30,0,.82),(.43,0,.30)],.025,'red',8)
    tube([(-.42,.16,.24),(-.12,.16,.68),(.23,.16,.34),(.43,.16,.75)],.025,'blue',8)
    for p,c in (((-.28,0,.55),'yellow'),((.02,0,.42),'pink'),((.30,0,.66),'mint'),((-.12,.16,.58),'orange'),((.23,.16,.34),'violet')):
        ball(p,(.16,.16,.16),c)
    finish('toy_bead_maze', '彩虹木质算珠绕珠玩具', 'toys', 'tabletop', 590)


def toy_toy_excavator():
    box((0,0,.22),(.82,.52,.32),'yellow',.05); box((0,.02,.49),(.48,.42,.30),'orange',.04)
    cyl((-.30,-.30,.18),.15,.08,'dark',14,(pi/2,0,0)); cyl((.30,-.30,.18),.15,.08,'dark',14,(pi/2,0,0))
    rod((.22,.02,.61),(.48,.02,.97),.07,'yellow'); rod((.48,.02,.97),(.69,.02,.78),.06,'yellow')
    box((.78,.02,.70),(.25,.30,.20),'orange',.03)
    box((0,-.27,.51),(.28,.04,.16),'blue',.02)
    finish('toy_toy_excavator', '迷你黄色工程挖掘机玩具车', 'toys', 'tabletop', 520)


def toy_bear_piggy_bank():
    lathe((0,0,.25),[(.12,0),(.29,.08),(.38,.32),(.34,.58),(.22,.77),(.10,.86)],'caramel',18)
    _ear(-.22,-.01,.96,'caramel',-1); _ear(.22,-.01,.96,'caramel',1)
    _face(0,-.34,.72,'caramel','dark','cream'); box((-.10,-.36,.99),(.20,.04,.035),'dark',.01)
    box((0,.03,.88),(.14,.04,.04),'dark',.01)
    finish('toy_bear_piggy_bank', '小熊造型彩色存钱罐', 'toys', 'tabletop', 500)


def toy_block_wall_clock():
    ring((0,.12,.86),.52,.10,'yellow',rot=(pi/2,0,0),n=28,k=8)
    cyl((0,.09,.86),.42,.10,'cream',28,(pi/2,0,0))
    for a,c in ((0,'red'),(pi/2,'blue'),(pi,'mint'),(3*pi/2,'pink')):
        box((.31*cos(a),.02,.86+.31*sin(a)),(.10,.08,.10),c,.02)
    rod((0,-.01,.86),(.25,-.02,1.04),.018,'dark'); rod((0,-.02,.86),(-.04,-.03,.59),.014,'dark')
    ball((0,-.04,.86),(.07,.05,.07),'red')
    finish('toy_block_wall_clock', '动森彩色积木动物挂钟', 'wall_decor', 'wall', 680)


def toy_giraffe_height_chart():
    box((0,.06,1.12),(.42,.12,2.12),'yellow',.05)
    box((0,.00,2.12),(.66,.14,.20),'orange',.04)
    _ear(-.13,.02,2.25,'orange',-1); _ear(.13,.02,2.25,'orange',1)
    _face(0,-.08,2.08,'orange','dark','cream')
    for z in (.35,.75,1.15,1.55,1.95):
        box((.28,.00,z),(.16,.04,.025),'dark',.008)
    for x,z in ((-.10,.52),(.10,.92),(-.08,1.38),(.12,1.74),(0,2.00)): ball((x,-.02,z),(.09,.05,.11),'brown' if False else 'caramel')
    finish('toy_giraffe_height_chart', '长颈鹿造型儿童身高测量尺', 'wall_decor', 'wall', 620)


def toy_rainbow_book_ledge():
    box((0,.12,.16),(1.35,.32,.16),'oak',.04)
    for i,c in enumerate(('red','orange','yellow','green','sky','violet')):
        box((-.48+i*.19,.03,.42),(.16,.08,.40),c,.025)
    box((0,.08,.65),(1.32,.12,.10),'pink',.025)
    for x,c in ((-.42,'blue'),(-.12,'yellow'),(.18,'mint'),(.48,'rose')):
        box((x,-.02,.70),(.20,.05,.28),c,.02)
    finish('toy_rainbow_book_ledge', '彩虹木质绘本壁挂小书架', 'wall_decor', 'wall', 540)


def toy_bear_wall_lamp():
    ring((0,.10,.72),.55,.07,'caramel',rot=(pi/2,0,0),n=28,k=8)
    ball((0,.02,.72),(.74,.12,.62),'glow',n=18,k=10)
    _ear(-.28,.00,1.12,'caramel',-1); _ear(.28,.00,1.12,'caramel',1)
    _face(0,-.09,.75,'glow','dark','pink')
    box((0,.19,.72),(.60,.08,.12),'gold',.03)
    finish('toy_bear_wall_lamp', '萌萌小熊头造型发光壁灯', 'wall_decor', 'wall', 740, 'toggle_light')


def toy_abc_wall_plaque():
    box((0,.08,.63),(1.42,.12,.82),'mint',.05)
    for x,c,ch in ((-.43,'red','A'),(0,'yellow','B'),(.43,'blue','C')):
        box((x,-.01,.65),(.32,.05,.36),c,.03)
        if ch == 'A': shape((x,-.05,.65),[( -.10,0),(0,.24),(.10,0),(.06,0),(.03,.08),(-.03,.08),(-.06,0)],.03,'cream')
        elif ch == 'B': box((x,-.05,.65),(.08,.03,.25),'cream',.01); ball((x+.04,-.06,.71),(.10,.03,.09),'cream'); ball((x+.04,-.06,.59),(.10,.03,.09),'cream')
        else: ring((x,-.05,.65),.10,.03,'cream',rot=(pi/2,0,0),n=16,k=6)
    finish('toy_abc_wall_plaque', '彩色字母积木童趣装饰壁牌', 'wall_decor', 'wall', 480)


def toy_rocket_wall_art():
    box((0,.08,.70),(1.45,.10,1.15),'sky',.04)
    ball((-.40,.00,.55),(.35,.07,.25),'white'); ball((.35,.00,1.55),(.40,.07,.26),'white')
    rod((0,-.02,.45),(0,-.02,1.31),.15,'red',r2=.12,n=12)
    shape((0,-.02,1.42),[( -.16,0), (0,.28), (.16,0)],.24,'red')
    ball((0,-.17,.83),(.12,.04,.14),'yellow')
    for x,z,c in ((-.53,1.64,'yellow'),(.47,1.23,'pink'),(.58,.42,'white')): star((x,-.07,z),.10,.03,c)
    finish('toy_rocket_wall_art', '卡通火箭飞向星球儿童壁画', 'wall_decor', 'wall', 560)


def toy_animal_wall_hooks():
    box((0,.10,.68),(1.45,.12,.24),'oak',.04)
    for x,c in ((-.48,'pink'),(0,'yellow'),(.48,'sky')):
        ball((x,.00,.88),(.22,.08,.22),c)
        _ear(x-.09,.00,1.00,c,-1); _ear(x+.09,.00,1.00,c,1)
        rod((x,-.03,.70),(x,-.18,.48),.035,'gold')
        ball((x,-.21,.43),(.12,.07,.12),'mint')
    finish('toy_animal_wall_hooks', '彩色动物尾巴造型墙面挂钩', 'wall_decor', 'wall', 510)


def toy_airplane_mobile():
    cyl((0,0,.98),.08,.12,'gold',16)
    rod((0,0,.98),(0,0,.10),.018,'gold')
    rod((0,0,.68),(-.58,0,.48),.012,'gold'); rod((0,0,.68),(.58,0,.48),.012,'gold')
    for x,c in ((-.58,'red'),(.58,'blue')):
        ball((x,0,.40),(.48,.30,.18),c); box((x,-.02,.52),(.72,.08,.06),'cream',.02)
        ball((x-.18,-.02,.46),(.08,.08,.08),'yellow'); ball((x+.18,-.02,.46),(.08,.08,.08),'yellow')
    for x in (-.32,.32): ball((x,.02,.76),(.26,.20,.18),'white')
    finish('toy_airplane_mobile', '彩色小飞机与白云旋转吊饰', 'ceiling', 'ceiling', 690)


def toy_balloon_cluster_lamp():
    cyl((0,0,1.05),.10,.14,'gold',16); rod((0,0,1.05),(0,0,.18),.018,'gold')
    for x,y,z,c in ((-.34,0,.56,'pink'),(.34,0,.56,'sky'),(0,.27,.70,'yellow'),(0,-.27,.70,'mint'),(-.18,.12,.87,'violet'),(.18,.12,.87,'orange')):
        ball((x,y,z),(.30,.24,.42),c); rod((x,y,z+.22),(0,0,1.05),.008,'gold')
    ball((0,0,.24),(.18,.18,.16),'glow')
    finish('toy_balloon_cluster_lamp', '彩色热气球三连梦幻吊灯', 'ceiling', 'ceiling', 760, 'toggle_light')


def toy_sunny_cloud_pendant():
    cyl((0,0,1.05),.09,.12,'gold',16); rod((0,0,1.05),(0,0,.12),.018,'gold')
    star((0,0,.67),.38,.10,'yellow')
    ball((-.48,.02,.42),(.48,.30,.30),'white'); ball((-.12,.02,.50),(.56,.32,.36),'white'); ball((.30,.02,.43),(.48,.30,.30),'white')
    ball((0,-.18,.68),(.10,.04,.10),'dark'); ball((.20,-.18,.68),(.10,.04,.10),'dark')
    curve([(-.02,-.20,.58),(.10,-.22,.53),(.22,-.20,.58)],.012,'rose',6,3)
    finish('toy_sunny_cloud_pendant', '卡通太阳与微笑云朵圆吊灯', 'ceiling', 'ceiling', 720, 'toggle_light')


def build():
    toy_wooden_block_bed(); toy_wooden_block_shelf(); toy_wooden_block_table(); toy_wooden_block_stool()
    toy_elephant_slide(); toy_ball_pit(); toy_play_kitchen(); toy_train_table(); toy_puppet_theater()
    toy_giant_panda_plush(); toy_giant_shiba_plush(); toy_giant_dino_plush(); toy_giant_penguin_plush(); toy_giant_piggy_plush()
    toy_chest_box(); toy_springy_duck_ride(); toy_block_castle(); toy_animal_bookcase(); toy_playmat_rug(); toy_claw_machine(); toy_racecar_bed(); toy_balloon_column()
    toy_dollhouse(); toy_tin_robot(); toy_stacking_rings(); toy_wooden_train(); toy_matryoshka_dolls(); toy_calico_cat_plush(); toy_capybara_plush(); toy_corgi_plush(); toy_windup_duck(); toy_house_blocks(); toy_jack_in_box(); toy_xylophone(); toy_mini_ferris_wheel(); toy_dino_egg_toy(); toy_blindbox_display(); toy_bead_maze(); toy_toy_excavator(); toy_bear_piggy_bank()
    toy_block_wall_clock(); toy_giraffe_height_chart(); toy_rainbow_book_ledge(); toy_bear_wall_lamp(); toy_abc_wall_plaque(); toy_rocket_wall_art(); toy_animal_wall_hooks()
    toy_airplane_mobile(); toy_balloon_cluster_lamp(); toy_sunny_cloud_pendant()
