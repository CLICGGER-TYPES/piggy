"""Antique vintage European study, fifty individually sculpted heirloom props."""
from math import sin, cos, pi, tau
from kit import *

SERIES_LABEL = '复古欧式古董书房'
FRONT = (pi/2, 0, 0)

def bead(p,r,m='gold_antique',n=8):
    ball(p,(2*r,2*r,2*r),m,n=n,k=5)

def _feet(w,d,h,m='walnut_dark'):
    for x in (-w/2,w/2):
        for y in (-d/2,d/2):
            lathe((x,y,0),[(.055,0),(.075,.05),(.045,h*.55),(.07,h)],m,10)

def _tufts(x0,x1,z0,z1,y,m='velvet_burgundy'):
    for x in (x0,(x0+x1)/2,x1):
        for z in (z0,z1):
            bead((x,y,z),.035,m,8)

def _ornament(x,y,z,m='gold_antique'):
    ring((x,y,z),.07,.012,m,n=14,k=5)
    ball((x,y,z),(.06,.035,.06),m,n=8,k=5)

def antique_writing_desk():
    _feet(1.26,.55,.50); box((0,0,.53),(1.62,.72,.14),'walnut_dark',.045)
    box((0,.18,.76),(1.38,.32,.36),'mahogany',.035)
    for x in (-.48,0,.48):
        box((x,-.19,.70),(.35,.05,.22),'walnut_dark',.018); _ornament(x,-.225,.70)
    box((0,-.02,.86),(1.74,.78,.10),'marble_white',.028)
    for x in (-.64,.64): curve([(x,-.34,.88),(x*.86,-.38,1.06),(x*.68,-.35,1.18)],.018,'gold_antique',6)
    finish('writing_desk','深胡桃雕花维多利亚写字台','study','floor',support_top_y=.91)

def antique_chesterfield_sofa():
    _feet(1.52,.66,.13,'mahogany'); box((0,0,.22),(1.82,.92,.26),'walnut_dark',.09)
    box((0,.27,.64),(1.82,.23,.88),'velvet_emerald',.12)
    box((0,-.05,.43),(1.58,.67,.28),'velvet_emerald',.12)
    for x in (-.65,-.33,0,.33,.65):
        for z in (.50,.77): bead((x,-.41,z),.035,'gold_antique',8)
    for x in (-.82,.82): box((x,-.02,.55),(.20,.78,.55),'velvet_emerald',.09)
    finish('chesterfield_sofa','祖母绿丝绒拉扣切斯特菲尔德沙发','living','floor',interact='sit')

def antique_wingback_chair():
    _feet(.62,.58,.12,'mahogany'); box((0,0,.25),(.82,.78,.24),'leather_brown',.08)
    box((0,.23,.76),(.76,.24,1.12),'leather_brown',.12); box((0,-.03,.52),(.67,.62,.30),'leather_brown',.12)
    for s in (-1,1):
        curve([(s*.32,.18,.42),(s*.49,.18,.72),(s*.45,.18,1.21),(s*.31,.18,1.48)],.075,'leather_brown',8)
    _tufts(-.20,.20,.57,.82,-.35,'leather_red')
    finish('wingback_chair','复古棕色牛皮高背翼椅','living','floor',interact='sit')

def antique_grandfather_clock():
    _feet(.48,.30,.12,'mahogany'); box((0,0,.86),(.62,.42,1.48),'mahogany',.04)
    box((0,-.23,1.18),(.47,.035,.60),'water_clear',.012); ring((0,-.255,1.43),.19,.025,'gold_antique',FRONT,n=20)
    for a in range(12): rod((0,-.29,1.43),(.145*cos(a*tau/12),-.29,1.43+.145*sin(a*tau/12)),.008,'gold_antique',n=5)
    rod((0,-.30,1.43),(.10,-.30,1.50),.012,'gold_antique',n=6); rod((0,-.30,1.43),(0,-.30,1.31),.009,'gold_antique',n=6)
    box((0,0,1.68),(.72,.48,.16),'walnut_dark',.04); _ornament(0,-.27,1.75)
    finish('grandfather_clock','维多利亚红木落地大摆钟','study','floor')

def antique_library_bookcase():
    box((0,0,1.08),(1.72,.46,2.16),'walnut_dark',.045)
    for z in (.28,.72,1.16,1.60,2.02): box((0,-.25,z),(1.48,.06,.055),'mahogany',.015)
    for x in (-.70,.70): box((x,-.03,1.08),(.10,.50,2.12),'mahogany',.025)
    for x,z,c in ((-.52,.48,'leather_red'),(-.24,.48,'velvet_emerald'),(.12,.48,'leather_brown'),(.42,.48,'velvet_navy'),(-.53,.92,'leather_brown'),(-.23,.92,'leather_red'),(.18,.92,'velvet_emerald'),(.48,.92,'leather_brown'),(-.46,1.38,'velvet_navy'),(-.15,1.38,'leather_red'),(.18,1.38,'leather_brown'),(.46,1.38,'velvet_emerald'),(-.45,1.82,'leather_red'),(.0,1.82,'leather_brown'),(.42,1.82,'velvet_navy')): box((x,-.30,z),(.16,.12,.30),'leather_brown' if c=='leather_brown' else c,.012)
    rod((-.85,-.40,.08),(-.85,-.40,1.05),.025,'gold_antique',n=8); rod((-.85,-.40,.08),(-.45,-.40,.08),.025,'gold_antique',n=8)
    finish('library_bookcase','带滑动书梯的古典高大书柜','study','floor')

def antique_canopy_bed():
    _feet(1.34,1.76,.20); box((0,0,.30),(1.62,2.0,.22),'mahogany',.055); box((0,0,.46),(1.48,1.82,.22),'velvet_navy',.10)
    for x in (-.70,.70):
        for y in (-.82,.82):
            rod((x,y,.38),(x,y,1.95),.06,'mahogany',.045); ball((x,y,1.98),(.16,.16,.16),'gold_antique',n=10,k=6)
    for z in (1.86,2.04):
        rod((-.70,-.82,z),(.70,-.82,z),.035,'mahogany',n=8); rod((-.70,.82,z),(.70,.82,z),.035,'mahogany',n=8)
    for y in (-.80,.80): box((0,y,1.34),(1.45,.035,1.10),'velvet_burgundy',.015)
    box((0,-.25,.58),(1.35,1.38,.20),'velvet_navy',.08)
    finish('canopy_bed','雕花四柱垂幔复古古董床','bedroom','floor',interact='lie')

def antique_curio_cabinet():
    _feet(.82,.42,.10,'mahogany'); box((0,0,1.02),(1.06,.56,1.82),'mahogany',.06)
    box((0,-.30,1.02),(.82,.025,1.55),'water_clear',.015)
    for x,z in ((-.28,.65),(.0,.98),(.28,.72),(-.18,1.32),(.20,1.52)): ball((x,-.34,z),(.15,.12,.15),'gold_antique',n=10,k=6)
    box((0,0,1.97),(1.22,.65,.12),'walnut_dark',.03); ring((0,-.36,1.97),.36,.022,'gold_antique',FRONT,n=24)
    finish('curio_cabinet','弧面玻璃门古董珍宝陈列柜','study','floor')

def antique_floor_globe():
    _feet(.60,.60,.18,'mahogany'); rod((0,0,.20),(0,0,1.04),.045,'gold_antique',n=10); ball((0,0,1.17),(.72,.72,.72),'blue',n=20,k=12)
    for a in (0,pi/2): ring((0,0,1.17),.38,.018,'gold_antique',(a,0,0),n=28)
    box((0,0,.20),(.72,.58,.10),'mahogany',.04)
    finish('floor_globe','红木黄铜滚轮古典地球仪立架','study','floor')

def antique_secretary_desk():
    _feet(.95,.48,.40); box((0,0,.49),(1.26,.64,.20),'mahogany',.04); box((0,.14,.84),(1.12,.38,.58),'walnut_dark',.035)
    box((0,-.23,.84),(1.04,.035,.46),'leather_brown',.018); rod((-.44,-.27,.66),(.44,-.27,.66),.018,'gold_antique',n=7)
    box((0,-.26,1.13),(1.36,.68,.10),'marble_white',.025)
    finish('secretary_desk','复古翻盖式秘书写字立柜','study','floor',support_top_y=1.18)

def antique_oval_coffee_table():
    for x in (-.48,.48):
        rod((x,-.28,0),(x*.72,-.20,.46),.055,'mahogany',.035); rod((x,.28,0),(x*.72,.20,.46),.055,'mahogany',.035)
    lathe((0,0,.50),[(.76,0),(.80,.04),(.79,.10),(.70,.13)],'marble_white',32,aspect=.58); ring((0,0,.51),.74,.022,'gold_antique',n=32)
    finish('oval_coffee_table','弯脚雕花椭圆形古董茶几','living','floor',support_top_y=.63)

def antique_gilt_floor_mirror():
    _feet(.50,.30,.10,'mahogany'); arch((0,0,.12),.82,1.76,.11,'gold_antique',.075); arch((0,-.065,.14),.68,1.58,.025,'water_clear')
    for x in (-.36,.36): _ornament(x,-.08,1.52,'gold_antique')
    finish('gilt_floor_mirror','鎏金边框复古拱形落地穿衣镜','bedroom','floor')

def antique_tufted_ottoman():
    _feet(.82,.48,.10,'mahogany'); box((0,0,.28),(1.34,.72,.38),'velvet_burgundy',.13); box((0,0,.51),(1.28,.66,.12),'velvet_burgundy',.06)
    _tufts(-.42,.42,.45,.56,-.34,'gold_antique'); finish('tufted_ottoman','复古酒红丝绒双人贵妃软凳','living','floor',interact='sit')

def antique_console_table():
    _feet(1.18,.32,.68,'mahogany'); box((0,0,.72),(1.48,.50,.10),'marble_white',.03); ring((0,-.27,.78),.54,.018,'gold_antique',FRONT,n=18)
    curve([(-.57,.16,.18),(-.40,.16,.48),(-.24,.16,.69),(0,.16,.40),(.24,.16,.69),(.40,.16,.48),(.57,.16,.18)],.025,'gold_antique',8)
    finish('console_table','复古大理石台面雕花玄关桌','hall','floor',support_top_y=.79)

def antique_encyclopedia_shelf():
    box((0,0,.86),(1.48,.42,1.72),'mahogany',.04)
    for z in (.30,.72,1.14,1.56): box((0,-.24,z),(1.28,.05,.045),'walnut_dark',.012)
    for x,z,c in ((-.48,.49,'leather_red'),(-.22,.49,'velvet_emerald'),(.08,.49,'leather_brown'),(.38,.49,'velvet_navy'),(-.42,.91,'velvet_navy'),(-.12,.91,'leather_red'),(.22,.91,'leather_brown'),(.48,.91,'velvet_emerald'),(-.40,1.33,'leather_brown'),(-.08,1.33,'velvet_emerald'),(.25,1.33,'leather_red')): box((x,-.29,z),(.18,.12,.30),c,.01)
    finish('encyclopedia_shelf','古典红木多层唱片与百科书架','study','floor')

def antique_wardrobe_armoire():
    _feet(.72,.42,.10,'mahogany'); box((0,0,1.08),(1.36,.62,2.04),'walnut_dark',.055)
    for x in (-.34,.34):
        box((x,-.33,1.10),(.60,.035,1.72),'mahogany',.035); _ornament(x,-.36,1.10,'gold_antique')
    box((0,0,2.14),(1.52,.70,.12),'mahogany',.03); finish('wardrobe_armoire','古董双门实木大衣橱','bedroom','floor')

def antique_steamer_trunk():
    _feet(1.02,.60,.08,'gold_antique'); box((0,0,.35),(1.58,.86,.58),'leather_brown',.09); box((0,0,.70),(1.48,.78,.12),'walnut_dark',.045)
    for x in (-.53,0,.53): box((x,-.45,.38),(.055,.025,.55),'gold_antique',.01)
    for x in (-.67,.67): for_y = None
    rod((-.67,-.46,.40),(.67,-.46,.40),.016,'gold_antique',n=7)
    finish('steamer_trunk','复古铜皮铆钉旅行大皮箱','storage','floor',support_top_y=.76)

def antique_persian_rug():
    box((0,0,.018),(1.92,1.30,.036),'velvet_burgundy',.025)
    for r,m in ((.82,'blue'),(.66,'gold_antique'),(.48,'velvet_emerald'),(.30,'gold_antique')): ring((0,0,.045),r,.025,m,n=18)
    for x in (-.88,-.66,-.44,-.22,0,.22,.44,.66,.88):
        box((x,-.72,.03),(.12,.16,.035),'blue',.01); box((x,.72,.03),(.12,.16,.035),'blue',.01)
    finish('persian_rug','波斯红蓝花纹古典编织地毯','soft','floor')

def antique_marble_fireplace():
    box((0,.08,.82),(1.58,.56,1.64),'marble_white',.05); box((0,-.25,.70),(.92,.08,1.02),'iron_black',.03); arch((0,-.31,.30),.82,.92,.08,'marble_white',.055)
    box((0,-.02,1.67),(1.84,.78,.16),'gold_antique',.035)
    for x in (-.57,-.19,.19,.57): _ornament(x,-.40,1.82,'gold_antique')
    finish('marble_fireplace','雕花大理石古典柴火壁炉','living','floor')

def antique_tassel_floor_lamp():
    lathe((0,0,0),[(.24,0),(.27,.06),(.12,.12),(.10,.62),(.16,.72)],'mahogany'); rod((0,0,.72),(0,0,1.45),.025,'gold_antique',n=8); lathe((0,0,1.48),[(.26,0),(.34,.08),(.40,.22),(.28,.34)],'velvet_burgundy',24); ring((0,0,1.48),.39,.022,'gold_antique',n=26)
    for a in range(0,360,45): rod((.37*cos(a*pi/180),.37*sin(a*pi/180),1.39),(.42*cos(a*pi/180),.42*sin(a*pi/180),1.27),.012,'gold_antique',n=5)
    finish('tassel_floor_lamp','黄铜流苏丝绸罩复古落地灯','living','floor',interact='toggle_light')

def antique_swivel_study_chair():
    cyl((0,0,.10),.32,.10,'mahogany',20); rod((0,0,.15),(0,0,.48),.045,'gold_antique',n=8); _feet(.52,.42,.10,'mahogany'); box((0,0,.60),(.78,.72,.22),'leather_brown',.09); box((0,.24,1.00),(.72,.20,.80),'leather_red',.10); _tufts(-.18,.18,.91,1.10,-.37,'gold_antique'); finish('swivel_study_chair','红木转椅配拉扣皮垫','study','floor',interact='sit')

def antique_umbrella_stand():
    lathe((0,0,0),[(.28,0),(.33,.10),(.26,.54),(.34,.62)],'mahogany'); box((0,0,.68),(.48,.48,.10),'gold_antique',.03)
    for a in range(0,360,60): rod((0,0,.70),(.22*cos(a*pi/180),.22*sin(a*pi/180),1.20),.018,'mahogany',n=6)
    for a in (0.3,2.0,3.7,5.2): rod((0,0,.72),(.25*cos(a),.25*sin(a),1.48),.014,'gold_antique',n=6)
    finish('umbrella_stand','古董雕花伞筒与铜柄拐杖架','hall','floor')

def antique_lectern_stand():
    _feet(.55,.40,.08,'mahogany'); rod((0,0,.08),(0,0,.88),.045,'mahogany',n=8); box((0,-.12,.92),(.72,.46,.10),'walnut_dark',.03); box((0,-.36,.96),(.56,.035,.32),'leather_brown',.018); ring((0,-.39,1.13),.12,.016,'gold_antique',FRONT,n=16); finish('lectern_stand','复古铜柱乐谱与古籍阅览架','study','floor')

def antique_typewriter():
    box((0,0,.18),(.86,.52,.26),'iron_black',.06); box((0,-.30,.34),(.70,.035,.24),'gold_antique',.025); rod((-.30,-.34,.47),(.30,-.34,.47),.016,'iron_black',n=8); box((0,.18,.47),(.62,.10,.05),'marble_white',.012); box((0,.22,.70),(.46,.02,.40),'linen',.008); finish('typewriter','复古黑金机械打字机配纸张','study','tabletop')

def antique_quill_inkwell():
    lathe((0,0,0),[(.15,0),(.18,.05),(.14,.18),(.11,.25)],'water_clear'); ring((0,0,.26),.11,.018,'gold_antique',n=18); rod((.04,0,.20),(.25,.02,.82),.018,'gold_antique',n=7); leaf((.18,.02,.61),(.31,.02,.73),.10,'linen'); box((-.26,0,.04),(.22,.18,.06),'walnut_dark',.02); finish('quill_inkwell','羽毛蘸水笔与玻璃墨水瓶座','study','tabletop')

def antique_desk_globe():
    cyl((0,0,.06),.18,.08,'mahogany',16); rod((0,0,.10),(0,0,.32),.018,'gold_antique',n=7); ball((0,0,.47),(.38,.38,.38),'blue',n=16,k=10); ring((0,0,.47),.20,.012,'gold_antique',(pi/2,0,0),n=20); finish('desk_globe','黄铜底座复古小地球仪','study','tabletop')

def antique_candelabra():
    lathe((0,0,0),[(.16,0),(.20,.04),(.10,.16),(.08,.28)],'gold_antique')
    for x in (-.20,0,.20):
        rod((0,0,.25),(x,0,.43),.014,'gold_antique',n=6); cyl((x,0,.48),.045,.12,'washi_glow',12); ball((x,0,.56),(.07,.07,.07),'glow',n=8,k=5)
    finish('candelabra','古典黄铜三支烛台','study','tabletop')

def antique_brass_hourglass():
    cyl((0,0,.05),.20,.08,'gold_antique',16); cyl((0,0,.70),.20,.08,'gold_antique',16); rod((-.15,0,.10),(-.08,0,.65),.016,'gold_antique',n=6); rod((.15,0,.10),(.08,0,.65),.016,'gold_antique',n=6); lathe((0,0,.36),[(.10,0),(.035,.24),(.10,.48)],'water_clear',16); ball((0,0,.32),(.045,.045,.045),'straw',n=8,k=5); finish('brass_hourglass','黄铜沙漏计时器','study','tabletop')

def antique_candlestick_phone():
    lathe((0,0,0),[(.18,0),(.20,.05),(.10,.12),(.08,.25)],'gold_antique'); rod((0,0,.22),(0,0,.48),.025,'gold_antique',n=7); ball((0,0,.53),(.16,.11,.12),'iron_black'); rod((-.08,0,.52),(.12,0,.52),.02,'gold_antique',n=6); finish('candlestick_phone','复古手摇黄铜座机电话','study','tabletop')

def antique_brass_spyglass():
    rod((-.27,0,.18),(.30,0,.42),.09,'gold_antique',.06,n=12); ring((-.27,0,.18),.10,.025,'iron_black',n=18); ring((.30,0,.42),.07,.02,'water_clear',n=18); box((0,0,.04),(.58,.22,.08),'mahogany',.025); finish('brass_spyglass','古铜单筒天文航海望远镜','study','tabletop')

def antique_balance_scale():
    box((0,0,.05),(.54,.25,.10),'mahogany',.025); rod((0,0,.10),(0,0,.56),.018,'gold_antique',n=7); rod((-.30,0,.54),(.30,0,.54),.014,'gold_antique',n=6)
    for x in (-.30,.30):
        rod((x,0,.54),(x,0,.38),.009,'gold_antique',n=5); lathe((x,0,.32),[(.12,0),(.14,.03),(.08,.07)],'gold_antique',16)
    finish('balance_scale','天平式黄铜复古药剂天平秤','study','tabletop')

def antique_wax_seal_kit():
    box((0,0,.08),(.62,.40,.16),'mahogany',.04); box((0,-.22,.18),(.45,.035,.20),'velvet_burgundy',.018); cyl((-.18,-.25,.18),.055,.08,'gold_antique',10,FRONT); rod((.12,-.25,.18),(.32,-.25,.39),.012,'mahogany',n=6); ring((.32,-.25,.40),.06,.012,'gold_antique',FRONT,n=14); finish('wax_seal_kit','放大镜与封蜡印章礼盒','study','tabletop')

def antique_leather_tomes():
    for i,(x,z,c) in enumerate(((-.22,.10,'leather_red'),(.02,.18,'leather_brown'),(.25,.28,'velvet_navy'))):
        box((x,0,z),(.38,.46,.18),c,.025,(-.05*i,0,.08*i)); box((x,-.24,z),(.28,.02,.14),'gold_antique',.008)
    finish('leather_tomes','皮革精装烫金古籍三册叠','study','tabletop')

def antique_brass_compass():
    cyl((0,0,.08),.23,.12,'gold_antique',24); cyl((0,-.07,.15),.18,.025,'water_clear',24,FRONT); rod((-.14,-.10,.15),(.14,-.10,.15),.008,'iron_black',n=6); rod((0,-.10,.01),(0,-.10,.28),.008,'iron_black',n=6); ring((0,-.11,.15),.18,.014,'gold_antique',FRONT,n=22); finish('brass_compass','复古铜盒机械航海罗盘','study','tabletop')

def antique_jewelry_chest():
    box((0,0,.16),(.58,.42,.30),'mahogany',.04); box((0,-.22,.35),(.48,.025,.18),'velvet_burgundy',.015); ring((0,-.24,.35),.10,.016,'gold_antique',FRONT,n=16); box((0,0,.36),(.62,.46,.10),'gold_antique',.04); finish('jewelry_chest','古董雕花珠宝首饰音乐盒','study','tabletop')

def antique_mantel_clock():
    box((0,0,.14),(.70,.30,.20),'mahogany',.035); lathe((0,0,.46),[(.24,0),(.28,.05),(.23,.16)],'gold_antique',24); cyl((0,-.25,.46),.18,.03,'marble_white',20,FRONT); ring((0,-.28,.46),.18,.018,'gold_antique',FRONT,n=20)
    for a in range(12): rod((0,-.31,.46),(.13*cos(a*tau/12),-.31,.46+.13*sin(a*tau/12)),.006,'iron_black',n=5)
    finish('mantel_clock','复古机械铜齿轮座钟','study','tabletop')

def antique_decanter_set():
    lathe((-.18,0,0),[(.15,0),(.18,.08),(.12,.25),(.09,.40)],'water_clear',18); cyl((-.18,0,.45),.055,.10,'gold_antique',10)
    for x in (.12,.32): lathe((x,0,0),[(.08,0),(.10,.04),(.07,.18)],'water_clear',14); ring((x,0,.18),.075,.012,'gold_antique',n=14)
    finish('decanter_set','琥珀玻璃威士忌醒酒器与双杯','study','tabletop')

def antique_banker_lamp():
    box((0,0,.05),(.48,.30,.10),'mahogany',.025); rod((0,0,.10),(0,0,.52),.018,'gold_antique',n=7); lathe((0,0,.56),[(.22,0),(.29,.08),(.22,.18),(.12,.25)],'green',20); ring((0,0,.55),.22,.018,'gold_antique',n=20); cyl((0,0,.55),.08,.03,'washi_glow',12); finish('banker_lamp','绿玻璃经典黄铜银行家台灯','study','tabletop',interact='toggle_light')

def antique_ship_in_bottle():
    lathe((0,0,.25),[(.24,0),(.28,.10),(.25,.32),(.12,.44)],'water_clear',20); rod((-.14,0,.26),(.14,0,.26),.012,'mahogany',n=6)
    for x in (-.10,.10): rod((x,0,.26),(x,0,.52),.008,'mahogany',n=5)
    rod((-.18,0,.43),(.18,0,.43),.008,'linen',n=5); finish('ship_in_bottle','复古手工木船模型瓶','study','tabletop')

def antique_chess_set():
    box((0,0,.05),(.72,.62,.10),'mahogany',.025)
    for i in range(-3,4):
        box((i*.09,0,.11),(.012,.58,.012),'gold_antique',.002); box((0,i*.09,.12),(.58,.012,.012),'gold_antique',.002)
    for x in (-.24,-.08,.08,.24):
        lathe((x,-.16,.16),[(.035,0),(.05,.04),(.025,.12)],'gold_antique',10); lathe((x,.16,.16),[(.035,0),(.05,.04),(.025,.12)],'iron_black',10)
    finish('chess_set','红木雕花国际象棋棋盘','study','tabletop')

def antique_brass_fan():
    cyl((0,0,.08),.18,.10,'mahogany',16); rod((0,0,.12),(0,0,.42),.025,'gold_antique',n=7); ring((0,-.04,.58),.34,.025,'gold_antique',FRONT,n=24)
    for a in range(0,360,60): shape((0,-.08,.58),[(0,0),(.26,.04),(.18,.10),(.06,.02)],.025,'gold_antique',(0,pi/2,a*pi/180))
    finish('brass_fan','古铜花纹台式复古电风扇','study','tabletop',interact='toggle_fan')

def antique_oil_painting():
    box((0,0,0),(1.20,.10,.86),'gold_antique',.04); box((0,-.07,0),(1.00,.025,.66),'velvet_emerald',.01); curve([(-.43,-.10,-.20),(-.18,-.10,.18),(.05,-.10,-.05),(.38,-.10,.23)],.025,'gold_antique',7); finish('oil_painting','鎏金雕花复古油画风景框','decor','wall')

def antique_vintage_map():
    box((0,0,0),(1.26,.08,.78),'mahogany',.025); box((0,-.06,0),(1.08,.02,.61),'linen',.008)
    for x,z in ((-.30,.10),(.18,.22),(.38,-.15)): ring((x,-.08,z),.12,.009,'gold_antique',FRONT,n=14)
    finish('vintage_map','古典羊皮卷复古航海世界地图','decor','wall')

def antique_cuckoo_clock():
    arch((0,0,.06),.62,.88,.12,'walnut_dark',.06); cyl((0,-.08,-.18),.18,.035,'marble_white',18,FRONT); ring((0,-.11,-.18),.18,.015,'gold_antique',FRONT,n=18); rod((0,-.14,-.18),(.10,-.14,-.10),.008,'iron_black',n=5); rod((0,-.14,-.18),(0,-.14,-.28),.008,'iron_black',n=5)
    for x in (-.22,.22): rod((x,0,-.46),(x,0,-.68),.012,'gold_antique',n=5)
    ball((-.22,-.02,-.72),(.10,.10,.10),'gold_antique',n=8,k=5); ball((.22,-.02,-.72),(.10,.10,.10),'gold_antique',n=8,k=5); finish('cuckoo_clock','木雕布谷鸟复古摆锤挂钟','decor','wall')

def antique_oval_wall_mirror():
    ring((0,0,0),.46,.07,'gold_antique',FRONT,n=28); cyl((0,-.05,0),.39,.025,'water_clear',24,FRONT)
    for a in range(0,360,45): _ornament(.46*cos(a*pi/180),-.08,.46*sin(a*pi/180),'gold_antique')
    finish('oval_wall_mirror','椭圆鎏金巴洛克挂墙梳妆镜','decor','wall')

def antique_key_plaque():
    box((0,0,0),(.68,.10,.48),'walnut_dark',.035,FRONT)
    for x,z,a in ((-.16,.08,.3),(.16,.08,-.3),(0,-.12,0)):
        rod((x,-.08,z),(x+.12*cos(a),-.08,z+.28),.015,'gold_antique',n=6); ring((x+.12*cos(a),-.08,z+.28),.07,.012,'gold_antique',FRONT,n=14)
    finish('key_plaque','交叉复古黄铜钥匙装饰木牌','decor','wall')

def antique_candle_sconce():
    box((0,.02,0),(.18,.16,.46),'mahogany',.025,FRONT)
    for x in (-.20,.20):
        curve([(0,-.08,.10),(x*.6,-.12,.18),(x,-.12,.34)],.018,'gold_antique',7); cyl((x,-.13,.39),.045,.15,'washi_glow',10); ball((x,-.13,.49),(.06,.06,.06),'glow',n=8,k=5)
    finish('candle_sconce','复古黄铜双臂烛台壁灯','light','wall',interact='toggle_light')

def antique_corbel_shelf():
    box((0,0,0),(1.08,.42,.10),'mahogany',.025,FRONT)
    for x in (-.38,.38): curve([(x,.03,-.04),(x*.8,-.12,.28),(x*.55,-.15,.40)],.035,'gold_antique',7)
    box((0,-.22,.13),(1.0,.35,.08),'marble_white',.02,FRONT); _ornament(0,-.25,.20,'gold_antique'); finish('corbel_shelf','古典红木雕花悬挑小壁架','decor','wall')

def antique_brass_chandelier():
    rod((0,0,1.02),(0,0,.28),.025,'gold_antique',n=8); ring((0,0,.25),.24,.025,'gold_antique',n=20)
    for a in range(0,360,60):
        rod((0,0,.25),(.42*cos(a*pi/180),.42*sin(a*pi/180),.05),.018,'gold_antique',n=6); cyl((.42*cos(a*pi/180),.42*sin(a*pi/180),.02),.06,.16,'washi_glow',10)
    finish('brass_chandelier','黄铜多臂古典烛台大吊灯','light','ceiling',interact='toggle_light')

def antique_amber_lantern():
    rod((0,0,1.0),(0,0,.28),.022,'gold_antique',n=8); lathe((0,0,.20),[(.28,0),(.36,.10),(.31,.36),(.20,.52)],'water_clear',20); ring((0,0,.18),.29,.022,'gold_antique',n=24); ring((0,0,.69),.20,.022,'gold_antique',n=20); cyl((0,0,.40),.07,.15,'mosaic_amber',12); finish('amber_lantern','琥珀雕花玻璃复古圆灯笼吊灯','light','ceiling',interact='toggle_light')

def antique_vintage_ceiling_fan():
    rod((0,0,1.0),(0,0,.42),.025,'mahogany',n=8); cyl((0,0,.35),.10,.10,'gold_antique',16); ring((0,0,.34),.42,.025,'gold_antique',n=24)
    for a in range(0,360,90): shape((0,0,.33),[(0,0),(.48,.05),(.34,.15),(.08,.12)],.04,'mahogany',(0,0,a*pi/180))
    cyl((0,0,.15),.16,.08,'gold_antique',16); cyl((0,0,.10),.11,.05,'washi_glow',12); finish('vintage_ceiling_fan','复古红木四叶黄铜吊扇灯','light','ceiling',interact='toggle_fan')

def build():
    antique_writing_desk(); antique_chesterfield_sofa(); antique_wingback_chair(); antique_grandfather_clock(); antique_library_bookcase(); antique_canopy_bed(); antique_curio_cabinet(); antique_floor_globe(); antique_secretary_desk(); antique_oval_coffee_table(); antique_gilt_floor_mirror(); antique_tufted_ottoman(); antique_console_table(); antique_encyclopedia_shelf(); antique_wardrobe_armoire(); antique_steamer_trunk(); antique_persian_rug(); antique_marble_fireplace(); antique_tassel_floor_lamp(); antique_swivel_study_chair(); antique_umbrella_stand(); antique_lectern_stand()
    antique_typewriter(); antique_quill_inkwell(); antique_desk_globe(); antique_candelabra(); antique_brass_hourglass(); antique_candlestick_phone(); antique_brass_spyglass(); antique_balance_scale(); antique_wax_seal_kit(); antique_leather_tomes(); antique_brass_compass(); antique_jewelry_chest(); antique_mantel_clock(); antique_decanter_set(); antique_banker_lamp(); antique_ship_in_bottle(); antique_chess_set(); antique_brass_fan()
    antique_oil_painting(); antique_vintage_map(); antique_cuckoo_clock(); antique_oval_wall_mirror(); antique_key_plaque(); antique_candle_sconce(); antique_corbel_shelf(); antique_brass_chandelier(); antique_amber_lantern(); antique_vintage_ceiling_fan()
