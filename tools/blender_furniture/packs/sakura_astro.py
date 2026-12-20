"""Sakura Astro - hand-sculpted cherry blossom and celestial furniture."""
from math import sin, cos, pi, tau
from kit import *

SERIES_LABEL = '樱花星空与奇幻天文'
PAIR = (-1, 1)


def blossom(x, y, z, s=.16, m='sakura_pink'):
    for i in range(5):
        a = i*tau/5
        ball((x+cos(a)*s*.62, y+sin(a)*s*.62, z), (s*.62, s*.42, s*.18), m, n=7, k=4)
    ball((x, y, z+.02), (s*.28, s*.28, s*.2), 'star_gold', n=7, k=4)


def blossom_branch(points, scale=.1):
    curve(points, scale*.22, 'walnut_dark', 7, 3)
    for i, p in enumerate(points[1:-1]):
        blossom(p[0], p[1]-.015, p[2], scale*(.8+.12*(i%2)))


def constellation(cx, cy, cz, r=.42, color='star_gold'):
    pts = [(cx-r*.55,cy,cz+r*.25),(cx-r*.12,cy-.02,cz+r*.5),
           (cx+r*.3,cy,cz+r*.2),(cx+r*.53,cy,cz-r*.32),(cx,cy,cz-r*.43)]
    for a,b in zip(pts,pts[1:]): rod(a,b,.009,'gold_antique',n=6)
    for i,p in enumerate(pts): star(p,.045 if i%2 else .062,.018,color)


def floor_base(r=.42, h=.1, m='astro_midnight'):
    cyl((0,0,h/2),r,h,m,24)
    ring((0,0,h+.018),r*.85,.018,'gold_antique',n=24,k=6)


def legs(w, d, h, r=.04, spread=.03, m='oak'):
    for sx in (-1, 1):
        for sy in (-1, 1):
            rod((sx*(w/2+spread), sy*(d/2+spread), 0),
                (sx*w/2, sy*d/2, h), r, m, r*.72)


def crescent_shape(p, r, d, m='sakura_pink'):
    ball(p,(r*1.55,d,r*1.55),m,n=12,k=8)
    ball((p[0]+r*.34,p[1]-.015,p[2]+r*.12),(r*1.36,d*1.2,r*1.36),'astro_midnight',n=12,k=8)


def crescent_chair():
    floor_base(.63,.11,'gold_antique')
    crescent_shape((0,.02,.77),.62,.32,'sakura_pink')
    box((0,-.03,.43),(1.02,.74,.18),'velvet_navy',.09)
    box((0,-.39,.67),(1.03,.12,.54),'gold_antique',.04)
    for x in (-.31,0,.31): star((x,-.405,.86),.055,.022,'star_gold')
    finish('crescent_moon_chair','发光新月湾沙发椅','living','floor',price=2480,interact='sit')


def full_moon():
    rod((0,0,.02),(0,0,.36),.035,'gold_antique')
    ring((0,0,.39),.64,.025,'gold_antique',n=28,k=7)
    ball((0,0,.68),(1.08,1.08,1.08),'washi_glow',n=24,k=14)
    for p in [(-.28,-.5,.79),(.33,-.48,.51),(.18,-.49,.91)]: ball(p,(.13,.035,.08),'cream',n=8,k=5)
    star((0,-.56,.68),.1,.035,'star_gold')
    finish('glowing_full_moon','悬浮发光奶油满月大球灯','lighting','floor',price=1680)


def blossom_branches():
    floor_base(.33,.08,'marble_white')
    lathe((0,0,.08),[(.28,0),(.33,.06),(.26,.21),(.2,.48),(.31,.58)],'marble_white',24)
    blossom_branch([(0,.02,.48),(-.18,.02,.84),(-.36,.01,1.2),(-.52,.02,1.48)],.12)
    blossom_branch([(0,.03,.56),(.18,.01,.9),(.3,.02,1.26),(.47,.01,1.44)],.1)
    blossom_branch([(0,.03,.66),(-.05,.02,1.02),(.05,.01,1.35),(.17,.01,1.57)],.085)
    finish('blossom_branches','粉色樱花枝条大瓷瓶落地花艺','decor', 'floor',price=1320)


def blossom_pond():
    lathe((0,0,.08),[(.72,0),(.88,.05),(.93,.13),(.82,.22),(.62,.28)],'stone_moss',32)
    ball((0,0,.245),(1.42,1.12,.11),'water_clear',n=24,k=8)
    for x,y,s in [(-.38,-.18,.15),(.2,.16,.11),(.46,-.2,.08),(-.08,.31,.08)]: blossom(x,y,.33,s)
    for x,y in [(-.55,.26),(.55,.25),(.58,-.35),(-.63,-.31)]: ball((x,y,.22),(.16,.13,.1),'stone_moss')
    finish('blossom_pond_stone','樱花飘落青石庭院赏花水盆','garden','floor',price=1140)


def picnic_set():
    box((0,0,.035),(1.56,1.25,.07),'sakura_pink',.04)
    for x in (-.63,-.21,.21,.63): box((x,0,.077),(.035,1.23,.012),'cream',.004)
    for y in (-.5,-.16,.18,.52): box((0,y,.078),(1.55,.032,.012),'cream',.004)
    lathe((.38,-.08,.18),[(.12,0),(.16,.05),(.17,.19),(.12,.25)],'marble_white')
    ring((.38,-.08,.31),.12,.015,'gold_antique')
    for x,y in [(-.38,-.18),(-.1,.27),(.08,-.38)]: blossom(x,y,.13,.12)
    ball((-.35,.28,.17),(.26,.22,.16),'pastry_golden',n=12,k=7)
    finish('picnic_set','赏花格子布艺樱花野餐垫组','living','floor',price=860)


def viewing_lantern():
    cyl((0,0,.55),.38,1.0,'sakura_pink',6)
    cyl((0,0,.55),.27,1.01,'washi_glow',8)
    ring((0,0,.09),.4,.045,'gold_antique')
    ring((0,0,1.01),.4,.045,'gold_antique')
    for i in range(6): rod((0,0,.1),(0,0,1),.018,'gold_antique',n=6)
    star((0,-.3,.55),.19,.025,'star_gold')
    finish('viewing_lantern','粉色六角和纸樱花落地灯笼','lighting','floor',price=920)


def astro_telescope():
    floor_base(.42,.08,'gold_antique')
    for a in (0,2*pi/3,4*pi/3): rod((0,0,.1),(cos(a)*.48,sin(a)*.48,.78),.035,'gold_antique')
    cyl((0,0,.42),.08,.62,'chrome',16)
    rod((-.1,-.02,.68),(.68,-.02,.99),.1,'astro_midnight',n=12)
    cyl((.7,-.02,1.0),.15,.38,'chrome',16,(0,pi/2,0))
    ring((.51,-.02,.92),.13,.025,'gold_antique',(0,pi/2,0),20,6)
    star((.82,-.02,1.0),.07,.025,'star_gold',(0,pi/2,0))
    finish('astro_telescope','黄铜三脚架大型天文折射望远镜','study','floor',price=1980)


def flying_saucer():
    lathe((0,0,.56),[(.16,0),(.65,.06),(.9,.18),(.68,.29),(.22,.34)],'chrome',32,aspect=.62)
    ball((0,0,.72),(.5,.5,.25),'glass',n=20,k=9)
    for i in range(8):
        a=i*tau/8; ball((cos(a)*.58,sin(a)*.4,.52),(.09,.09,.09),'washi_glow',n=8,k=5)
    ring((0,0,.51),.71,.022,'neon_cyan',n=28,k=6)
    finish('flying_saucer','悬浮光束银色外星飞碟 UFO','decor','floor',price=1760)


def armillary():
    floor_base(.45,.1,'oak')
    ring((0,0,.68),.42,.028,'gold_antique',(pi/5,0,0),28,7)
    ring((0,0,.68),.42,.028,'star_gold',(0,pi/3,pi/7),28,7)
    ring((0,0,.68),.42,.025,'gold_antique',(pi/2,pi/8,pi/4),28,7)
    ball((0,0,.68),(.17,.17,.17),'astro_midnight',n=14,k=8)
    rod((0,0,.12),(0,0,.52),.045,'gold_antique')
    finish('armillary_stand','黄金环绕大型星象浑天仪立座','study','floor',price=2120)


def starlight_bed():
    box((0,0,.17),(1.65,2.15,.22),'oak',.07)
    box((0,-.03,.34),(1.52,1.98,.18),'velvet_navy',.08)
    box((0,.96,.76),(1.56,.15,.98),'astro_midnight',.06)
    for x in (-.5,-.18,.18,.5): star((x,.87,1.02),.09,.03,'star_gold')
    for x in (-.62,.62): rod((x,.67,.4),(x,.67,1.35),.032,'gold_antique')
    rod((-.62,.67,1.35),(.62,.67,1.35),.032,'gold_antique')
    finish('starlight_bed','星空午夜蓝绒面星座双人床','bedroom','floor',price=2380,interact='lie')


def petal_coffee_table():
    legs(.66,.48,.35,.04,.04,'gold_antique')
    for i in range(6):
        a=i*tau/6; ball((cos(a)*.36,sin(a)*.26,.49),(.52,.38,.12),'sakura_pink',n=12,k=6)
    cyl((0,0,.5),.34,.06,'water_clear',24)
    ring((0,0,.54),.35,.022,'gold_antique')
    finish('petal_coffee_table','樱花瓣造型粉金低矮圆茶几','living','floor',price=980,support_top_y=.54)


def astro_bookcase():
    box((0,0,1.05),(1.35,.45,2.1),'walnut_dark',.07)
    arch((0,-.24,.05),1.23,1.95,.06,'gold_antique')
    for z in (.35,.75,1.16,1.56): box((0,-.25,z),(1.12,.08,.06),'gold_antique',.02)
    for x,z in [(-.4,.52),(.12,.91),(-.2,1.35),(.38,1.75)]:
        star((x,-.31,z),.08,.025,'star_gold'); rod((x,-.31,z),(x+.18,-.31,z+.12),.008,'gold_antique')
    finish('astro_bookcase','星座星图鎏金拱门高大书柜','study','floor',price=2180,support_top_y=2.12)


def stargazer_lounger():
    legs(1.25,1.0,.16,.05,.04,'gold_antique')
    box((0,0,.3),(1.45,1.08,.18),'astro_midnight',.1)
    ball((0,.18,.63),(1.35,.75,.46),'velvet_navy',(.18,0,0),18,9)
    ball((0,-.35,.56),(1.35,.3,.42),'sakura_pink',(.32,0,0),16,8)
    for x in (-.45,0,.45): star((x,-.56,.67),.065,.03,'star_gold')
    finish('stargazer_lounger','满天星斗圆弧形观星躺椅','living','floor',price=1760,interact='sit')


def indoor_tree():
    lathe((0,0,.08),[(.33,0),(.42,.08),(.38,.2),(.29,.3)],'marble_white',24)
    rod((0,0,.26),(0,0,1.46),.12,'walnut_dark',.09)
    for pts in [[(0,0,.8),(-.35,0,1.12),(-.6,0,1.35)],[(0,0,1.02),(.38,0,1.29),(.56,0,1.5)],[(0,0,1.22),(-.12,0,1.53),(.1,0,1.68)]]: blossom_branch(pts,.12)
    for x,y,z in [(-.56,.02,1.37),(.56,.02,1.51),(.1,.02,1.68),(-.2,.02,1.28)]: blossom(x,y,z,.17)
    finish('indoor_tree','樱花树干与粉云花冠室内赏花树','decor','floor',price=1520)


def planetarium_pillar():
    cyl((0,0,.66),.33,1.32,'astro_midnight',24)
    ring((0,0,.22),.34,.025,'gold_antique'); ring((0,0,1.18),.34,.025,'star_gold')
    ball((0,-.1,.72),(.38,.38,.38),'washi_glow',n=18,k=10)
    for i in range(12):
        a=i*tau/12; star((cos(a)*.2,-.32,.72+sin(a)*.2),.035,.016,'star_gold')
    finish('planetarium_pillar','十二星座星象投影仪落地柱','lighting','floor',price=1740)


def astronaut_suit():
    floor_base(.36,.08,'astro_midnight')
    ball((0,0,.77),(.46,.35,.75),'enamel_white',n=18,k=10)
    ball((0,-.02,1.45),(.38,.36,.4),'enamel_white',n=16,k=9)
    ball((0,-.29,1.46),(.25,.05,.17),'chrome',n=12,k=7)
    for x in (-.34,.34): rod((x*.65,0,.78),(x*.95,-.03,1.15),.105,'enamel_white',n=12)
    for x in (-.18,.18): rod((x,0,.15),(x*.9,0,.48),.11,'enamel_white',n=12)
    star((0,-.34,.82),.1,.03,'sakura_pink')
    finish('astronaut_suit','航天员登月白色宇航服立像','decor','floor',price=1550)


def lunar_rover_stool():
    ring((0,0,.4),.42,.15,'stone_moss',n=24,k=8)
    ball((0,0,.4),(.72,.72,.43),'stone_moss',n=20,k=10)
    for x,y,z,r in [(-.2,-.35,.54,.12),(.2,-.2,.58,.08),(.03,.2,.6,.1)]: ball((x,y,z),(r,r*.8,r*.35),'astro_midnight',n=10,k=6)
    ring((0,0,.62),.34,.018,'washi_glow')
    finish('lunar_rover_stool','发光陨石坑月球表面装饰圆凳','living','floor',price=820,interact='sit')


def zodiac_rug():
    cyl((0,0,.025),.82,.05,'astro_midnight',32)
    for i in range(12):
        a=i*tau/12; star((cos(a)*.58,sin(a)*.58,.06),.055,.018,'star_gold')
    ring((0,0,.06),.66,.018,'sakura_pink',n=32,k=6)
    ring((0,0,.065),.4,.012,'gold_antique',n=32,k=6)
    finish('zodiac_rug','樱花瓣渐变星空圆织地毯','living','floor',price=560)


def moon_floor_mirror():
    ring((0,0,1.0),.58,.045,'gold_antique',n=28,k=7)
    ball((0,.03,1.0),(.84,.08,1.0),'water_clear',n=20,k=12)
    ball((.2,-.03,1.17),(.67,.1,.78),'astro_midnight',n=12,k=8)
    crescent_shape((-.3,-.09,1.48),.18,.035,'star_gold')
    rod((-.45,0,.1),(-.45,0,.62),.04,'gold_antique'); rod((.45,0,.1),(.45,0,.62),.04,'gold_antique')
    finish('moon_floor_mirror','新月金框星空落地全身穿衣镜','bedroom','floor',price=1440)


def observatory_desk():
    legs(1.2,.54,.68,.05,.03,'walnut_dark')
    box((0,0,.73),(1.45,.7,.13),'walnut_dark',.04)
    box((0,-.34,.79),(1.32,.05,.08),'gold_antique',.02)
    cyl((-.45,.1,.92),.16,.05,'marble_white',20)
    ball((-.45,.1,1.07),(.16,.16,.16),'astro_midnight')
    for x in (-.18,.05,.28): star((x,-.38,.82),.045,.02,'star_gold')
    finish('observatory_desk','观星学者深蓝实木天文写字桌','study','floor',price=1880,support_top_y=.795)


def petal_pile():
    for x,y,z,s in [(-.4,-.2,.12,.32),(.0,-.15,.15,.38),(.38,-.08,.12,.3),(-.18,.2,.18,.3),(.24,.26,.16,.27),(.0,.05,.28,.3)]: ball((x,y,z),(s,s*.75,s*.38),'sakura_pink',n=14,k=8)
    for x,y in [(-.4,.1),(.33,.15),(0,-.4)]: blossom(x,y,.3,.12)
    finish('petal_pile','落樱纷飞粉色花瓣蓬松落地堆','decor','floor',price=420)


def celestial_pedestal():
    lathe((0,0,0),[(.42,0),(.46,.07),(.3,.18),(.3,.57),(.46,.68)],'astro_midnight',24)
    cyl((0,0,.73),.5,.08,'gold_antique',28)
    ring((0,0,.78),.35,.018,'star_gold')
    constellation(0,-.28,.9,.29)
    finish('celestial_pedestal','星座圆桌与星象罗盘展示台','study','floor',price=1280,support_top_y=.77)


def nova_light():
    cyl((0,0,.08),.18,.08,'gold_antique',16)
    star((0,0,.35),.33,.2,'washi_glow')
    star((0,-.12,.35),.23,.22,'star_gold')
    ring((0,0,.35),.37,.018,'gold_antique')
    finish('nova_light','经典发光五角星星星灯','lighting','tabletop',price=520)


def blossom_bonsai():
    lathe((0,0,.05),[(.27,0),(.32,.07),(.25,.2),(.2,.24)],'clay',20)
    rod((0,0,.2),(0,0,.64),.07,'walnut_dark')
    blossom_branch([(0,0,.42),(-.2,0,.59),(-.4,0,.76)],.1)
    blossom_branch([(0,0,.5),(.2,0,.67),(.38,0,.76)],.09)
    finish('blossom_bonsai','迷你樱花树紫砂盆景','decor','tabletop',price=480)


def orrery_model():
    cyl((0,0,.08),.27,.12,'gold_antique',20); rod((0,0,.14),(0,0,.58),.025,'gold_antique')
    ball((0,0,.58),(.16,.16,.16),'star_gold')
    for i,(r,z,m) in enumerate(((.22,.54,'astro_midnight'),(.34,.62,'sakura_pink'),(.45,.5,'water_clear'))):
        ring((0,0,z),r,.014,'gold_antique',(i*.3,.25,i*.4),24,6)
        ball((r*.7,0,z+.04),(.1,.1,.1),m,n=10,k=6)
    finish('orrery_model','黄铜齿轮太阳系行星运行仪','decor','tabletop',price=720)


def celestial_globe():
    cyl((0,0,.08),.24,.1,'gold_antique',20); rod((0,0,.12),(0,0,.38),.025,'gold_antique')
    ball((0,0,.58),(.58,.58,.58),'astro_midnight',n=20,k=12)
    for lat in (-.3,0,.3): ring((0,0,.58+lat),.28,.012,'star_gold',n=24,k=5)
    constellation(0,-.32,.62,.2,'sakura_pink')
    finish('celestial_globe','午夜蓝金星象天球仪桌摆','decor','tabletop',price=640)


def glass_teapot():
    ball((0,0,.26),(.46,.38,.38),'water_clear',n=18,k=10)
    ring((0,0,.45),.2,.025,'gold_antique')
    curve([(.35,0,.3),(.55,0,.38),(.52,0,.5),(.3,0,.5)],.035,'gold_antique')
    rod((-.36,0,.31),(-.6,0,.5),.045,'gold_antique')
    for x in (-.6,.6): cyl((x,0,.1),.13,.12,'marble_white',16)
    for x in (-.6,.6): blossom(x,0,.18,.1)
    finish('glass_teapot','樱花瓣玻璃透明赏花茶壶杯组','kitchen','tabletop',price=580)


def mochi_plate():
    lathe((0,0,.06),[(.4,0),(.45,.03),(.42,.07),(.3,.09)],'marble_white',24)
    for x,y,m in [(-.2,0,'sakura_pink'),(.2,.03,'matcha'),(0,-.2,'pastry_golden')]:
        ball((x,y,.18),(.25,.2,.16),m,n=14,k=8)
        ball((x,y-.12,.18),(.12,.04,.08),'cream',n=10,k=6)
    blossom(0,.2,.15,.09)
    finish('mochi_plate','粉色樱饼与抹茶大福和果子盘','kitchen','tabletop',price=420)


def aries_figurine():
    cyl((0,0,.06),.28,.1,'gold_antique',20)
    ball((0,0,.42),(.42,.23,.5),'gold_antique',n=16,k=9)
    for x in (-.24,.24): rod((x*.5,-.02,.62),(x,.0,.95),.05,'star_gold'); ring((x,0,.98),.1,.025,'gold_antique',n=16,k=6)
    star((0,-.22,.44),.07,.025,'sakura_pink')
    finish('aries_figurine','白羊座鎏金双角星座雕像','decor','tabletop',price=490)


def libra_scale():
    cyl((0,0,.07),.25,.12,'gold_antique',20); rod((0,0,.12),(0,0,.75),.025,'gold_antique')
    rod((-.35,0,.66),(.35,0,.66),.022,'gold_antique')
    for x in (-.35,.35):
        rod((x,0,.66),(x,0,.4),.013,'gold_antique'); lathe((x,0,.32),[(.16,0),(.2,.04),(.16,.07)],'sakura_pink',16)
    constellation(0,-.24,.86,.22)
    finish('libra_scale','天秤座鎏金双盘星象天平','decor','tabletop',price=520)


def aquarius_urn():
    lathe((0,0,.06),[(.2,0),(.28,.08),(.2,.28),(.3,.38),(.2,.47)],'porcelain_blue',24)
    ring((0,0,.48),.21,.02,'gold_antique')
    for i in range(5):
        a=i*pi/4; rod((0,0,.36),(cos(a)*.26,-.01,.1+sin(a)*.18),.018,'water_clear')
    star((0,-.25,.33),.06,.02,'star_gold')
    finish('aquarius_urn','水瓶座星空彩釉流水宝瓶','decor','tabletop',price=540)


def star_fragment_jar():
    lathe((0,0,.06),[(.22,0),(.25,.04),(.2,.3),(.25,.34)],'water_clear',20)
    ring((0,0,.39),.21,.025,'gold_antique')
    for x,y,z in [(-.1,0,.18),(.1,-.01,.23),(0,.02,.3),(.12,.01,.13)]: star((x,y,z),.055,.025,'washi_glow')
    cyl((0,0,.43),.2,.06,'gold_antique',20)
    finish('star_fragment_jar','发光玻璃瓶装许愿星碎片','decor','tabletop',price=460)


def astrolabe_kit():
    ring((0,0,.32),.28,.03,'gold_antique',(pi/2,0,0),24,7); ring((0,0,.32),.18,.018,'star_gold',(pi/2,0,0),20,6)
    rod((-.35,-.02,.12),(.35,-.02,.12),.018,'walnut_dark')
    ball((.1,-.08,.12),(.12,.12,.12),'sakura_pink'); leaf((-.2,-.08,.1),(.12,-.08,.25),.05,'star_gold')
    finish('astrolabe_kit','复古黄铜迷你星盘与羽毛笔','study','tabletop',price=620)


def snowglobe():
    cyl((0,0,.07),.27,.12,'gold_antique',20)
    ball((0,0,.42),(.52,.52,.58),'water_clear',n=20,k=12)
    rod((0,0,.18),(0,0,.48),.04,'walnut_dark'); blossom(0,0,.6,.12)
    for x,y in [(-.2,.0),(.18,.1),(.05,-.16)]: star((x,y,.34),.035,.02,'washi_glow')
    finish('snowglobe','粉色樱花雪花球水晶音乐盒','decor','tabletop',price=680)


def rocket_model():
    cyl((0,0,.1),.22,.1,'gold_antique',20)
    lathe((0,0,.18),[(.18,0),(.16,.45),(.08,.65),(.001,.75)],'enamel_white',20)
    for x in (-.19,.19): shape((x,0,.34),[(0,-.14),(.13,0),(0,.14)],.05,'sakura_pink')
    ball((0,0,.57),(.11,.11,.11),'washi_glow')
    for x in (-.07,.07): star((x,-.13,.08),.04,.02,'neon_pink')
    finish('rocket_model','迷你航天火箭发射模型摆件','decor','tabletop',price=430)


def saturn_lamp():
    cyl((0,0,.08),.2,.1,'gold_antique',20); rod((0,0,.12),(0,0,.34),.025,'gold_antique')
    ball((0,0,.48),(.32,.32,.32),'washi_glow',n=16,k=9)
    ring((0,0,.48),.42,.025,'star_gold',(pi/7,0,0),28,6)
    ring((0,0,.48),.32,.014,'astro_midnight',(pi/7,0,0),24,5)
    finish('saturn_lamp','土星光环悬浮夜光小台灯','lighting','tabletop',price=560)


def amethyst_cluster():
    cyl((0,0,.07),.27,.13,'stone_moss',20)
    for i,(x,y,h) in enumerate([(-.2,0,.38),(-.08,.03,.65),(.08,.02,.52),(.2,0,.36),(0,-.1,.78)]):
        lathe((x,y,.14),[(.1,0),(.12,h*.72),(.04,h),(.001,h+.08)],'violet',8)
    ring((0,0,.2),.23,.018,'gold_antique')
    finish('amethyst_cluster','星空紫蓝渐变水晶晶簇摆件','decor','tabletop',price=510)


def petal_trinket_tray():
    for i in range(6):
        a=i*tau/6; ball((cos(a)*.2,sin(a)*.2,.1),(.42,.3,.08),'oak',n=12,k=6)
    cyl((0,0,.1),.27,.05,'gold_antique',20)
    blossom(0,0,.17,.12)
    finish('petal_trinket_tray','樱花造型木质小首饰托盘','decor','tabletop',price=350)


def mini_projector():
    cyl((0,0,.1),.25,.18,'astro_midnight',20)
    ball((0,0,.32),(.42,.42,.28),'glass',n=18,k=9)
    for i in range(9):
        a=i*tau/9; star((cos(a)*.2,-.24,.34+sin(a)*.1),.035,.018,'washi_glow')
    ring((0,0,.35),.24,.018,'gold_antique')
    finish('mini_projector','银河投影半球桌面星空仪','lighting','tabletop',price=590)


def blossom_desk_clock():
    cyl((0,0,.1),.25,.08,'marble_white',20)
    ball((0,0,.42),(.5,.14,.5),'blush',n=18,k=10)
    ring((0,-.08,.42),.25,.025,'gold_antique',(pi/2,0,0),24,6)
    for i in range(5): blossom(cos(i*tau/5)*.28,-.1,.42+sin(i*tau/5)*.28,.08)
    rod((0,0,.12),(0,0,.2),.025,'gold_antique')
    finish('blossom_desk_clock','粉金樱花陶瓷小摆钟','decor','tabletop',price=450)


def blossom_clock():
    cyl((0,0,.06),.42,.08,'astro_midnight',28,(pi/2,0,0))
    ring((0,0,.02),.43,.03,'gold_antique',(pi/2,0,0),28,7)
    for i in range(5):
        a=i*tau/5; blossom(cos(a)*.29,-.05,sin(a)*.29+.0,.13)
    rod((0,-.1,.0),(.12,-.1,.18),.012,'gold_antique'); rod((0,-.1,.0),(-.02,-.1,-.2),.012,'gold_antique')
    finish('blossom_clock','五瓣粉嫩樱花挂墙钟','decor','wall',price=650)


def star_chart_frame():
    box((0,0,.48),(1.18,.08,.86),'walnut_dark',.04)
    box((0,-.05,.48),(1.0,.025,.68),'astro_midnight',.01)
    constellation(0,-.1,.5,.34)
    for x in (-.42,.42): star((x,-.08,.75),.05,.02,'sakura_pink')
    finish('star_chart_frame','午夜蓝烫金星象图鉴大挂画','decor','wall',price=720)


def blossom_wreath():
    ring((0,0,.42),.47,.09,'walnut_dark',(pi/2,0,0),28,8)
    for i in range(9):
        a=i*tau/9; blossom(cos(a)*.47,-.1,.42+sin(a)*.47,.13)
    finish('blossom_wreath','樱花枝条与粉色花瓣圆门环','decor','wall',price=680)


def crescent_wall_sconce():
    crescent_shape((0,0,.5),.42,.08,'gold_antique')
    ball((-.16,-.09,.5),(.48,.04,.48),'astro_midnight',n=16,k=9)
    rod((.28,-.12,.22),(.28,-.12,.74),.025,'gold_antique')
    for z in (.22,.42,.62): star((.28,-.14,z),.045,.018,'washi_glow')
    finish('crescent_wall_sconce','鎏金弯月与垂星发光壁灯','lighting','wall',price=760)


def moon_phase_garland():
    rod((-.7,0,.7),(.7,0,.7),.025,'gold_antique')
    for i in range(7):
        x=-.6+i*.2; crescent_shape((x,-.06,.43+(.12 if i%2 else 0)),.11,.04,'star_gold')
        rod((x,0,.7),(x,0,.55),.012,'gold_antique')
    finish('moon_phase_garland','月相盈亏七连金环装饰挂串','decor','wall',price=620)


def starry_wall_mirror():
    arch((0,0,.46),1.12,.9,.07,'gold_antique')
    box((0,-.05,.42),(.82,.025,.56),'water_clear',.02)
    for x,z in [(-.3,.55),(.25,.72),(.12,.28),(.37,.38)]: star((x,-.1,z),.045,.018,'washi_glow')
    ring((0,-.08,.45),.38,.015,'neon_cyan',(pi/2,0,0),24,6)
    finish('starry_wall_mirror','星空拱窗造型蓝色发光壁镜','decor','wall',price=740)


def star_wall_shelf():
    box((0,0,.12),(1.18,.36,.08),'oak',.025)
    for x in (-.46,0,.46): rod((x,.1,.16),(x,.1,.5),.025,'gold_antique'); star((x,-.1,.58),.11,.03,'sakura_pink')
    box((0,.08,.47),(1.02,.06,.06),'gold_antique',.015)
    finish('star_wall_shelf','樱花和风折扇与星辰壁挂架','decor','wall',price=590)


def starry_garland_ceiling():
    rod((0,0,0), (0,0,-.32), .03, 'gold_antique')
    for i in range(7):
        a=i*tau/7; x=cos(a)*.43; y=sin(a)*.43; z=-.32-(.12 if i%2 else .24)
        rod((0,0,-.3),(x,y,z),.012,'gold_antique'); star((x,y,z),.1,.04,('sakura_pink','star_gold','washi_glow')[i%3])
    ring((0,0,-.32),.43,.025,'gold_antique',n=24,k=6)
    finish('starry_garland_ceiling','五彩发光星星垂吊串','lighting','ceiling',price=780)


def solar_system_mobile():
    rod((0,0,0),(0,0,-.38),.03,'gold_antique')
    ball((0,0,-.5),(.18,.18,.18),'star_gold')
    for i in range(8):
        a=i*tau/8; r=.2+.055*i; z=-.5+sin(a)*.2
        rod((0,0,-.5),(cos(a)*r,sin(a)*r,z),.009,'gold_antique')
        ball((cos(a)*r,sin(a)*r,z),(0.06+.012*(i%3),)*3,('astro_midnight','sakura_pink','water_clear')[i%3],n=10,k=6)
    ring((0,0,-.5),.4,.014,'gold_antique',n=24,k=5)
    finish('solar_system_mobile','迷你太阳系九大行星旋转吊饰','decor','ceiling',price=840)


def blossom_halo_lamp():
    rod((0,0,0),(0,0,-.32),.03,'gold_antique')
    ring((0,0,-.48),.55,.07,'walnut_dark',n=28,k=8)
    for i in range(8):
        a=i*tau/8; blossom(cos(a)*.55,sin(a)*.55,-.48,.12)
    for a in (0,pi/2,pi,3*pi/2):
        rod((0,0,-.32),(cos(a)*.45,sin(a)*.45,-.48),.015,'gold_antique')
    ball((0,0,-.46),(.28,.28,.18),'washi_glow',n=16,k=8)
    finish('blossom_halo_lamp','樱花枝环与粉色和纸球浪漫吊灯','lighting','ceiling',price=920)


def build():
    # Ground 22
    crescent_chair(); full_moon(); blossom_branches(); blossom_pond(); picnic_set(); viewing_lantern()
    astro_telescope(); flying_saucer(); armillary(); starlight_bed(); petal_coffee_table(); astro_bookcase()
    stargazer_lounger(); indoor_tree(); planetarium_pillar(); astronaut_suit(); lunar_rover_stool(); zodiac_rug()
    moon_floor_mirror(); observatory_desk(); petal_pile(); celestial_pedestal()
    # Tabletop 18
    nova_light(); blossom_bonsai(); orrery_model(); celestial_globe(); glass_teapot(); mochi_plate()
    aries_figurine(); libra_scale(); aquarius_urn(); star_fragment_jar(); astrolabe_kit(); snowglobe()
    rocket_model(); saturn_lamp(); amethyst_cluster(); petal_trinket_tray(); mini_projector(); blossom_desk_clock()
    # Wall 7
    blossom_clock(); star_chart_frame(); blossom_wreath(); crescent_wall_sconce(); moon_phase_garland(); starry_wall_mirror(); star_wall_shelf()
    # Ceiling 3
    starry_garland_ceiling(); solar_system_mobile(); blossom_halo_lamp()
