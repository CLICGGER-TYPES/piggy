"""Moroccan boho collection. Hand-built silhouettes with tile, brass, leather and woven details."""
from kit import *

SERIES_LABEL = '摩洛哥异域波西米亚'
GOLD = 'gold_antique'
TEAL = 'mosaic_teal'
AMBER = 'mosaic_amber'
CORAL = 'mosaic_coral'
LEATHER = 'leather_brown'
BURG = 'velvet_burgundy'
NAVY = 'velvet_navy'
CREAM = 'cream'
TERRA = 'terracotta_warm'
COPPER = 'copper'


def moroccan_low_sofa():
    box((0,0,.16),(1.88,.82,.32),LEATHER,.08,seg=3)
    box((0,-.03,.40),(1.74,.73,.20),CREAM,.11,seg=4)
    for x,m in [(-.72,TEAL),(-.24,CORAL),(.24,AMBER),(.72,NAVY)]:
        box((x,.02,.67),(.42,.56,.38),m,.10,rot=(.02,(-1 if x<0 else 1)*.12,.04),seg=4)
    for x in (-.75,-.25,.25,.75):
        for side in (-1,1):
            curve([(x,side*.37,.31),(x,side*.43,.12),(x,side*.46,.03)],.012,AMBER,n=5)
    for x in (-.86,.86):
        rod((x,-.37,.20),(x,-.37,.52),.035,COPPER,n=10)
    finish('low_sofa','摩洛哥多抱枕流苏低矮大沙发','living',price=3400,interact='sit')


def moroccan_tray_table():
    for a in range(8):
        t=pi/8+a*pi/4
        rod((.40*cos(t),.29*sin(t),.02),(.53*cos(t),.39*sin(t),.42),.035,LEATHER,n=8)
    cyl((0,0,.43),.56,.08,GOLD,n=8)
    ring((0,0,.49),.48,.025,COPPER,n=24)
    star((0,0,.535),.28,.018,TEAL)
    for a in range(8):
        t=a*pi/4
        rod((.07*cos(t),.07*sin(t),.55),(.43*cos(t),.43*sin(t),.55),.012,CORAL,n=6)
    finish('tray_table','雕花铜盘八角木腿摩洛哥茶几','living',price=1680,support_top_y=.58)


def moroccan_leather_pouf():
    lathe((0,0,.04),[(.34,0),(.46,.08),(.48,.28),(.43,.46),(.30,.56)],LEATHER,n=28,aspect=.86)
    ring((0,0,.09),.34,.018,COPPER,n=24)
    ring((0,0,.52),.26,.016,GOLD,n=20)
    for i in range(12):
        t=i*tau/12
        rod((.43*cos(t),.38*sin(t),.10),(.30*cos(t),.28*sin(t),.53),.008,AMBER,n=5)
    for i,m in enumerate((TEAL,CORAL,AMBER,NAVY)):
        star(((-.16+.11*i),-.12,.58),.06,.022,m)
    finish('leather_pouf','刺绣骆驼皮圆形坐墩','living',price=980,interact='sit')


def moroccan_arch_partition():
    arch((0,0,.03),1.48,1.92,.10,GOLD)
    arch((0,-.01,.05),1.31,1.78,.12,LEATHER,.055)
    box((0,0,.10),(1.32,.13,.07),CORAL,.018)
    for row in range(5):
        for col in range(6):
            x=-.50+col*.20; z=.31+row*.25
            shape((x,-.08,z),[(0,.09),(.075,0),(0,-.09),(-.075,0)],.025,(TEAL,AMBER,CORAL,NAVY)[(row+col)%4])
    for x in (-.61,.61):
        rod((x,0,0),(x,0,1.75),.035,COPPER,n=8)
    finish('arch_partition','尖拱门马赛克彩窗立式隔断','decor',price=2400)


def moroccan_floor_lantern():
    for z,r in ((.05,.30),(.15,.25),(.72,.25),(1.22,.18),(1.35,.23)):
        ring((0,0,z),r,.025,GOLD,n=8,k=5)
    arch((0,0,.18),.42,1.02,.025,COPPER)
    for a in range(6):
        t=a*tau/6
        rod((.22*cos(t),.22*sin(t),.22),(.22*cos(t),.22*sin(t),1.10),.018,GOLD,n=6)
        shape((.23*cos(t),.23*sin(t),.62),[(0,.28),(.10,.10),(.10,-.16),(0,-.29),(-.10,-.16),(-.10,.10)],.016,(TEAL,AMBER,CORAL)[a%3])
    ball((0,0,1.42),(.12,.12,.12),COPPER,n=10,k=6)
    curve([(0,0,1.48),(0,0,1.62),(0,0,1.76)],.018,GOLD,n=6)
    finish('floor_lantern','镂空雕花黄铜六角落地大灯笼','lighting',price=1980,interact='toggle_light')


def moroccan_canopy_bed():
    box((0,0,.22),(1.70,1.20,.38),LEATHER,.08,seg=3)
    box((0,-.02,.49),(1.50,1.02,.18),CREAM,.08,seg=3)
    for x in (-.76,.76):
        for y in (-.48,.48):
            rod((x,y,.38),(x,y,1.95),.045,LEATHER,n=10)
            ball((x,y,2.00),(.11,.11,.11),GOLD,n=10,k=6)
    box((0,.02,1.96),(1.62,1.12,.08),GOLD,.025)
    for x in (-.62,-.20,.20,.62):
        curve([(x,-.54,1.94),(x*1.02,-.60,1.26),(x*1.04,-.57,.62)],.014,CREAM,n=6)
        curve([(x,.54,1.94),(x*1.02,.60,1.26),(x*1.04,.57,.62)],.014,CORAL,n=6)
    for x in (-.58,.58):
        box((x,-.50,.70),(.28,.10,.72),NAVY,.06)
    finish('canopy_bed','垂纱拱顶异域风情四柱床','bedroom',price=4200,interact='lie')


def moroccan_tile_sideboard():
    box((0,0,.42),(1.45,.52,.82),LEATHER,.045)
    box((0,-.285,.87),(1.34,.035,.66),AMBER,.015)
    for x in (-.48,0,.48):
        for z in (.62,1.06):
            shape((x,-.31,z),[(0,.15),(.13,0),(0,-.15),(-.13,0)],.018,(TEAL,CORAL,NAVY)[int((x+.48)*2.1)%3])
    for x in (-.47,0,.47):
        cyl((x,-.34,.87),.035,.035,GOLD,n=10,rot=(pi/2,0,0))
    for x in (-.55,.55):
        rod((x,.18,.03),(x,.18,.35),.035,COPPER,n=8)
    box((0,0,1.25),(1.48,.56,.08),TERRA,.025)
    finish('tile_sideboard','彩绘瓷砖贴面雕花边柜','storage',price=2850,support_top_y=1.29)


def moroccan_tile_fountain():
    cyl((0,0,.12),.72,.24,LEATHER,n=8)
    cyl((0,0,.27),.58,.12,TEAL,n=8)
    ring((0,0,.34),.54,.025,CORAL,n=24)
    cyl((0,0,.39),.10,.32,TERRA,n=16)
    for z,r in ((.66,.26),(.80,.20),(.94,.12)):
        ring((0,0,z),r,.018,GOLD,n=20)
    for a in range(8):
        t=a*tau/8
        rod((0,0,.95),(.34*cos(t),.34*sin(t),.62),.007,AMBER,n=5)
    for a in range(8):
        t=a*tau/8
        shape((.45*cos(t),.45*sin(t),.30),[(0,.08),(.07,0),(0,-.08),(-.07,0)],.025,(TEAL,AMBER,CORAL,NAVY)[a%4])
    finish('tile_fountain','摩洛哥马赛克喷泉庭院水池','decor',price=2200,interact='toggle_water')


def moroccan_arch_bookcase():
    arch((0,0,.02),1.22,1.78,.10,LEATHER)
    for z in (.30,.68,1.06,1.44):
        box((0,-.02,z),(1.00,.42,.065),GOLD,.018)
    for x in (-.45,.45):
        rod((x,0,.05),(x,0,1.50),.025,COPPER,n=8)
    colors=(TEAL,AMBER,CORAL,NAVY)
    for row,z in enumerate((.42,.80,1.18,1.54)):
        for col in range(5):
            h=.22+.04*((row+col)%3)
            box((-.38+col*.19,-.22,z+h/2),(.12,.18,h),colors[(row+col)%4],.012)
    finish('arch_bookcase','尖拱镂空木雕书架立柜','storage',price=2480)


def moroccan_kilim_rug():
    box((0,0,.025),(1.76,1.05,.05),LEATHER,.025)
    for row in range(7):
        y=-.43+row*.14
        for col in range(10):
            x=-.72+col*.16
            shape((x,y,.061),[(0,.055),(.065,0),(0,-.055),(-.065,0)],.014,(CORAL,TEAL,AMBER,NAVY)[(row+col)%4])
    for x in (-.91,.91):
        for i in range(10):
            curve([(x,-.42+i*.095,.05),(x+(0.13 if x>0 else -.13),-.42+i*.095,.05),(x+(0.21 if x>0 else -.21),-.42+i*.095,.035)],.008,CREAM,n=5)
    finish('kilim_rug','编织流苏异域几何长地毯','decor',price=760)


def moroccan_macrame_swing():
    ring((0,0,.28),.40,.035,GOLD,n=24)
    ball((0,0,.39),(.70,.58,.25),LEATHER,n=20,k=8)
    for a in range(12):
        t=a*tau/12
        curve([(.32*cos(t),.25*sin(t),.40),(.37*cos(t),.30*sin(t),.18),(.43*cos(t),.34*sin(t),.03)],.009,CREAM,n=5)
    for x,y in ((-.25,-.18),(.25,-.18),(-.25,.18),(.25,.18)):
        curve([(x*.35,y*.35,1.65),(x*.7,y*.7,1.05),(x,y,.46)],.016,COPPER,n=6)
    for x in (-.30,-.15,0,.15,.30):
        curve([(x,-.30,.08),(x*1.1,-.35,-.04),(x*1.2,-.37,-.12)],.009,(TEAL,CORAL,AMBER)[int((x+.3)*10)%3],n=5)
    finish('macrame_swing','弯月流苏波西米亚吊篮秋千椅','living',price=2100,interact='sit')


def moroccan_olive_planter():
    lathe((0,0,.04),[(.25,0),(.34,.10),(.31,.42),(.25,.53)],TERRA,n=24,aspect=.9)
    ring((0,0,.48),.27,.018,GOLD,n=20)
    for a in range(7):
        t=a*tau/7
        curve([(0,0,.48),(.16*cos(t),.14*sin(t),.82),(.22*cos(t),.18*sin(t),1.25)],.026,LEATHER,n=6)
        leaf((.16*cos(t),.14*sin(t),.82),(.22*cos(t),.18*sin(t),1.25),.13,('sage','green','moss')[a%3])
        leaf((.16*cos(t),.14*sin(t),.82),(.30*cos(t+.45),.23*sin(t+.45),1.03),.11,('green','moss','sage')[a%3])
    finish('olive_planter','陶土彩绘大橄榄树落地盆栽','plants',price=1450)


def moroccan_camel_stool():
    box((0,0,.33),(.72,.48,.18),LEATHER,.15,seg=4)
    for x in (-.25,.25):
        rod((x,-.16,.04),(x*.9,-.10,.32),.04,TERRA,n=8)
        rod((x,.16,.04),(x*.9,.10,.32),.04,TERRA,n=8)
    for i in range(9):
        t=i/8
        x=-.28+.56*t
        ball((x,-.255,.40),(.035,.035,.035),GOLD,n=8,k=5)
    curve([(-.30,-.27,.38),(-.12,-.29,.31),(.08,-.29,.39),(.30,-.27,.34)],.012,COPPER,n=6)
    finish('camel_stool','铜钉镶嵌骆驼鞍式矮凳','living',price=880,interact='sit')


def moroccan_arch_mirror():
    arch((0,.03,.05),.88,1.52,.045,GOLD)
    arch((0,0,.08),.73,1.36,.028,AMBER)
    ring((0,-.045,.75),.22,.012,COPPER,rot=(pi/2,0,0),n=20)
    for a in range(8):
        t=a*tau/8
        rod((.25*cos(t),-.07,.75+.25*sin(t)),(.36*cos(t),-.07,.75+.36*sin(t)),.008,TEAL,n=5)
    for x in (-.42,.42):
        rod((x,0,.08),(x,0,1.33),.018,CORAL,n=6)
    finish('arch_mirror','尖拱铜框彩色马赛克落地镜','decor',price=1850)


def moroccan_floor_cushions():
    for p,s,m,r in [((-.30,0,.18),(.70,.58,.22),TEAL,.12),((.30,.02,.28),(.62,.54,.25),CORAL,-.16),((0,-.22,.43),(.62,.48,.22),AMBER,.08),((-.05,.22,.53),(.45,.40,.20),NAVY,-.12)]:
        box(p,s,m,.12,rot=(.02,r,.03),seg=4)
    for i,(x,y,z) in enumerate(((-.58,-.18,.18),(.58,-.16,.21),(-.32,.28,.28),(.30,.28,.32))):
        rod((x,y-.28,z),(x,y-.40,z-.16),.009,GOLD,n=5)
    finish('floor_cushions','波西米亚堆叠彩色大落地抱枕堆','living',price=1140,interact='sit')


def moroccan_mosaic_bistro():
    cyl((0,0,.55),.45,.08,GOLD,n=24)
    ring((0,0,.60),.38,.022,COPPER,n=24)
    for a in range(8):
        t=a*tau/8
        shape((.22*cos(t),.22*sin(t),.65),[(0,.08),(.07,0),(0,-.08),(-.07,0)],.018,(TEAL,AMBER,CORAL,NAVY)[a%4])
    for a in range(4):
        t=pi/4+a*pi/2
        rod((.25*cos(t),.25*sin(t),.52),(.35*cos(t),.35*sin(t),.04),.032,LEATHER,n=8)
    finish('mosaic_bistro','彩色瓷砖圆顶异域小方桌','living',price=1360,support_top_y=.69)


def moroccan_tent_nook():
    box((0,0,.12),(1.40,1.00,.22),LEATHER,.08)
    box((0,-.04,.30),(1.18,.82,.17),CREAM,.08)
    for x,y in ((-.58,-.40),(.58,-.40),(-.58,.40),(.58,.40)):
        rod((x,y,.18),(x*.7,y*.7,1.75),.028,COPPER,n=7)
    curve([(-.68,-.48,1.55),(0,-.72,1.78),(.68,-.48,1.55)],.022,AMBER,n=7)
    curve([(-.68,.48,1.55),(0,.72,1.78),(.68,.48,1.55)],.022,TEAL,n=7)
    for x in (-.48,-.16,.16,.48):
        curve([(x,-.50,1.55),(x*1.15,-.56,.95),(x*1.3,-.55,.34)],.013,CORAL,n=5)
    for x,m in [(-.36,TEAL),(0,AMBER),(.36,NAVY)]: box((x,-.37,.52),(.28,.20,.34),m,.06)
    finish('tent_nook','异域帐篷顶休闲午睡角','living',price=2650,interact='lie')


def moroccan_spice_stand():
    for z,w in ((.16,.58),(.54,.46),(.92,.34)):
        box((0,0,z),(w,.34,.07),LEATHER,.02)
        for x in (-w*.30,0,w*.30):
            lathe((x,-.06,z+.09),[(.055,0),(.08,.08),(.05,.18)],(TEAL,AMBER,CORAL)[int((x+w)*8)%3],n=12)
    for x in (-.25,.25): rod((x,0,.10),(x,0,1.08),.023,COPPER,n=7)
    ball((0,0,1.13),(.10,.10,.10),GOLD,n=10,k=6)
    finish('spice_stand','黄铜雕花三层香料展示架','storage',price=1280)


def moroccan_belly_basket():
    lathe((0,0,.04),[(.27,0),(.43,.12),(.46,.36),(.37,.62),(.27,.78)],'cane',n=28,aspect=.85,pleats=.10)
    for z,r in ((.08,.30),(.22,.42),(.42,.43),(.64,.34)):
        ring((0,0,z),r,.014,GOLD,n=24)
    for x in (-.22,.22): curve([(x*.6,0,.72),(x,.02,.86),(x*.8,.02,1.02)],.018,LEATHER,n=6)
    for i,m in enumerate((TEAL,AMBER,CORAL,NAVY)):
        shape((-.24+i*.16,-.39,.40),[(0,.10),(.07,0),(0,-.10),(-.07,0)],.018,m)
    finish('belly_basket','手工编织藤条圆肚大收纳筐','storage',price=920)


def moroccan_cactus_urn():
    lathe((0,0,.03),[(.28,0),(.38,.12),(.34,.42),(.25,.54)],TERRA,n=24,aspect=.88)
    ring((0,0,.50),.27,.018,GOLD,n=24)
    for z,r in ((.56,.18),(.86,.15),(1.13,.11)):
        lathe((0,0,z),[(r,.0),(r*.88,.26),(r*.52,.50)],'green',n=16)
        for a in range(6):
            t=a*tau/6
            rod((r*cos(t),r*sin(t),z+.12),(r*1.16*cos(t),r*1.16*sin(t),z+.12),.006,CREAM,n=4)
    finish('cactus_urn','彩绘陶罐沙漠仙人掌大盆栽','plants',price=1320)


def moroccan_painted_armoire():
    box((0,0,.84),(1.12,.52,1.62),LEATHER,.055)
    box((-.28,-.29,.86),(.48,.035,1.44),TEAL,.018)
    box((.28,-.29,.86),(.48,.035,1.44),CORAL,.018)
    for x,m in [(-.28,AMBER),(.28,GOLD)]:
        arch((x,-.32,.28),.30,.58,.018,m)
        ring((x,-.34,1.22),.10,.018,NAVY,n=16)
    for x in (-.28,.28): cyl((x,-.34,.86),.028,.028,GOLD,n=10,rot=(pi/2,0,0))
    box((0,0,1.69),(1.18,.58,.08),TERRA,.025)
    for x in (-.43,.43): rod((x,.18,.05),(x,.18,.35),.04,COPPER,n=8)
    finish('painted_armoire','异域雕花双门彩色衣橱','storage',price=3200)


def moroccan_carved_pillar():
    lathe((0,0,.04),[(.28,0),(.32,.08),(.24,.18),(.22,.65),(.28,.74)],LEATHER,n=20)
    for z in (.20,.39,.58): ring((0,0,z),.23,.018,GOLD,n=20)
    box((0,0,.80),(.64,.58,.12),TERRA,.035)
    star((0,-.31,.81),.18,.022,TEAL)
    for a in range(8):
        t=a*tau/8
        leaf((0,0,.84),(.32*cos(t),.27*sin(t),1.12+.12*(a%2)),.11,('green','sage','moss')[a%3])
    finish('carved_pillar','阿拉伯尖拱纹雕花立柱花台','plants',price=1180,support_top_y=.92)


def moroccan_mint_tea_set():
    lathe((-.22,0,.09),[(.12,0),(.18,.08),(.16,.24),(.09,.31)],COPPER,n=20)
    curve([(-.08,-.02,.24),(.08,-.03,.34),(.22,-.03,.26)],.025,COPPER,n=6)
    ring((-.22,0,.31),.09,.012,GOLD,n=16)
    for (x,y),m in [((.12,-.15),TEAL),((.31,.02),AMBER),((.05,.18),CORAL)]:
        cyl((x,y,.075),.075,.13,m,n=16)
        ring((x,y,.145),.058,.009,GOLD,n=14)
    box((.12,.02,.025),(.78,.52,.05),LEATHER,.025)
    finish('mint_tea_set','银质长嘴薄荷茶壶与彩绘玻璃杯','tabletop',mount='tabletop',price=820)


def moroccan_tagine_pot():
    lathe((0,0,.04),[(.23,0),(.33,.08),(.34,.18),(.25,.27)],TERRA,n=24)
    lathe((0,0,.27),[(.30,0),(.22,.18),(.07,.45),(.03,.52)],AMBER,n=24)
    ring((0,0,.27),.30,.014,GOLD,n=22)
    for a in range(8):
        t=a*tau/8
        rod((.08*cos(t),.08*sin(t),.37),(.24*cos(t),.24*sin(t),.18),.008,CORAL,n=5)
    ball((0,0,.54),(.09,.09,.09),TEAL,n=10,k=6)
    finish('tagine_pot','锥形陶土塔吉锅炖菜','tabletop',mount='tabletop',price=560)


def moroccan_mosaic_lamp():
    cyl((0,0,.07),.18,.08,GOLD,n=16)
    lathe((0,0,.16),[(.13,0),(.22,.10),(.20,.34),(.13,.46)],TEAL,n=20)
    for a in range(8):
        t=a*tau/8
        shape((.20*cos(t),.20*sin(t),.29),[(0,.10),(.065,0),(0,-.10),(-.065,0)],.018,(AMBER,CORAL,NAVY,CREAM)[a%4])
    cyl((0,0,.48),.06,.05,GOLD,n=12)
    finish('mosaic_lamp','彩色马赛克玻璃发光小夜灯','tabletop',mount='tabletop',price=640,interact='toggle_light')


def moroccan_brass_censer():
    cyl((0,0,.04),.18,.08,GOLD,n=20)
    lathe((0,0,.10),[(.14,0),(.19,.12),(.14,.36),(.10,.56)],COPPER,n=20)
    for z in (.18,.34,.50): ring((0,0,z),.145,.012,TEAL,n=18)
    for a in range(8):
        t=a*tau/8
        rod((.14*cos(t),.14*sin(t),.15),(.14*cos(t),.14*sin(t),.50),.009,GOLD,n=5)
    ball((0,0,.62),(.13,.13,.13),AMBER,n=10,k=6)
    finish('brass_censer','镂空黄铜雕花塔形熏香炉','tabletop',mount='tabletop',price=710)


def moroccan_spice_bowls():
    box((0,0,.025),(.78,.50,.05),LEATHER,.025)
    for i,(x,y,m) in enumerate(((-.27,-.13,TEAL),(0,-.13,AMBER),(.27,-.13,CORAL),(-.13,.14,NAVY),(.15,.14,TERRA))):
        lathe((x,y,.09),[(.08,0),(.11,.05),(.10,.12),(.06,.16)],m,n=14)
        ball((x+.11,y-.02,.10),(.08,.035,.035),COPPER,n=8,k=5)
    for x in (-.35,.35): rod((x,-.21,.07),(x,.20,.07),.012,GOLD,n=5)
    finish('spice_bowls','五彩香料小陶碗与铜勺托盘','tabletop',mount='tabletop',price=530)


def moroccan_genie_lamp():
    lathe((0,0,.04),[(.14,0),(.20,.08),(.18,.18),(.11,.26),(.07,.40)],COPPER,n=22)
    curve([(.07,-.02,.36),(.18,-.02,.42),(.30,-.02,.34),(.38,-.02,.40)],.025,GOLD,n=6)
    curve([(-.07,-.02,.35),(-.18,-.02,.47),(-.22,-.02,.55),(-.12,-.02,.62)],.018,AMBER,n=6)
    ring((0,0,.25),.16,.014,TEAL,n=20)
    ball((.38,.40,.40),(.08,.08,.08),CORAL,n=10,k=6)
    finish('genie_lamp','雕花古铜神灯造型摆件','tabletop',mount='tabletop',price=610)


def moroccan_dates_platter():
    lathe((0,0,.03),[(.28,0),(.40,.06),(.44,.10),(.32,.15)],GOLD,n=28)
    ring((0,0,.14),.34,.018,CORAL,n=24)
    for i in range(12):
        t=i*tau/12
        ball((.21*cos(t),.18*sin(t),.19+.025*(i%3)),(.11,.07,.055),LEATHER,n=10,k=6)
    for i in range(5):
        ball((-.08+.04*i,-.02,.24),(.06,.045,.04),(AMBER,TEAL,NAVY,CORAL,CREAM)[i],n=8,k=5)
    finish('dates_platter','彩釉手绘水果干椰枣大果盘','tabletop',mount='tabletop',price=590)


def moroccan_pampas_vase():
    lathe((0,0,.04),[(.13,0),(.20,.10),(.18,.30),(.11,.43)],TEAL,n=22)
    ring((0,0,.40),.13,.014,GOLD,n=18)
    for a in range(7):
        t=(a-3)*.16
        curve([(0,0,.42),(.08*sin(t),.02,.72),(.16*sin(t),.02,1.02)],.009,CREAM,n=5)
        ball((.16*sin(t),.02,1.03),(.08,.025,.12),AMBER,n=8,k=5)
    for a in range(6):
        t=a*tau/6
        rod((.19*cos(t),.19*sin(t),.18),(.19*cos(t),.19*sin(t),.32),.008,CORAL,n=5)
    finish('pampas_vase','波西米亚流苏陶瓷小花瓶插干草','tabletop',mount='tabletop',price=480)


def moroccan_inlay_box():
    box((0,0,.12),(.58,.40,.22),LEATHER,.035)
    box((0,-.21,.25),(.52,.025,.18),GOLD,.008)
    for x in (-.18,0,.18):
        shape((x,-.23,.25),[(0,.055),(.045,0),(0,-.055),(-.045,0)],.014,(TEAL,AMBER,CORAL)[int((x+.18)*6)%3])
    ring((0,-.24,.25),.07,.009,CREAM,rot=(pi/2,0,0),n=16)
    box((0,0,.28),(.62,.44,.06),COPPER,.02)
    finish('inlay_box','镶嵌贝母木质首饰宝盒','tabletop',mount='tabletop',price=620)


def moroccan_amphora_jug():
    lathe((0,0,.04),[(.15,0),(.22,.08),(.24,.30),(.18,.46),(.10,.53)],TERRA,n=24)
    ring((0,0,.48),.12,.014,GOLD,n=18)
    for side in (-1,1): curve([(side*.17,0,.30),(side*.32,0,.42),(side*.18,0,.52)],.018,COPPER,n=6)
    for a in range(6):
        t=a*tau/6
        leaf((0,-.13,.18),(.13*cos(t),-.14,.30+.10*sin(t)),.06,(TEAL,AMBER,CORAL)[a%3])
    finish('amphora_jug','异域彩绘双耳陶土小水罐','tabletop',mount='tabletop',price=520)


def moroccan_candle_trio():
    box((0,0,.025),(.66,.30,.05),LEATHER,.025)
    for x,z,r,m in [(-.22,.18,.08,TEAL),(0,.25,.10,AMBER),(.22,.14,.07,CORAL)]:
        cyl((x,0,z),r,.28 if z>.2 else .20,GOLD,n=16)
        ring((x,0,z+.15),r*.72,.010,m,n=16)
        ball((x,0,z+.30),(.035,.035,.06),'washi_glow',n=8,k=5)
    for x in (-.28,.28): curve([(x,-.14,.05),(x*1.2,-.17,-.06)],.008,CREAM,n=5)
    finish('candle_trio','彩色玻璃串珠黄铜小烛台组','tabletop',mount='tabletop',price=670,interact='toggle_light')


def moroccan_darbuka_drum():
    lathe((0,0,.05),[(.15,0),(.20,.08),(.18,.32),(.11,.48)],LEATHER,n=24,aspect=.72)
    ring((0,0,.07),.15,.018,GOLD,n=20)
    ring((0,0,.49),.11,.018,COPPER,n=20)
    for a in range(8):
        t=a*tau/8
        rod((.16*cos(t),.11*sin(t),.10),(.12*cos(t),.08*sin(t),.45),.008,AMBER,n=5)
    shape((0,-.11,.28),[(0,.10),(.08,0),(0,-.10),(-.08,0)],.018,TEAL)
    finish('darbuka_drum','阿拉伯手鼓（达布卡鼓）桌摆','tabletop',mount='tabletop',price=490)


def moroccan_hammered_compote():
    cyl((0,0,.05),.16,.10,COPPER,n=20)
    lathe((0,0,.13),[(.12,0),(.18,.20),(.28,.36),(.38,.43)],GOLD,n=24)
    ring((0,0,.45),.37,.018,AMBER,n=24)
    for a in range(10):
        t=a*tau/10
        ball((.23*cos(t),.20*sin(t),.50+.03*(a%2)),(.10,.065,.06),LEATHER,n=9,k=5)
    rod((0,0,.43),(0,0,.72),.035,COPPER,n=10)
    cyl((0,0,.74),.18,.06,GOLD,n=20)
    finish('hammered_compote','铜质锤纹雕花水果高脚托盘','tabletop',mount='tabletop',price=760)


def moroccan_mezze_plate():
    lathe((0,0,.03),[(.28,0),(.43,.06),(.46,.11),(.32,.16)],AMBER,n=28)
    ring((0,0,.14),.36,.018,TEAL,n=24)
    for x,y,r,m in [(-.17,0,.11,CREAM),(.17,0,.10,TERRA),(0,.10,.08,CORAL),(0,-.10,.07,NAVY)]:
        lathe((x,y,.17),[(r*.5,0),(r,.04),(r*.78,.08)],m,n=16)
    for x in (-.30,.30):
        rod((x,-.11,.17),(x*.5,.12,.18),.009,GOLD,n=5)
    for x in (-.13,.13): box((x,.24,.18),(.16,.07,.035),LEATHER,.012)
    finish('mezze_plate','彩绘陶盘装中东烤饼与鹰嘴豆泥','tabletop',mount='tabletop',price=540)


def moroccan_mini_arch_screen():
    arch((0,0,.04),.58,.78,.05,GOLD)
    arch((0,-.02,.06),.47,.67,.055,LEATHER,.035)
    for row in range(3):
        for col in range(3):
            x=-.20+col*.20; z=.20+row*.18
            shape((x,-.07,z),[(0,.06),(.05,0),(0,-.06),(-.05,0)],.016,(TEAL,AMBER,CORAL)[(row+col)%3])
    rod((-.34,0,.04),(-.34,0,.22),.025,COPPER,n=7)
    rod((.34,0,.04),(.34,0,.22),.025,COPPER,n=7)
    finish('mini_arch_screen','尖拱门造型迷你彩窗桌面摆件','tabletop',mount='tabletop',price=430)


def moroccan_amber_perfume():
    lathe((0,0,.04),[(.11,0),(.16,.08),(.14,.25),(.09,.34)],AMBER,n=22)
    ring((0,0,.30),.11,.012,GOLD,n=18)
    lathe((0,0,.35),[(.07,0),(.05,.16),(.07,.22)],COPPER,n=18)
    ball((0,0,.58),(.12,.12,.12),AMBER,n=12,k=7)
    for a in range(6):
        t=a*tau/6
        shape((.12*cos(t),-.10,.23+.08*sin(t)),[(0,.05),(.04,0),(0,-.05),(-.04,0)],.012,(TEAL,CORAL,GOLD)[a%3])
    finish('amber_perfume','琥珀色异域雕花精油香水瓶','tabletop',mount='tabletop',price=510)


def moroccan_brass_astrolabe():
    ring((0,0,.24),.26,.018,GOLD,n=28)
    ring((0,0,.24),.18,.012,COPPER,n=24)
    ring((0,0,.24),.08,.010,TEAL,n=20)
    rod((-.28,0,.24),(.28,0,.24),.012,AMBER,n=6)
    rod((0,-.28,.24),(0,.28,.24),.012,CORAL,n=6)
    ball((0,0,.24),(.05,.05,.05),GOLD,n=10,k=6)
    cyl((0,0,.02),.10,.08,LEATHER,n=16)
    for x in (-.12,.12): rod((x,0,.07),(x,0,.24),.012,COPPER,n=5)
    finish('brass_astrolabe','迷你黄铜望远镜与星盘摆件','tabletop',mount='tabletop',price=830)


def moroccan_tile_planter():
    lathe((0,0,.04),[(.14,0),(.20,.08),(.18,.28),(.12,.38)],TERRA,n=22)
    ring((0,0,.36),.13,.014,GOLD,n=18)
    for a in range(8):
        t=a*tau/8
        shape((.17*cos(t),.17*sin(t),.19),[(0,.06),(.05,0),(0,-.06),(-.05,0)],.014,(TEAL,AMBER,CORAL,NAVY)[a%4])
    for x,y in ((-.06,0),(.06,.02),(0,.07)):
        ball((x,y,.49),(.10,.10,.16),'moss_glow',n=12,k=7)
        for a in range(5):
            t=a*tau/5
            leaf((x,y,.52),(x+.07*cos(t),y+.07*sin(t),.59),.035,('green','sage','moss')[a%3])
    finish('tile_planter','彩绘马赛克陶瓷小多肉盆','tabletop',mount='tabletop',price=460)


def moroccan_wall_mirror():
    arch((0,.04,.04),.82,1.26,.05,GOLD)
    arch((0,0,.07),.68,1.12,.035,AMBER)
    ring((0,-.045,.62),.23,.014,COPPER,rot=(pi/2,0,0),n=28)
    ring((0,-.06,.62),.16,.010,TEAL,rot=(pi/2,0,0),n=20)
    for a in range(8):
        t=a*tau/8
        star((.28*cos(t),-.07,.62+.28*sin(t)),.055,.016,(CORAL,NAVY,AMBER,TEAL)[a%4],rot=(pi/2,0,0))
    finish('wall_mirror','尖拱门马赛克镶嵌装饰挂镜','wall','wall',price=980)


def moroccan_woven_tapestry():
    box((0,0,.55),(1.00,.035,1.05),CREAM,.012)
    rod((-.58,.01,1.10),(.58,.01,1.10),.025,LEATHER,n=8)
    for i,m in enumerate((TEAL,AMBER,CORAL,NAVY,GOLD)):
        shape((-.40+i*.20,-.035,.62),[(0,.30),(.12,.10),(0,-.24),(-.12,.10)],.018,m)
    for i in range(13):
        x=-.56+i*.093
        rod((x,.00,.03),(x,.00,-.20-.05*(i%3)),.010,(CORAL,AMBER,TEAL)[i%3],n=5)
    finish('woven_tapestry','手工编织流苏波西米亚挂毯','wall','wall',price=790)


def moroccan_basket_wall_set():
    for x,z,r,m in [(-.42,.65,.23,TEAL),(0,.85,.28,AMBER),(.42,.65,.23,CORAL),(-.20,.28,.20,NAVY),(.24,.28,.20,TERRA)]:
        ring((x,0,z),r,.028,GOLD,rot=(pi/2,0,0),n=24)
        shape((x,-.025,z),[(0,r*.7),(r*.58,0),(0,-r*.7),(-r*.58,0)],.018,m,rot=(pi/2,0,0))
        for a in range(6):
            t=a*tau/6
            rod((x+r*.55*cos(t),-.04,z+r*.55*sin(t)),(x+r*.82*cos(t),-.05,z+r*.82*sin(t)),.007,COPPER,n=5)
    finish('basket_wall_set','彩绘编织草盘五连异域墙饰','wall','wall',price=860)


def moroccan_lantern_sconce():
    box((0,.02,.48),(.34,.12,.62),LEATHER,.025)
    arch((0,-.04,.33),.44,.60,.035,GOLD)
    arch((0,-.08,.36),.31,.46,.025,TEAL,.04)
    for x in (-.12,0,.12): rod((x,-.10,.30),(x,-.10,.76),.009,COPPER,n=5)
    for x,m in [(-.11,AMBER),(0,CORAL),(.11,NAVY)]: shape((x,-.12,.52),[(0,.11),(.045,0),(0,-.11),(-.045,0)],.012,m)
    ball((0,-.12,.86),(.09,.09,.09),GOLD,n=10,k=6)
    finish('lantern_sconce','镂空黄铜彩玻璃异域壁灯','wall','wall',price=720,interact='toggle_light')


def moroccan_star_tile_art():
    box((0,.02,.52),(.86,.06,1.02),TERRA,.025)
    star((0,-.03,.52),.38,.035,TEAL,rot=(pi/2,0,0))
    ring((0,-.06,.52),.40,.018,GOLD,rot=(pi/2,0,0),n=24)
    for a in range(8):
        t=a*tau/8
        star((.22*cos(t),-.07,.52+.22*sin(t)),.09,.022,(AMBER,CORAL,NAVY,CREAM)[a%4],rot=(pi/2,0,0))
    for x in (-.30,.30): rod((x,.00,.06),(x,.00,.98),.018,COPPER,n=6)
    finish('star_tile_art','马赛克星纹八角瓷砖艺术壁牌','wall','wall',price=840)


def moroccan_arch_wall_shelf():
    arch((0,.04,.05),.76,.92,.05,LEATHER)
    box((0,-.06,.30),(.62,.24,.07),GOLD,.018)
    box((0,-.06,.65),(.62,.24,.07),COPPER,.018)
    for x in (-.27,.27):
        rod((x,-.02,.08),(x,-.02,.82),.018,TEAL,n=6)
    for x,z,m in [(-.18,.40,AMBER),(0,.40,CORAL),(.18,.40,NAVY),(-.16,.74,TEAL),(.16,.74,GOLD)]:
        lathe((x,-.22,z),[(.04,0),(.07,.08),(.04,.17)],m,n=12)
    finish('arch_wall_shelf','尖拱雕花木质波西米亚壁挂架','wall','wall',price=690)


def moroccan_moon_bell_hanging():
    shape((0,.01,.67),[(0,.36),(.28,.18),(.42,.02),(.28,-.18),(0,-.36),(-.28,-.18),(-.42,.02),(-.28,.18)],.06,GOLD,rot=(pi/2,0,0))
    ring((0,-.05,.67),.28,.015,COPPER,rot=(pi/2,0,0),n=24)
    for x,z in [(-.28,.35),(0,.25),(.28,.35),(-.17,.08),(.17,.08)]:
        curve([(x*.5,0,.62),(x*.8,-.04,z+.15),(x,-.05,z)],.009,CREAM,n=5)
        ball((x,-.06,z),(.06,.06,.08),TEAL,n=8,k=5)
    rod((0,.01,1.05),(0,.01,1.32),.018,LEATHER,n=6)
    finish('moon_bell_hanging','铜铃流苏弯月异域风铃壁挂','wall','wall',price=580)


def moroccan_mosaic_chandelier():
    rod((0,0,1.55),(0,0,1.95),.022,GOLD,n=7)
    ring((0,0,1.48),.24,.018,COPPER,n=24)
    for (x,y,z),m in [((-.34,-.05,.95),TEAL),((0,.10,1.06),AMBER),((.34,-.02,.90),CORAL)]:
        curve([(0,0,1.50),(x*.5,y*.5,1.22),(x,y,z+.25)],.012,LEATHER,n=5)
        lathe((x,y,z),[(.10,0),(.16,.10),(.14,.30),(.09,.42)],m,n=18)
        ring((x,y,z+.30),.13,.012,GOLD,n=18)
        for a in range(5):
            t=a*tau/5
            shape((x+.14*cos(t),y+.14*sin(t),z+.20),[(0,.07),(.04,0),(0,-.07),(-.04,0)],.012,(TEAL,AMBER,CORAL,NAVY,CREAM)[a])
    finish('mosaic_chandelier','彩色马赛克玻璃三连错落吊灯','ceiling','ceiling',price=2200,interact='toggle_light')


def moroccan_pierced_pendant():
    rod((0,0,1.18),(0,0,1.72),.022,GOLD,n=7)
    lathe((0,0,.36),[(.05,0),(.34,.12),(.46,.48),(.25,.78)],GOLD,n=28,aspect=.82)
    for z,r in ((.18,.28),(.36,.40),(.58,.37),(.76,.23)):
        ring((0,0,z),r,.014,COPPER,n=24)
    for a in range(12):
        t=a*tau/12
        ball((.34*cos(t),.28*sin(t),.48),(.035,.035,.035),TEAL if a%2 else CORAL,n=8,k=5)
    ball((0,0,.83),(.10,.10,.10),AMBER,n=10,k=6)
    finish('pierced_pendant','镂空黄铜锥形清真寺圆顶吊灯','ceiling','ceiling',price=1840,interact='toggle_light')


def moroccan_macrame_pendant():
    rod((0,0,1.32),(0,0,1.86),.020,LEATHER,n=7)
    for x,y in ((-.22,-.12),(.22,-.12),(-.20,.16),(.20,.16)):
        curve([(0,0,1.34),(x*.4,y*.4,1.06),(x,y,.74)],.012,CREAM,n=6)
    for z,r in ((.20,.40),(.38,.46),(.56,.40),(.72,.28)):
        ring((0,0,z),r,.014,COPPER,n=24)
    for a in range(12):
        t=a*tau/12
        curve([(.38*cos(t),.38*sin(t),.55),(.48*cos(t),.48*sin(t),.30),(.52*cos(t),.52*sin(t),.02)],.009,(TEAL,AMBER,CORAL,NAVY)[a%4],n=5)
    ball((0,0,.48),(.25,.25,.25),'washi_glow',n=14,k=8)
    finish('macrame_pendant','编织流苏波西米亚多层灯罩吊灯','ceiling','ceiling',price=1620,interact='toggle_light')


def build():
    moroccan_low_sofa()
    moroccan_tray_table()
    moroccan_leather_pouf()
    moroccan_arch_partition()
    moroccan_floor_lantern()
    moroccan_canopy_bed()
    moroccan_tile_sideboard()
    moroccan_tile_fountain()
    moroccan_arch_bookcase()
    moroccan_kilim_rug()
    moroccan_macrame_swing()
    moroccan_olive_planter()
    moroccan_camel_stool()
    moroccan_arch_mirror()
    moroccan_floor_cushions()
    moroccan_mosaic_bistro()
    moroccan_tent_nook()
    moroccan_spice_stand()
    moroccan_belly_basket()
    moroccan_cactus_urn()
    moroccan_painted_armoire()
    moroccan_carved_pillar()
    moroccan_mint_tea_set()
    moroccan_tagine_pot()
    moroccan_mosaic_lamp()
    moroccan_brass_censer()
    moroccan_spice_bowls()
    moroccan_genie_lamp()
    moroccan_dates_platter()
    moroccan_pampas_vase()
    moroccan_inlay_box()
    moroccan_amphora_jug()
    moroccan_candle_trio()
    moroccan_darbuka_drum()
    moroccan_hammered_compote()
    moroccan_mezze_plate()
    moroccan_mini_arch_screen()
    moroccan_amber_perfume()
    moroccan_brass_astrolabe()
    moroccan_tile_planter()
    moroccan_wall_mirror()
    moroccan_woven_tapestry()
    moroccan_basket_wall_set()
    moroccan_lantern_sconce()
    moroccan_star_tile_art()
    moroccan_arch_wall_shelf()
    moroccan_moon_bell_hanging()
    moroccan_mosaic_chandelier()
    moroccan_pierced_pendant()
    moroccan_macrame_pendant()
