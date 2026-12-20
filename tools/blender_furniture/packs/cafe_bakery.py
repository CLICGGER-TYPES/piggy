"""Cafe Bakery • French patisserie furniture and hand-modelled counter props."""
from math import cos, pi, sin, tau
from kit import *

SERIES_LABEL = '法式咖啡与甜品烘焙屋'


def legs(w, d, h, r=.037, spread=.07, m='honey'):
    for i in (-1, 1):
        for j in (-1, 1):
            rod((i*(w/2+spread), j*(d/2+spread), 0), (i*w/2, j*d/2, h), r*.66, m, r)


def cafe_pastry_showcase():
    legs(1.55, .52, .11, .045, .04, 'walnut')
    box((0, 0, .36), (1.78, .72, .46), 'walnut', .06)
    box((0, -.02, .65), (1.66, .61, .10), 'marble_white', .025)
    arch((0, .08, .67), 1.52, .92, .055, 'gold')
    box((0, .08, .71), (1.44, .05, .82), 'glass', .012)
    for x in (-.47, .47):
        rod((x, -.22, .72), (x, .22, .72), .025, 'gold')
    for z in (.79, 1.14):
        box((0, .05, z), (1.38, .48, .035), 'gold', .01)
        for x, m in ((-.48, 'strawberry'), (-.16, 'chocolate'), (.17, 'matcha'), (.48, 'blueberry')):
            ball((x, -.11, z + .09), (.18, .16, .12), m, n=12, k=6)
            ring((x, -.11, z + .155), .045, .014, 'cream', n=12, k=5)
    box((0, .08, 1.36), (1.49, .055, .05), 'gold', .012)
    finish('pastry_showcase', '法式弧面玻璃甜品展示柜', 'cafe', support_top_y=1.4)


def cafe_bread_rack():
    legs(.92, .47, .08, .035, .03, 'oak')
    for z, w in ((.34, 1.25), (.72, 1.12), (1.1, .98), (1.47, .84)):
        box((0, 0, z), (w, .55, .075), 'oak', .024)
        for x in (-w*.34, -w*.11, w*.12, w*.35):
            rod((x, -.28, z+.05), (x, .27, z+.05), .012, 'cane', n=6)
    for x in (-.58, .58):
        rod((x, 0, .08), (x*.83, 0, 1.6), .045, 'walnut', .03)
    for z in (.38, .76, 1.14):
        ball((-.3, -.18, z+.08), (.33, .13, .13), 'pastry_golden', n=12, k=6)
        ball((.22, -.18, z+.08), (.34, .13, .11), 'linen_oat', n=12, k=6)
    finish('bread_rack', '实木倾斜多层烘焙面包架', 'cafe', price=1800, support_top_y=1.55)


def cafe_bar_register():
    legs(1.1, .66, .08, .04, .03, 'walnut')
    box((0, 0, .42), (1.55, .82, .62), 'cream', .07)
    box((0, -.43, .63), (1.48, .06, .32), 'oak', .02)
    box((0, 0, .78), (1.64, .91, .12), 'marble_white', .035)
    box((-.47, -.47, .92), (.36, .16, .24), 'dark', .025)
    box((-.47, -.56, .93), (.23, .02, .07), 'gold', .008)
    cyl((.28, -.47, .93), .095, .12, 'copper', 18, (pi/2, 0, 0))
    for x in (-.5, .5):
        ring((x, -.47, .91), .095, .018, 'gold', rot=(pi/2,0,0), n=16, k=6)
    for x in (-.53, -.18, .18, .53):
        ball((x, .2, .87), (.17, .17, .12), 'pastry_golden', n=12, k=6)
    finish('bar_register', '意式咖啡吧台点单收银柜', 'cafe', price=3200, support_top_y=.9)


def cafe_bistro_table():
    for a in range(4):
        t = a*pi/2 + pi/4
        rod((.44*cos(t), .44*sin(t), .04), (.28*cos(t), .28*sin(t), .68), .035, 'iron_black')
    cyl((0, 0, .73), .67, .12, 'oak', 28)
    ring((0, 0, .8), .58, .025, 'gold', n=28)
    for a in range(0, 360, 45):
        t = a*pi/180
        curve([(0,0,.8),(.18*cos(t),.18*sin(t),.8),(.55*cos(t),.55*sin(t),.8)], .012, 'copper', 5, 2)
    finish('bistro_table', '法式雕花铁艺小圆咖啡桌', 'cafe', price=980, support_top_y=.81)


def cafe_bentwood_chair():
    for x in (-.28, .28):
        rod((x, -.23, .03), (x*.9, -.18, .58), .035, 'walnut')
        rod((x, .22, .03), (x*.9, .18, .58), .035, 'walnut')
    box((0, 0, .53), (.7, .64, .11), 'linen_oat', .045)
    for x in (-.28, .28):
        curve([(x, .22, .57), (x*.9, .3, .94), (x*.78, .08, 1.15), (x*.72, -.2, 1.03)], .035, 'walnut', 7)
    for x in (-.22, 0, .22):
        rod((x, -.16, .67), (x*.9, -.16, 1.0), .011, 'cane', n=6)
    finish('bentwood_chair', '巴黎藤编曲木咖啡馆椅', 'cafe', price=760, interact='sit')


def cafe_window_booth():
    legs(1.5, .62, .08, .04, .03, 'walnut')
    box((0, 0, .34), (1.75, .82, .42), 'caramel', .12)
    box((0, .29, .76), (1.75, .18, .62), 'caramel', .09)
    box((0, -.12, .62), (1.55, .54, .2), 'linen_oat', .1)
    for x in (-.58, 0, .58):
        ball((x, -.4, .7), (.3, .12, .28), 'butter_yellow', n=12, k=7)
        ring((x, -.47, .69), .11, .012, 'copper', rot=(pi/2,0,0), n=12)
    box((0, .41, 1.16), (1.83, .1, .08), 'oak', .025)
    finish('window_booth', '窗边双人焦糖软包卡座', 'cafe', price=2400, interact='sit')


def cafe_baguette_cart():
    for x in (-.55, .55):
        rod((x, -.28, .08), (x, .28, .08), .035, 'iron_black')
        cyl((x, -.28, .1), .11, .06, 'dark', 16, (pi/2,0,0))
    box((0, 0, .45), (1.38, .7, .65), 'oak', .06)
    box((0, 0, .82), (1.25, .58, .08), 'cane', .025)
    for x, z, r in ((-.43,.94,.13),(-.14,.94,.12),(.18,.94,.13),(.47,.94,.11)):
        rod((x, -.22, z), (x+.06, .23, z+.2), r*.33, 'pastry_golden')
    curve([(-.5, .31, .77),(-.58,.45,1.15),(-.36,.5,1.32)], .035, 'iron_black')
    finish('baguette_cart', '可移动法棍面包实木推车', 'cafe', price=1520, support_top_y=.86)


def cafe_aframe_menu():
    for x in (-.55, .55):
        rod((x, -.3, .03), (x*.82, -.05, 1.55), .045, 'walnut')
        rod((x, .3, .03), (x*.82, .05, 1.55), .045, 'walnut')
    box((0, -.03, .82), (1.12, .08, 1.12), 'chalkboard', .025)
    box((0, .035, .82), (1.0, .02, .99), 'chalkboard', .006)
    for z, w in ((1.18,.58),(.98,.78),(.77,.49),(.58,.67)):
        box((0, -.078, z), (w, .01, .018), 'linen_oat', .004)
    rod((-.72, -.3, .03), (.72, -.3, .03), .03, 'iron_black')
    finish('aframe_menu', '落地双面人字黑板菜单牌', 'cafe', price=720)


def cafe_brick_oven():
    box((0, 0, .45), (1.55, 1.05, .9), 'brick_warm', .13)
    arch((0, -.55, .3), .86, .92, .08, 'iron_black')
    box((0, -.59, .35), (.75, .04, .62), 'dark', .03)
    for x in (-.58, -.2, .2, .58):
        for z in (.84, 1.08, 1.32):
            box((x, -.55, z), (.24, .035, .04), 'linen_oat', .008)
    cyl((0, 0, 1.03), .37, .1, 'brick_warm', 24)
    box((0, .0, 1.18), (.95, .68, .12), 'brick_warm', .04)
    rod((-.45, 0, 1.42), (.45, 0, 1.42), .035, 'iron_black')
    finish('brick_oven', '拱顶红砖石窑面包烤炉', 'cafe', price=2900)


def cafe_bean_roaster():
    legs(.75, .45, .08, .04, .03, 'iron_black')
    cyl((0, 0, .72), .58, .9, 'copper', 28, (0, pi/2, 0))
    ring((0, 0, .72), .54, .04, 'gold', rot=(0,pi/2,0), n=28)
    cyl((0, -.5, .72), .16, .08, 'dark', 20, (pi/2,0,0))
    rod((-.45, 0, .72), (-.78, 0, .72), .035, 'iron_black')
    box((0, .1, 1.25), (.5, .42, .16), 'dark', .03)
    cyl((0, .1, 1.38), .11, .07, 'copper', 18)
    for z in (.32, .47, .62):
        ring((0, -.47, z), .08, .012, 'gold', rot=(pi/2,0,0), n=16)
    finish('bean_roaster', '复古铜筒大型咖啡烘豆机', 'cafe', price=2700)


def cafe_bean_sacks():
    for x, s, m in ((-.45,.48,'linen_oat'),(.12,.62,'linen'),(.57,.42,'straw')):
        ball((x, 0, s*.55), (s, .52, s*1.1), m, n=16, k=9)
        curve([(x-.12, -.27, s*.45),(x, -.29, s*.55),(x+.12,-.27,s*.45)], .012, 'cane')
    cyl((0, .38, .35), .38, .65, 'oak', 20)
    ring((0, .38, .67), .34, .025, 'iron_black', n=20)
    for z in (.19, .38, .57):
        rod((-.34,.38,z),(.34,.38,z),.012,'copper')
    finish('bean_sacks', '咖啡豆麻袋与木桶陈列组', 'cafe', price=1180)


def cafe_prep_sideboard():
    legs(1.12, .48, .08, .04, .03, 'walnut')
    box((0, 0, .48), (1.52, .68, .72), 'cream', .055)
    box((0, -.37, .83), (1.58, .07, .09), 'marble_white', .025)
    for x in (-.43, .43):
        box((x, -.365, .48), (.58, .035, .53), 'butter_yellow', .025)
        ring((x, -.4, .52), .055, .014, 'gold', rot=(pi/2,0,0), n=14)
    for x in (-.58, .58):
        box((x, .18, .48), (.2, .05, .53), 'oak', .02)
    finish('prep_sideboard', '奶油双门烘焙备餐边柜', 'cafe', price=2200, support_top_y=.86)


def cafe_cake_island():
    cyl((0, 0, .48), .78, .8, 'marble_white', 28)
    ring((0, 0, .88), .7, .035, 'gold', n=28)
    for a in range(0,360,60):
        t=a*pi/180
        ball((.45*cos(t),.45*sin(t),.95),(.24,.24,.18),('strawberry','chocolate','matcha')[a//60%3],n=12,k=6)
    box((0,0,.99),(1.4,1.4,.05),'glass',.01)
    ring((0,0,1.03),.7,.03,'gold',n=28)
    arch((0,0,1.0),1.38,1.0,.05,'glass')
    finish('cake_island', '大理石蛋糕玻璃罩岛台', 'cafe', price=2600, support_top_y=1.02)


def cafe_mug_cupboard():
    legs(.75, .4, .08, .035, .03, 'walnut')
    box((0,0,.92),(1.15,.62,1.68),'oak',.06)
    for z in (.46,.86,1.26,1.66):
        box((0,-.33,z),(1.0,.04,.045),'gold',.008)
        for x in (-.38,-.13,.13,.38):
            cyl((x,-.38,z+.13),.09,.08,'white',8,(pi/2,0,0))
            ring((x,-.44,z+.13),.11,.018,'gold',rot=(pi/2,0,0),n=8)
    box((0,-.35,1.99),(1.22,.08,.1),'cream',.02)
    finish('mug_cupboard', '落地格子马克杯陈列高柜', 'cafe', price=2450)


def cafe_awning_stall():
    for x in (-.68,.68):
        rod((x,-.35,.05),(x,-.35,1.62),.045,'iron_black')
    box((0,0,.65),(1.7,.78,.98),'cream',.06)
    for x in (-.5,0,.5):
        box((x,-.43,1.55),(.48,.08,.5),'butter_yellow' if x else 'linen_oat',.04,(0,.25,0))
    rod((-.76,-.4,1.5),(.76,-.4,1.5),.035,'oak')
    for x,m in ((-.47,'strawberry'),(0,'pastry_golden'),(.47,'chocolate')):
        ball((x,-.44,1.0),(.2,.12,.14),m,n=12,k=6)
    finish('awning_stall', '奶油条纹遮阳篷甜品摊车', 'cafe', price=2100)


def cafe_dough_bench():
    legs(1.18,.5,.08,.04,.03,'walnut')
    box((0,0,.52),(1.65,.75,.13),'oak',.055)
    box((0,.05,.73),(1.5,.62,.32),'oak',.12)
    ring((0,-.36,.8),.35,.025,'copper',rot=(pi/2,0,0),n=20)
    cyl((0,-.36,.8),.3,.05,'marble_white',20,(pi/2,0,0))
    for x in (-.48,-.16,.16,.48):
        ball((x,-.08,.86),(.17,.17,.08),'pastry_golden',n=12,k=6)
    finish('dough_bench', '弧形原木揉面烘焙操作台', 'cafe', price=1950, support_top_y=.83)


def cafe_bar_sink():
    box((0,0,.48),(1.5,.7,.72),'cream',.07)
    box((0,-.36,.86),(1.58,.08,.1),'white',.025)
    box((-.34,-.39,.89),(.55,.04,.28),'stone_moss',.12)
    ring((-.34,-.43,.9),.18,.02,'copper',rot=(pi/2,0,0),n=20)
    curve([(.22,-.02,1.02),(.22,-.02,1.36),(.35,-.02,1.48),(.48,-.02,1.4)],.035,'copper')
    cyl((.48,-.02,1.4),.09,.08,'copper',16,(0,pi/2,0))
    for x in (-.62,.62):
        box((x,0,.46),(.16,.48,.55),'oak',.03)
    finish('bar_sink', '奶油瓷砖咖啡吧台洗手池', 'cafe', price=1880)


def cafe_rattan_bakery_stand():
    cyl((0,0,.12),.38,.18,'oak',12)
    cyl((0,0,.52),.28,.62,'cane',12)
    cyl((0,0,.95),.2,.6,'oak',12)
    for z,r in ((.25,.58),(.63,.46),(1.0,.34)):
        cyl((0,0,z),r,.07,'cane',12)
        ring((0,0,z+.04),r-.04,.018,'gold',n=12)
        for a in range(0,360,45):
            t=a*pi/180
            ball((r*.55*cos(t),r*.55*sin(t),z+.1),(.14,.12,.1),('pastry_golden','chocolate','strawberry')[a//45%3],n=8,k=5)
    finish('rattan_bakery_stand', '三层圆弧藤编糕点陈列架', 'cafe', price=1600)


def cafe_flour_crates():
    for x,y,z in ((-.48,0,.23),(.05,.1,.21),(.53,-.02,.2)):
        box((x,y,z),(.62,.56,.42),'oak',.045)
        for a in (-.18,.18):
            rod((x+a,y-.29,z-.16),(x+a,y-.29,z+.16),.012,'cane',n=6)
    for x in (-.42,.38):
        ball((x,-.12,.72),(.48,.38,.72),'linen_oat',n=14,k=8)
        ring((x,-.32,.73),.12,.015,'cane',rot=(pi/2,0,0),n=14)
    finish('flour_crates', '烘焙面粉袋与木箱收纳角', 'cafe', price=880)


def cafe_gingham_rug():
    box((0,0,.025),(2.05,1.18,.05),'linen_oat',.025)
    for x in (-.78,-.52,-.26,0,.26,.52,.78):
        box((x,0,.055),(.11,1.08,.012),'walnut',.005)
    for y in (-.39,-.13,.13,.39):
        box((0,y,.06),(1.9,.1,.013),'caramel',.004)
    for x in (-.98,.98):
        for y in (-.5,.5):
            curve([(x,y,.05),(x*1.05,y,.02),(x*1.08,y-.04,.01)],.012,'linen')
    finish('gingham_rug', '暖棕格纹法式长条编织毯', 'cafe', price=540)


def cafe_iron_plant_stand():
    for x in (-.43,.43):
        rod((x,0,.03),(x*.82,0,.78),.035,'iron_black')
    for z,r in ((.24,.33),(.68,.27),(1.08,.21)):
        ring((0,0,z),r,.025,'iron_black',n=24)
        cyl((0,0,z+.04),r-.04,.05,'terracotta_warm',20)
        ball((0,0,z+.25),(r*.9,r*.9,.42),'green',n=12,k=7)
        for a in (0,pi/2,pi,3*pi/2):
            leaf((0,0,z+.2),(r*.75*cos(a),r*.75*sin(a),z+.48),.12,'sage')
    finish('iron_plant_stand', '铁艺弧形双层盆栽花架', 'cafe', price=970)


def cafe_menu_pedestal():
    cyl((0,0,.12),.42,.24,'marble_white',24)
    cyl((0,0,.77),.17,1.2,'gold_antique',20)
    ring((0,0,.25),.34,.025,'copper',n=24)
    box((0,0,1.42),(.64,.18,.82),'chalkboard',.03)
    for z,w in ((1.68,.36),(1.5,.48),(1.34,.3)):
        box((0,-.11,z),(w,.02,.018),'linen_oat',.004)
    ring((0,0,1.87),.24,.025,'gold',n=20)
    finish('menu_pedestal', '复古黄铜落地菜单展示柱', 'cafe', price=1100)


def cafe_espresso_machine():
    box((0,0,.2),(1.0,.55,.38),'espresso',.06)
    box((0,0,.52),(.86,.48,.28),'silver',.05)
    box((0,.04,.72),(.72,.4,.1),'gold',.025)
    for x in (-.25,.25):
        cyl((x,-.27,.47),.12,.12,'silver',18,(pi/2,0,0))
        rod((x,-.33,.49),(x,-.33,.31),.018,'gold')
        ball((x,-.33,.25),(.15,.15,.05),'espresso',n=10,k=5)
    for x in (-.32,.32):
        tube([(x,.17,.53),(x,.24,.44),(x+.12,.24,.28)],.018,'copper',6)
    for x in (-.36,0,.36): cyl((x,.18,.78),.09,.05,'white',14)
    finish('espresso_machine', '意式双头半自动浓缩咖啡机', 'cafe', 'tabletop', 1380)


def cafe_siphon_brewer():
    cyl((0,0,.06),.34,.12,'copper',20)
    rod((0,0,.11),(0,0,.65),.025,'copper')
    ball((0,0,.62),(.48,.48,.38),'glass',n=18,k=10)
    ball((0,0,1.03),(.38,.38,.42),'glass',n=18,k=10)
    ring((0,0,.84),.25,.025,'copper',n=20)
    cyl((0,0,.87),.08,.1,'dark',14)
    ball((0,0,.22),(.25,.25,.14),'copper',n=14,k=7)
    finish('siphon_brewer', '复古黄铜虹吸咖啡壶', 'cafe', 'tabletop', 920)


def cafe_latte_cup():
    lathe((0,0,.06),[(.22,0),(.27,.04),(.26,.17),(.21,.24)],'white',20)
    ring((0,0,.24),.22,.018,'gold',n=20)
    ring((0,0,.02),.3,.025,'gold',n=24)
    ring((0,0,.28),.13,.018,'latte',n=20)
    heart((0,-.14,.3),.11,.09,.018,'strawberry')
    rod((.25,0,.16),(.36,0,.23),.028,'white')
    finish('latte_cup', '拿铁爱心拉花陶瓷杯碟', 'cafe', 'tabletop', 390)


def cafe_iced_americano():
    lathe((0,0,.04),[(.2,0),(.25,.04),(.22,.52),(.18,.58)],'glass',20)
    ball((0,0,.28),(.4,.4,.4),'espresso',n=16,k=9)
    for z in (.28,.4,.52): ball((-.07,.03,z),(.12,.12,.08),'ice',n=10,k=6)
    rod((.05,.03,.02),(.05,.03,.7),.012,'oak',n=6)
    ring((0,0,.59),.19,.014,'glass',n=20)
    finish('iced_americano', '冰美式透明杯与木搅拌棒', 'cafe', 'tabletop', 280)


def cafe_tiered_patisserie():
    rod((0,0,.08),(0,0,.88),.025,'gold')
    for z,r in ((.18,.35),(.46,.28),(.74,.2)):
        lathe((0,0,z),[(r*.55,0),(r,.03),(r,.06),(r*.6,.08)],'gold',20)
        for a in range(0,360,90):
            t=a*pi/180
            ball((r*.52*cos(t),r*.52*sin(t),z+.1),(.1,.1,.08),('pastry_golden','strawberry','chocolate','matcha')[a//90],n=10,k=6)
    ball((0,0,.94),(.16,.16,.16),'gold',n=12,k=7)
    finish('tiered_patisserie', '法式三层鎏金高脚甜品塔', 'cafe', 'tabletop', 680)


def cafe_blueberry_cheesecake():
    cyl((0,0,.08),.38,.16,'pastry_golden',24)
    cyl((0,0,.29),.34,.3,'white',24)
    ring((0,0,.45),.31,.018,'blueberry',n=24)
    for a in range(0,360,45):
        t=a*pi/180
        ball((.2*cos(t),.2*sin(t),.5),(.1,.1,.1),'blueberry',n=10,k=6)
    for a in range(0,360,60):
        t=a*pi/180
        leaf((0,0,.5),(.29*cos(t),.29*sin(t),.58),.045,'sage')
    finish('blueberry_cheesecake', '蓝莓芝士慕斯整颗圆蛋糕', 'cafe', 'tabletop', 520)


def cafe_tiramisu_plate():
    lathe((0,0,.04),[(.42,0),(.46,.03),(.44,.08),(.36,.1)],'white',24)
    box((0,0,.23),(.64,.55,.28),'chocolate',.07)
    for x in (-.2,0,.2):
        box((x,0,.38),(.1,.52,.04),'pastry_golden',.01)
    for x in (-.25,-.08,.1,.27):
        cyl((x,-.18,.42),.018,.03,'linen_oat',8)
    finish('tiramisu_plate', '提拉米苏方盘配可可粉', 'cafe', 'tabletop', 410)


def cafe_creme_brulee():
    lathe((0,0,.08),[(.22,0),(.27,.04),(.25,.16),(.2,.2)],'white',20)
    ball((0,0,.21),(.42,.42,.12),'butter_yellow',n=16,k=8)
    ring((0,0,.27),.18,.012,'gold',n=20)
    rod((.31,0,.04),(.48,0,.24),.018,'oak')
    ball((.49,0,.26),(.08,.08,.04),'gold',n=10,k=5)
    finish('creme_brulee', '焦糖布丁陶瓷烤碗配勺', 'cafe', 'tabletop', 320)


def cafe_pastry_basket():
    lathe((0,0,.12),[(.3,0),(.38,.05),(.34,.25),(.27,.34)],'cane',20)
    ring((0,0,.34),.29,.022,'oak',n=22)
    curve([(-.28,0,.31),(-.35,0,.62),(0,0,.79),(.35,0,.62),(.28,0,.31)],.025,'cane')
    rod((-.2,-.1,.43),(-.35,-.1,.88),.05,'pastry_golden')
    rod((0,-.08,.43),(.12,-.08,.9),.045,'butter_yellow')
    curve([(.12,-.1,.47),(.25,-.1,.62),(.36,-.1,.55)],.06,'pastry_golden')
    finish('pastry_basket', '法棍牛角包与碱水结面包篮', 'cafe', 'tabletop', 460)


def cafe_berry_pancake_stack():
    for z,r in ((.08,.35),(.22,.31),(.36,.33),(.5,.29)):
        cyl((0,0,z),r,.12,'pastry_golden',22)
    ball((0,0,.67),(.18,.18,.12),'butter_yellow',n=12,k=7)
    for x,y in ((-.2,0),(.18,.06),(-.1,.18),(.08,-.18),(.28,-.12)):
        ball((x,y,.61),(.1,.1,.1),'strawberry',n=10,k=6)
    for x in (-.18,0,.18): curve([(x,.0,.59),(x+.03,.02,.74)],.018,'cream')
    finish('berry_pancake_stack', '草莓奶油三层松饼塔', 'cafe', 'tabletop', 430)


def cafe_cream_toaster():
    box((0,0,.18),(.7,.45,.36),'butter_yellow',.09)
    for x in (-.17,.17):
        box((x,-.02,.39),(.12,.28,.025),'dark',.01)
        rod((x,-.18,.42),(x,.2,.42),.012,'gold')
    rod((.43,0,.2),(.55,0,.2),.022,'gold')
    ring((0,-.24,.18),.25,.018,'white',rot=(pi/2,0,0),n=18)
    finish('cream_toaster', '奶油黄复古双槽烤面包机', 'cafe', 'tabletop', 360)


def cafe_mixing_bowl_set():
    lathe((-.22,0,.08),[(.25,0),(.3,.05),(.28,.2),(.18,.28)],'white',20)
    ring((-.22,0,.28),.19,.018,'blueberry',n=18)
    rod((.12,-.2,.08),(.5,.2,.45),.02,'oak')
    rod((.2,.2,.08),(.58,-.18,.45),.02,'oak')
    box((.35,.02,.08),(.18,.18,.06),'butter_yellow',.02)
    ball((-.22,0,.28),(.2,.2,.08),'pastry_golden',n=12,k=6)
    finish('mixing_bowl_set', '陶瓷打蛋盆与木擀面杖组', 'cafe', 'tabletop', 390)


def cafe_madeleine_cloche():
    lathe((0,0,.05),[(.34,0),(.38,.03),(.35,.08),(.28,.1)],'white',22)
    for x in (-.2,0,.2):
        ball((x,0,.16),(.16,.1,.08),'pastry_golden',n=10,k=6)
    arch((0,0,.15),.72,.55,.05,'glass')
    ring((0,0,.68),.08,.02,'gold',n=16)
    finish('madeleine_cloche', '玻璃罩玛德琳贝壳蛋糕盘', 'cafe', 'tabletop', 470)


def cafe_bean_jars():
    for x,m in ((-.25,'espresso'),(0,'latte'),(.25,'matcha')):
        cyl((x,0,.2),.11,.36,'glass',16)
        cyl((x,0,.22),.085,.27,m,14)
        cyl((x,0,.41),.12,.05,'gold',16)
        box((x,-.12,.2),(.12,.015,.045),'linen_oat',.004)
    for x in (-.25,0,.25): ring((x,0,.45),.06,.01,'gold',n=12)
    finish('bean_jars', '手写标签咖啡豆玻璃罐三件套', 'cafe', 'tabletop', 510)


def cafe_baking_scale():
    box((0,0,.12),(.65,.45,.22),'cream',.06)
    cyl((0,0,.32),.2,.08,'silver',20)
    ring((0,0,.37),.16,.012,'gold',n=18)
    for a in range(0,360,45):
        t=a*pi/180; rod((0,0,.38),(.13*cos(t),.13*sin(t),.38),.008,'espresso',n=5)
    rod((0,0,.38),(.04,-.1,.42),.012,'red')
    box((0,0,.48),(.12,.12,.12),'gold',.025)
    finish('baking_scale', '复古指针烘焙电子小台秤', 'cafe', 'tabletop', 440)


def cafe_barista_tools():
    cyl((-.2,0,.14),.16,.18,'silver',18)
    ring((-.2,0,.24),.13,.018,'gold',n=18)
    rod((-.2,0,.23),(-.2,0,.48),.025,'walnut')
    lathe((.18,0,.08),[(.14,0),(.18,.04),(.16,.2),(.11,.27)],'silver',18)
    rod((.18,0,.28),(.18,0,.54),.02,'copper')
    curve([(.36,0,.1),(.5,0,.26),(.46,0,.44)],.018,'silver')
    finish('barista_tools', '不锈钢牛奶拉花缸与压粉锤', 'cafe', 'tabletop', 360)


def cafe_donut_tower():
    rod((0,0,.06),(0,0,.78),.028,'gold')
    for z,r,m in ((.18,.28,'chocolate'),(.38,.24,'strawberry'),(.58,.2,'pastry_golden')):
        ring((0,0,z),r,.07,m,n=20,k=8)
        ring((0,0,z+.05),r-.04,.012,'cream',n=20)
        for a in (0,pi,pi/2,3*pi/2):
            ball((r*.7*cos(a),r*.7*sin(a),z+.08),(.035,.035,.02),'linen_oat',n=8,k=5)
    finish('donut_tower', '巧克力与草莓甜甜圈展示柱', 'cafe', 'tabletop', 480)


def cafe_mini_chalkboard():
    rod((-.22,0,.03),(.22,0,.03),.025,'oak')
    for x in (-.17,.17): rod((x,0,.03),(x*.75,0,.55),.025,'oak')
    box((0,0,.32),(.5,.08,.46),'chalkboard',.025)
    for z,w in ((.45,.25),(.32,.34),(.2,.18)): box((0,-.05,z),(w,.01,.015),'linen_oat',.003)
    finish('mini_chalkboard', '迷你桌面黑板今日特调立牌', 'cafe', 'tabletop', 220)


def cafe_wall_menu_board():
    box((0,0,0.62),(1.5,.08,1.18),'oak',.04)
    box((0,-.055,.62),(1.28,.02,.96),'chalkboard',.012)
    for z,w in ((.94,.72),(.75,.98),(.57,.64),(.39,.85)):
        box((0,-.07,z),(w,.01,.02),'linen_oat',.004)
    for x in (-.6,.6): ring((x,0,1.12),.06,.018,'gold',rot=(pi/2,0,0),n=14)
    finish('wall_menu_board', '木框手写咖啡价目大黑板', 'cafe', 'wall', 680)


def cafe_wall_mug_rack():
    box((0,0,.55),(1.38,.08,.16),'walnut',.025)
    for x in (-.48,-.16,.16,.48):
        rod((x,0,.5),(x,0,.18),.018,'gold')
        ring((x,0,.12),.1,.018,'white',rot=(pi/2,0,0),n=14)
    box((0,0,.94),(1.22,.06,.05),'gold',.01)
    finish('wall_mug_rack', '黄铜壁挂马克杯陈列挂架', 'cafe', 'wall', 520)


def cafe_bakery_sign():
    cyl((0,0,.7),.58,.08,'pastry_golden',28,(pi/2,0,0))
    ring((0,0,.7),.52,.05,'gold',rot=(pi/2,0,0),n=28)
    heart((0,-.06,.79),.14,.12,.02,'strawberry')
    for x in (-.28,0,.28): box((x,-.06,.55),(.14,.01,.018),'chalkboard',.003)
    rod((-.25,0,.15),(-.25,0,.25),.02,'copper'); rod((.25,0,.15),(.25,0,.25),.02,'copper')
    finish('bakery_sign', '法式面包店浮雕圆形招牌', 'cafe', 'wall', 590)


def cafe_dried_wheat_plaque():
    box((0,0,.62),(.78,.06,1.24),'oak',.03)
    for x in (-.18,.0,.18):
        rod((x,-.08,.18),(x-.08,-.08,1.0),.014,'linen_oat')
        for z in (.4,.55,.7,.85): leaf((x,-.09,z),(x-.13,-.09,z+.12),.04,'pastry_golden')
    for x in (-.34,.34):
        for z in (.45,.72): leaf((x,-.09,z),(x*.8,-.09,z+.15),.045,'lilac')
    finish('dried_wheat_plaque', '干麦穗与薰衣草挂墙木板', 'cafe', 'wall', 430)


def cafe_plate_wall_trio():
    for x,z,r,m in ((-.42,.65,.3,'blueberry'),(0,.85,.34,'strawberry'),(.42,.62,.28,'matcha')):
        lathe((x,0,z),[(r*.6,0),(r,.025),(r,.05),(r*.65,.07)],'white',22)
        ring((x,-.01,z),r*.82,.018,m,rot=(pi/2,0,0),n=22)
        ball((x,-.05,z),(.08,.02,.08),m,n=10,k=6)
    finish('plate_wall_trio', '彩绘陶瓷甜品小盘三联墙饰', 'cafe', 'wall', 490)


def cafe_copper_pan_rack():
    box((0,0,.68),(1.35,.06,.1),'oak',.02)
    for x in (-.45,0,.45):
        rod((x,0,.63),(x,0,.2),.018,'gold')
        ring((x,0,.12),.16,.025,'copper',rot=(pi/2,0,0),n=20)
        rod((x-.08,0,.12),(x+.08,0,.12),.012,'copper')
    for x in (-.28,.28):
        curve([(x,0,.62),(x-.16,0,.42),(x-.1,0,.18)],.016,'silver')
    finish('copper_pan_rack', '壁挂铜质烘焙平底锅勺组', 'cafe', 'wall', 560)


def cafe_glass_wall_sconce():
    box((0,0,.68),(.22,.08,.46),'gold',.025)
    rod((0,0,.75),(0,0,1.06),.028,'copper')
    lathe((0,0,.72),[(.18,0),(.25,.08),(.24,.22),(.14,.3)],'glass',20,rot=(pi/2,0,0),pleats=0.18)
    ball((0,-.1,.72),(.08,.02,.08),'glow',n=10,k=6)
    for a in range(0,360,45):
        t=a*pi/180; rod((0,0,.72),(.26*cos(t),0,.72+.26*sin(t)),.012,'gold')
    finish('glass_wall_sconce', '法式奶白褶皱玻璃壁灯', 'cafe', 'wall', 620, 'toggle_light')


def cafe_scallop_pendant():
    rod((0,0,1.45),(0,0,.92),.025,'gold')
    ring((0,0,1.43),.08,.018,'gold',n=16)
    for a in range(0,360,30):
        t=a*pi/180
        ball((.34*cos(t),.34*sin(t),.9),(.24,.24,.2),'cream',n=12,k=7)
    lathe((0,0,.88),[(.2,0),(.5,.08),(.58,.22),(.48,.34)],'white',28,pleats=.12)
    ball((0,0,.7),(.12,.12,.12),'glow',n=12,k=7)
    finish('scallop_pendant', '奶油花边陶瓷波浪吊灯', 'cafe', 'ceiling', 980, 'toggle_light')


def cafe_triple_globe_lamp():
    rod((0,0,0),(0,0,.62),.025,'gold')
    ring((0,0,.58),.38,.025,'gold',n=24)
    for x in (-.42,0,.42):
        rod((x,0,.58),(x,0,.22),.018,'gold')
        ball((x,0,.16),(.36,.36,.36),'glass',n=16,k=9)
        ball((x,-.12,.16),(.08,.04,.08),'glow',n=10,k=6)
        ring((x,0,.16),.19,.018,'gold',n=20)
    finish('triple_globe_lamp', '黄铜圆环三连玻璃球吊灯', 'cafe', 'ceiling', 1120, 'toggle_light')


def cafe_hanging_cup_rack():
    rod((0,0,0),(0,0,.48),.025,'iron_black')
    ring((0,0,.5),.48,.035,'iron_black',n=24)
    for a in range(0,360,60):
        t=a*pi/180
        rod((.48*cos(t),.48*sin(t),.5),(.48*cos(t),.48*sin(t),.24),.014,'gold')
        cyl((.48*cos(t),.48*sin(t),.14),.1,.12,'white',14,(pi/2,0,0))
        ball((.48*cos(t),.48*sin(t),.42),(.18,.18,.24),'green',n=10,k=7)
        leaf((.48*cos(t),.48*sin(t),.44),(.48*cos(t)+.12,.48*sin(t),.7),.05,'sage')
    ring((0,0,.18),.22,.02,'cane',n=20)
    finish('hanging_cup_rack', '悬吊式铁艺咖啡杯绿植架', 'cafe', 'ceiling', 870)


def build():
    # floor 22
    cafe_pastry_showcase(); cafe_bread_rack(); cafe_bar_register(); cafe_bistro_table(); cafe_bentwood_chair(); cafe_window_booth(); cafe_baguette_cart(); cafe_aframe_menu(); cafe_brick_oven(); cafe_bean_roaster(); cafe_bean_sacks(); cafe_prep_sideboard(); cafe_cake_island(); cafe_mug_cupboard(); cafe_awning_stall(); cafe_dough_bench(); cafe_bar_sink(); cafe_rattan_bakery_stand(); cafe_flour_crates(); cafe_gingham_rug(); cafe_iron_plant_stand(); cafe_menu_pedestal()
    # tabletop 18
    cafe_espresso_machine(); cafe_siphon_brewer(); cafe_latte_cup(); cafe_iced_americano(); cafe_tiered_patisserie(); cafe_blueberry_cheesecake(); cafe_tiramisu_plate(); cafe_creme_brulee(); cafe_pastry_basket(); cafe_berry_pancake_stack(); cafe_cream_toaster(); cafe_mixing_bowl_set(); cafe_madeleine_cloche(); cafe_bean_jars(); cafe_baking_scale(); cafe_barista_tools(); cafe_donut_tower(); cafe_mini_chalkboard()
    # wall 7
    cafe_wall_menu_board(); cafe_wall_mug_rack(); cafe_bakery_sign(); cafe_dried_wheat_plaque(); cafe_plate_wall_trio(); cafe_copper_pan_rack(); cafe_glass_wall_sconce()
    # ceiling 3
    cafe_scallop_pendant(); cafe_triple_globe_lamp(); cafe_hanging_cup_rack()
