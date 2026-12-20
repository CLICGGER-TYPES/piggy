"""Imperial teahouse · hand-sculpted Chinese classical tea-house furnishings."""
from math import sin, cos, pi, tau
from kit import *

SERIES_LABEL = '中式古典雅韵茶楼'
FRONT = (pi/2, 0, 0)

# Small construction details are shared as craft tools. Each catalog item below
# has its own explicit sculpt function and its own silhouette.
def _legs(w, d, h, m='mahogany', r=.045):
    for sx in (-1, 1):
        for sy in (-1, 1):
            rod((sx*w*.39, sy*d*.39, 0), (sx*w*.5, sy*d*.5, h), r, m, n=7)

def _rim(w, d, z, m='gold_antique'):
    box((0, -d/2, z), (w, .028, .035), m, .008)
    box((0, d/2, z), (w, .028, .035), m, .008)
    box((-w/2, 0, z), (.028, d, .035), m, .008)
    box((w/2, 0, z), (.028, d, .035), m, .008)

def _cloud(x, y, z, scale=.16, m='lacquer_red'):
    curve([(x-scale*1.7,y,z),(x-scale*.7,y-.018,z+scale*.45),(x,y,z),
           (x+scale*.7,y-.018,z+scale*.45),(x+scale*1.7,y,z)], scale*.16, m, 6)

def _petals(cx, cy, z, r, m='porcelain_blue'):
    for i in range(6):
        a=i*tau/6
        ball((cx+r*cos(a),cy+r*sin(a),z), (r*.58,r*.32,.06), m, (0,0,a), n=8, k=5)

def _scroll_frame(w, h, z, m='mahogany'):
    box((0,0,z), (w,.08,h), m, .018)
    box((0,-.055,z), (w*.86,.022,h*.82), 'washi_glow', .009)
    rod((-w*.48,-.07,z+h*.47),(w*.48,-.07,z+h*.47),.026,'gold_antique',n=8)
    rod((-w*.48,-.07,z-h*.47),(w*.48,-.07,z-h*.47),.026,'gold_antique',n=8)

def imperial_dining_table():
    _legs(1.55, .88, .56, 'mahogany', .06)
    box((0,0,.59),(1.82,1.12,.12),'walnut_dark',.045)
    cyl((0,0,.67),.49,.055,'lacquer_red',32)
    ring((0,0,.702),.46,.025,'gold_antique',n=28)
    box((0,0,.73),(1.76,1.06,.075),'mahogany',.04)
    for a in range(0,360,45):
        t=a*pi/180
        rod((.18*cos(t),.18*sin(t),.77),(.66*cos(t),.39*sin(t),.77),.012,'gold_antique',n=6)
    finish('imperial_dining_table','红木带转盘中式团圆大餐桌','dining','floor',price=4200,support_top_y=.77)

def imperial_horseshoe_chair():
    _legs(.54,.52,.44,'mahogany',.035)
    box((0,0,.47),(.62,.6,.09),'lacquer_red',.035)
    box((0,-.02,.56),(.48,.43,.13),'velvet_burgundy',.055)
    curve([(-.31,0,.56),(-.34,0,.93),(-.2,0,1.18),(0,0,1.27),(.2,0,1.18),(.34,0,.93),(.31,0,.56)],.043,'walnut_dark',8)
    for x in (-.22,0,.22): rod((x,0,.82),(x*.75,0,1.12),.018,'gold_antique',n=6)
    finish('imperial_horseshoe_chair','明式圈椅配朱红丝绸坐垫','seating','floor',price=1680,interact='sit')

def imperial_luohan_daybed():
    _legs(1.4,.7,.25,'mahogany',.05)
    box((0,0,.34),(1.7,.88,.17),'walnut_dark',.05)
    box((0,.35,.65),(1.72,.11,.72),'mahogany',.035)
    box((0,-.08,.51),(1.48,.68,.23),'velvet_emerald',.11)
    box((-.52,-.32,.74),(.42,.23,.3),'velvet_burgundy',.07)
    box((.52,-.32,.74),(.42,.23,.3),'velvet_burgundy',.07)
    for x in (-.65,.65): rod((x,.37,.4),(x,.37,.95),.026,'gold_antique',n=7)
    for x in (-.58,0,.58): _cloud(x,.285,.92,.13,'lacquer_red')
    finish('imperial_luohan_daybed','雕花红木罗汉榻配茶几抱枕','seating','floor',price=3900,interact='sit')

def imperial_canopy_bed():
    _legs(1.25,1.72,.3,'mahogany',.06)
    box((0,0,.37),(1.55,2.02,.18),'walnut_dark',.05)
    box((0,.77,1.1),(1.63,.12,1.52),'lacquer_red',.035)
    for x in (-.68,.68):
        rod((x,.77,.42),(x,.77,1.78),.04,'mahogany',n=8)
        ball((x,.77,1.83),(.15,.15,.15),'gold_antique',n=10,k=6)
    box((0,.77,1.8),(1.48,.1,.1),'gold_antique',.02)
    box((0,-.18,.55),(1.42,1.52,.18),'velvet_burgundy',.08)
    box((0,.34,.77),(1.35,.3,.23),'velvet_emerald',.08)
    finish('imperial_canopy_bed','朱漆描金拔步架子古风床','bedroom','floor',price=5200,interact='lie')

def imperial_curio_shelf():
    box((0,0,.06),(1.62,.42,.12),'mahogany',.025)
    for x in (-.73,.73): box((x,0,.92),(.09,.38,1.78),'walnut_dark',.018)
    for z in (.27,.68,1.08,1.48,1.77):
        box((0,0,z),(1.48,.38,.065),'mahogany',.014)
    for x,z in ((-.38,.47),(.37,.86),(-.34,1.27),(.42,1.63)):
        cyl((x,-.22,z),.11,.08,'porcelain_blue',18,FRONT)
        ball((x,-.22,z+.1),(.16,.16,.18),'enamel_white',n=10,k=6)
    for x in (-.72,.72): _cloud(x,-.22,1.72,.16,'gold_antique')
    finish('imperial_curio_shelf','错落格红木多宝阁博古架','storage','floor',price=3480)

def imperial_lattice_screen():
    for x in (-.58,0,.58):
        box((x,0,.83),(.11,.16,1.66),'mahogany',.018)
    for x in (-.58,0,.58):
        box((x,0,1.64),(.59,.16,.1),'lacquer_red',.018)
        box((x,0,.08),(.59,.16,.1),'lacquer_red',.018)
        for i in range(-2,3): rod((x-.22,.0,.25+i*.26),(x+.22,.0,.51+i*.26),.012,'gold_antique',n=5)
    finish('imperial_lattice_screen','镂空万字纹红木三折屏风','room','floor',price=2800)

def imperial_lacquer_chest():
    _legs(.9,.52,.12,'mahogany',.035)
    box((0,0,.52),(1.1,.68,.75),'lacquer_red',.055)
    box((0,-.35,.53),(1.0,.026,.54),'gold_antique',.009)
    for x in (-.28,.28):
        ring((x,-.38,.54),.095,.018,'gold_antique',FRONT,n=16,k=6)
        cyl((x,-.405,.54),.025,.028,'walnut_dark',10,FRONT)
    box((0,0,.93),(1.16,.73,.1),'mahogany',.04)
    _cloud(0,-.38,.74,.15,'gold_antique')
    finish('imperial_lacquer_chest','朱漆圆环拉手双门古董柜','storage','floor',price=3000,support_top_y=1.0)

def imperial_altar_console():
    _legs(1.25,.42,.62,'mahogany',.05)
    box((0,0,.66),(1.6,.62,.12),'walnut_dark',.035)
    box((0,0,.74),(1.48,.54,.07),'lacquer_red',.025)
    for x in (-.62,.62): _cloud(x,-.3,.8,.16,'gold_antique')
    box((0,.16,.35),(1.18,.09,.45),'mahogany',.02)
    cyl((0,-.35,.86),.08,.06,'gold_antique',16,FRONT)
    finish('imperial_altar_console','红木长条翘头雕花供案桌','dining','floor',price=2700,support_top_y=.81)

def imperial_low_tea_table():
    _legs(.76,.48,.28,'mahogany',.04)
    box((0,0,.34),(1.05,.7,.1),'walnut_dark',.03)
    box((0,0,.4),(.9,.56,.055),'lacquer_red',.02)
    for x in (-.35,.35):
        for y in (-.2,.2): rod((x,y,.42),(x*.65,y*.65,.42),.014,'gold_antique',n=5)
    ring((0,0,.44),.27,.015,'gold_antique',n=20)
    finish('imperial_low_tea_table','明式回纹方脚低矮茶道几','dining','floor',price=1300,support_top_y=.47)

def imperial_porcelain_stool():
    lathe((0,0,0),[(.27,0),(.3,.06),(.32,.12),(.29,.48),(.24,.55)],'enamel_white',16)
    ring((0,0,.16),.29,.018,'porcelain_blue',n=16)
    ring((0,0,.39),.3,.016,'porcelain_blue',n=16)
    for z in (.18,.35):
        for a in range(0,360,45):
            t=a*pi/180; _cloud(.28*cos(t),.28*sin(t),z,.055,'porcelain_blue')
    finish('imperial_porcelain_stool','青花瓷鼓形陶瓷圆坐墩','seating','floor',price=980,interact='sit')

def imperial_vase_pedestal():
    _legs(.44,.4,.42,'mahogany',.035)
    box((0,0,.47),(.62,.56,.1),'walnut_dark',.03)
    lathe((0,0,.52),[(.23,0),(.28,.08),(.24,.16),(.16,.2)],'mahogany',20)
    lathe((0,0,.72),[(.13,0),(.2,.08),(.15,.23),(.11,.4),(.16,.49)],'porcelain_blue',20)
    ring((0,0,1.21),.15,.022,'gold_antique',n=16)
    for z in (.82,.98,1.1): _cloud(0,-.15,z,.07,'blue')
    finish('imperial_vase_pedestal','红木雕花落地大花架配青花瓶','decor','floor',price=2200)

def imperial_moon_gate_arch():
    box((0,0,.07),(1.35,.2,.14),'mahogany',.02)
    arch((0,0,.1),1.25,1.72,.18,'mahogany',.27)
    ring((0,-.11,1.25),.42,.025,'gold_antique',FRONT,n=24)
    _cloud(0,-.12,1.26,.15,'lacquer_red')
    for x in (-.4,.4): rod((x,-.1,.18),(x,-.1,1.33),.018,'walnut_dark',n=6)
    finish('imperial_moon_gate_arch','实木月洞门中式隔断花窗架','room','floor',price=2500)

def imperial_guzheng_stand():
    _legs(1.0,.38,.35,'mahogany',.04)
    box((0,0,.4),(1.25,.48,.09),'walnut_dark',.03)
    box((0,0,.52),(1.05,.34,.1),'mahogany',.025,(0,.12,0))
    for x in (-.4,-.2,0,.2,.4): rod((x,-.21,.58),(x,-.21,.82),.009,'gold_antique',n=5)
    curve([(-.58,0,.61),(-.38,0,.83),(0,0,.9),(.38,0,.83),(.58,0,.61)],.032,'mahogany',7)
    finish('imperial_guzheng_stand','传统古筝与雕花红木琴架','music','floor',price=2400)

def imperial_palace_floor_lamp():
    lathe((0,0,0),[(.22,0),(.28,.06),(.15,.12),(.08,.75)],'mahogany',18)
    ring((0,0,.72),.09,.018,'gold_antique',n=16)
    lathe((0,0,1.03),[(.29,0),(.38,.08),(.34,.31),(.28,.43)],'washi_glow',20,pleats=.16)
    ring((0,0,1.03),.38,.025,'lacquer_red',n=24)
    for a in range(0,360,60):
        t=a*pi/180; rod((.31*cos(t),.31*sin(t),.97),(.31*cos(t),.31*sin(t),1.33),.012,'gold_antique',n=5)
    finish('imperial_palace_floor_lamp','红木翘角落地六角宫灯','lighting','floor',price=1900,interact='toggle_light')

def imperial_calligraphy_desk():
    _legs(1.25,.6,.58,'mahogany',.05)
    box((0,0,.64),(1.65,.82,.13),'walnut_dark',.045)
    box((0,-.28,.73),(1.47,.18,.06),'lacquer_red',.02)
    box((-.55,.08,.78),(.38,.3,.05),'stone_moss',.015)
    cyl((-.52,-.08,.84),.06,.17,'walnut_dark',12)
    for x in (-.2,-.08,.04): rod((x,-.14,.8),(x+.03,-.14,1.02),.009,'mahogany',n=5)
    finish('imperial_calligraphy_desk','中式书画长条红木大画案','study','floor',price=3000,support_top_y=.79)

def imperial_cloud_rug():
    cyl((0,0,.012),.98,.024,'velvet_burgundy',48)
    ring((0,0,.03),.9,.018,'gold_antique',n=32)
    ring((0,0,.035),.7,.012,'lacquer_red',n=32)
    for a in range(0,360,45):
        t=a*pi/180; _cloud(.52*cos(t),.36*sin(t),.052,.17,'gold_antique')
    finish('imperial_cloud_rug','祥云纹朱红描金椭圆地毯','soft','floor',price=760)

def imperial_birdcage_stand():
    _legs(.34,.34,.68,'mahogany',.03)
    ring((0,0,.71),.25,.022,'gold_antique',n=20)
    ring((0,0,1.36),.28,.022,'gold_antique',n=20)
    for a in range(0,360,30):
        t=a*pi/180; rod((.25*cos(t),.25*sin(t),.72),(.28*cos(t),.28*sin(t),1.35),.009,'copper',n=5)
    cyl((0,0,1.4),.08,.06,'lacquer_red',16)
    rod((0,0,1.43),(0,0,1.72),.018,'copper',n=6)
    box((0,0,.08),(.56,.56,.08),'walnut_dark',.025)
    finish('imperial_birdcage_stand','实木鸟笼与落地雕花铜钩架','decor','floor',price=1800)

def imperial_official_chair():
    _legs(.56,.52,.45,'mahogany',.04)
    box((0,0,.49),(.64,.62,.1),'walnut_dark',.03)
    box((0,-.02,.58),(.5,.45,.13),'velvet_emerald',.05)
    for x in (-.27,.27):
        rod((x,.12,.51),(x,.12,1.26),.04,'mahogany',n=7)
        ball((x,.12,1.3),(.12,.12,.14),'gold_antique',n=8,k=5)
    box((0,.12,1.1),(.62,.11,.1),'mahogany',.02)
    _cloud(0,.04,1.13,.14,'gold_antique')
    finish('imperial_official_chair','红木雕花官帽太师椅','seating','floor',price=2300,interact='sit')

def imperial_bronze_tripod_urn():
    for a in (0,2*pi/3,4*pi/3):
        t=a; rod((.17*cos(t),.17*sin(t),.24),(.28*cos(t),.28*sin(t),0),.04,'copper',n=7)
    lathe((0,0,.3),[(.23,0),(.34,.08),(.38,.22),(.31,.37),(.22,.43)],'copper',24)
    ring((0,0,.27),.36,.02,'gold_antique',n=24)
    box((-.38,0,.35),(.12,.18,.25),'copper',.03)
    box((.38,0,.35),(.12,.18,.25),'copper',.03)
    ball((0,0,.6),(.12,.12,.12),'lacquer_red',n=10,k=6)
    finish('imperial_bronze_tripod_urn','青铜双耳大鼎式熏香花器','decor','floor',price=2100)

def imperial_garment_rack():
    box((0,0,.06),(1.05,.42,.12),'mahogany',.025)
    rod((-.43,0,.12),(-.43,0,1.42),.035,'walnut_dark',n=7)
    rod((.43,0,.12),(.43,0,1.42),.035,'walnut_dark',n=7)
    rod((-.47,0,1.4),(.47,0,1.4),.04,'mahogany',n=7)
    for x in (-.3,0,.3):
        rod((x,0,1.38),(x,-.12,1.2),.018,'copper',n=6)
        ball((x,-.14,1.18),(.08,.08,.08),'gold_antique',n=8,k=5)
    finish('imperial_garment_rack','中式落地实木衣架（搭衣架）','storage','floor',price=1200)

def imperial_plum_bonsai():
    lathe((0,0,0),[(.3,0),(.34,.08),(.25,.16),(.28,.24)],'clay',20)
    curve([(0,0,.25),(0,0,.52),(.08,0,.76),(.02,0,1.0)],.035,'mahogany',7)
    for x,y,z in ((-.2,0,.68),(.2,0,.82),(-.12,.01,.96),(.16,.01,1.1)):
        ball((x,y,z),(.16,.1,.12),'red',n=8,k=5)
        for j in (-1,1): leaf((x,y,z),(x+j*.18,y,z+.12),.06,'green')
    finish('imperial_plum_bonsai','迎客红梅盆景与紫砂大花盆','decor','floor',price=1150)

def imperial_dimsum_shelf():
    box((0,0,.06),(.9,.5,.12),'bamboo_tan',.02)
    for z in (.32,.66,1.0): box((0,0,z),(.82,.43,.07),'mahogany',.015)
    for x in (-.38,.38): box((x,0,.58),(.07,.42,1.08),'walnut_dark',.014)
    for x,z in ((-.22,.37),(.18,.37),(-.24,.7),(.19,.7),(-.2,1.04),(.2,1.04)):
        cyl((x,-.2,z),.12,.06,'bamboo_tan',16,FRONT)
        ball((x,-.2,z+.05),(.12,.12,.08),'pastry_golden',n=8,k=5)
    finish('imperial_dimsum_shelf','茶楼红木多层点心提盒架','storage','floor',price=1700)

def imperial_gongfu_tea_set():
    box((0,0,.035),(1.05,.66,.07),'walnut_dark',.025)
    for x in (-.38,-.13,.13,.38):
        cyl((x,0,.11),.09,.035,'porcelain_blue',16)
        ring((x,0,.13),.07,.01,'gold_antique',n=16)
    lathe((0,.05,.12),[(.15,0),(.2,.05),(.17,.13),(.1,.2)],'clay',18)
    rod((.15,.05,.23),(.29,.05,.2),.018,'clay',n=6)
    curve([(-.17,.08,.19),(-.27,.12,.28),(-.18,.17,.35)],.018,'clay',7)
    finish('imperial_gongfu_tea_set','紫砂功夫茶壶与六连茶盘','kitchen','tabletop',price=880)

def imperial_dimsum_steamers():
    for z,r in ((.07,.28),(.24,.25),(.41,.22)):
        cyl((0,0,z),r,.13,'bamboo_tan',18)
        ring((0,0,z+.06),r-.01,.018,'mahogany',n=18)
    for x,y in ((-.09,-.04),(.08,-.02),(.0,.1)):
        ball((x,y,.51),(.12,.08,.07),'pastry_golden',n=8,k=5)
    box((0,0,.54),(.44,.44,.03),'bamboo_tan',.01)
    finish('imperial_dimsum_steamers','三层竹蒸笼小笼包与虾饺','kitchen','tabletop',price=650)

def imperial_blue_white_vase():
    lathe((0,0,0),[(.18,0),(.25,.06),(.2,.17),(.14,.34),(.18,.45),(.09,.53)],'enamel_white',22)
    ring((0,0,.12),.21,.018,'porcelain_blue',n=22)
    ring((0,0,.34),.18,.014,'porcelain_blue',n=22)
    curve([(0,0,.48),(.04,0,.7),(.17,0,.86),(.05,0,1.02)],.014,'mahogany',6)
    for x,z in ((.07,.78),(.14,.9),(-.02,.93)):
        ball((x,-.02,z),(.11,.06,.08),'red',n=8,k=5)
    finish('imperial_blue_white_vase','青花瓷梅瓶插红梅枝','decor','tabletop',price=720)

def imperial_copper_hotpot():
    cyl((0,0,.05),.27,.1,'copper',22)
    lathe((0,0,.16),[(.28,0),(.34,.08),(.31,.18),(.22,.25)],'copper',22)
    ring((0,0,.25),.25,.018,'gold_antique',n=22)
    for a in range(0,360,90):
        t=a*pi/180; ball((.34*cos(t),.34*sin(t),.17),(.1,.1,.1),'copper',n=8,k=5)
    cyl((0,0,.32),.18,.025,'washi_glow',18)
    finish('imperial_copper_hotpot','古铜景泰蓝涮肉大火锅','kitchen','tabletop',price=760)

def imperial_four_treasures():
    box((0,0,.06),(.82,.34,.1),'walnut_dark',.025)
    box((-.2,0,.14),(.2,.27,.12),'stone_moss',.018)
    box((.12,0,.16),(.24,.08,.22),'lacquer_red',.015)
    for x in (.28,.4,.52):
        rod((x,-.08,.12),(x+.05,.02,.52),.012,'mahogany',n=5)
        ball((x+.05,.02,.55),(.06,.06,.06),'gold_antique',n=8,k=5)
    cyl((-.2,.0,.22),.07,.04,'gold_antique',14)
    finish('imperial_four_treasures','传统文房四宝（砚台墨条毛笔）','study','tabletop',price=580)

def imperial_wooden_abacus():
    box((0,0,.15),(.9,.08,.52),'mahogany',.02)
    box((0,0,.15),(.78,.05,.4),'walnut_dark',.012)
    for z in (.02,.13,.24,.35,.46):
        rod((-.34,0,z),(.34,0,z),.014,'gold_antique',n=5)
        for x in (-.22,-.07,.08,.23):
            cyl((x,0,z),.045,.1,'lacquer_red',10,FRONT)
    finish('imperial_wooden_abacus','红木算盘（七珠古典大算盘）','study','tabletop',price=520)

def imperial_xiangqi_board():
    box((0,0,.08),(.88,.82,.1),'walnut_dark',.022)
    for x in (-.32,-.16,0,.16,.32): rod((x,-.34,.14),(x,.34,.14),.008,'gold_antique',n=5)
    for y in (-.24,-.08,.08,.24): rod((-.4,y,.14),(.4,y,.14),.008,'gold_antique',n=5)
    for x,y,m in ((-.24,-.16,'lacquer_red'),(.24,.16,'mahogany'),(0,0,'gold_antique'),(.32,-.16,'lacquer_red')):
        cyl((x,y,.2),.055,.035,m,12)
    finish('imperial_xiangqi_board','中国象棋红木棋盘与棋子','study','tabletop',price=640)

def imperial_jade_cabbage():
    box((0,0,.05),(.55,.38,.1),'mahogany',.025)
    for i in range(5):
        a=(i-2)*.22
        leaf((a,0,.12),(a*.65,0,.55),.18,'velvet_emerald')
    ball((-.12,-.02,.31),(.16,.12,.25),'moss_glow',n=10,k=6)
    ball((.12,-.02,.31),(.16,.12,.25),'moss_glow',n=10,k=6)
    finish('imperial_jade_cabbage','翡翠玉白菜摆件与红木底座','decor','tabletop',price=980)

def imperial_candy_box():
    cyl((0,0,.08),.32,.16,'lacquer_red',8)
    ring((0,0,.16),.31,.018,'gold_antique',n=8)
    cyl((0,0,.19),.27,.04,'gold_antique',8)
    for a in range(0,360,45):
        t=a*pi/180; ball((.2*cos(t),.2*sin(t),.25),(.08,.08,.07),'pastry_golden',n=8,k=5)
    finish('imperial_candy_box','朱红八角描金干果糖盒','decor','tabletop',price=460)

def imperial_lion_dance_mini():
    ball((0,0,.25),(.58,.46,.4),'lacquer_red',n=12,k=7)
    ball((0,-.24,.35),(.4,.18,.33),'gold_antique',n=12,k=7)
    for x in (-.16,.16):
        ball((x,-.35,.48),(.12,.08,.12),'enamel_white',n=8,k=5)
        ball((x,-.39,.49),(.05,.04,.05),'dark',n=8,k=5)
    for x in (-.2,.2): ball((x,.08,.03),(.16,.18,.08),'velvet_burgundy',n=8,k=5)
    _cloud(0,-.36,.24,.12,'gold_antique')
    finish('imperial_lion_dance_mini','舞狮小狮头可爱手办摆件','decor','tabletop',price=620)

def imperial_gaiwan_tea():
    lathe((-.18,0,.06),[(.15,0),(.2,.04),(.18,.1)],'enamel_white',18)
    cyl((-.18,0,.14),.18,.025,'porcelain_blue',18)
    cyl((-.18,0,.18),.13,.035,'enamel_white',18)
    lathe((.2,0,.06),[(.12,0),(.17,.05),(.14,.16)],'enamel_white',18)
    ring((.2,0,.2),.15,.014,'porcelain_blue',n=18)
    rod((.32,0,.16),(.42,0,.21),.012,'enamel_white',n=5)
    finish('imperial_gaiwan_tea','景德镇盖碗茶与公道杯','kitchen','tabletop',price=520)

def imperial_bronze_censer():
    lathe((0,0,.06),[(.16,0),(.22,.07),(.2,.2),(.14,.28)],'copper',20)
    for x in (-.23,.23):
        ball((x,0,.19),(.12,.1,.16),'copper',n=9,k=6)
    ring((0,0,.29),.16,.018,'gold_antique',n=20)
    ball((0,0,.37),(.1,.1,.1),'lacquer_red',n=9,k=6)
    finish('imperial_bronze_censer','古铜双耳瑞兽盘香炉','decor','tabletop',price=560)

def imperial_mooncake_plate():
    cyl((0,0,.04),.34,.07,'mahogany',24)
    ring((0,0,.08),.31,.018,'gold_antique',n=24)
    for x,y in ((-.16,0),(0,0),(.16,0),(0,.14)):
        cyl((x,y,.12),.09,.045,'pastry_golden',16)
        _cloud(x,y-.05,.145,.045,'lacquer_red')
    finish('imperial_mooncake_plate','红木小托盘盛装中秋月饼盘','kitchen','tabletop',price=490)

def imperial_gourd_vase():
    lathe((0,0,.05),[(.2,0),(.24,.08),(.16,.22),(.23,.3),(.2,.45),(.1,.53)],'clay',20)
    ring((0,0,.3),.19,.018,'gold_antique',n=20)
    ring((0,0,.47),.12,.014,'porcelain_blue',n=20)
    _cloud(0,-.18,.32,.09,'gold_antique')
    finish('imperial_gourd_vase','彩绘陶瓷大福葫芦摆件','decor','tabletop',price=530)

def imperial_tanghulu_plate():
    cyl((0,0,.035),.3,.06,'enamel_white',22)
    ring((0,0,.07),.27,.014,'porcelain_blue',n=22)
    rod((-.1,0,.1),(-.1,0,.48),.012,'bamboo_tan',n=5)
    rod((.08,0,.1),(.08,0,.43),.012,'bamboo_tan',n=5)
    for x,z in ((-.1,.22),(-.1,.34),(.08,.2),(.08,.32)):
        ball((x,-.01,z),(.1,.1,.1),'berry',n=8,k=5)
    finish('imperial_tanghulu_plate','瓷碟糖葫芦与中式茶点盘','kitchen','tabletop',price=430)

def imperial_piggy_tea_pet():
    cyl((0,0,.04),.3,.06,'walnut_dark',20)
    ball((0,0,.25),(.36,.3,.3),'clay',n=12,k=7)
    ball((0,-.17,.28),(.2,.08,.14),'clay',n=10,k=6)
    for x in (-.1,.1): ball((x,-.22,.36),(.04,.03,.04),'dark',n=8,k=5)
    for x in (-.16,.16): ball((x,-.02,.48),(.1,.08,.12),'clay',n=8,k=5)
    cyl((.27,.02,.19),.04,.14,'clay',10)
    lathe((-.25,.07,.08),[(.08,0),(.11,.05),(.08,.13)],'enamel_white',16)
    finish('imperial_piggy_tea_pet','紫砂可爱小猪茶宠与茶杯','decor','tabletop',price=470)

def imperial_mini_bianzhong():
    box((0,0,.05),(.62,.2,.08),'walnut_dark',.02)
    for x in (-.2,0,.2):
        rod((x,0,.08),(x,0,.55),.012,'mahogany',n=5)
        lathe((x,0,.35),[(.1,0),(.12,.05),(.09,.2)],'copper',14)
        ring((x,0,.52),.08,.012,'gold_antique',n=14)
    box((0,0,.58),(.6,.08,.07),'mahogany',.015)
    finish('imperial_mini_bianzhong','仿古青铜编钟迷你桌摆','decor','tabletop',price=680)

def imperial_round_silk_fan():
    box((0,0,.06),(.5,.24,.08),'mahogany',.02)
    for a in (-.45,0,.45): rod((0,0,.12),(a,.02,.58),.012,'mahogany',n=5)
    ball((0,-.01,.45),(.62,.05,.45),'washi_glow',n=16,k=8)
    for a in (-.35,0,.35): _cloud(a,-.05,.46,.08,'lacquer_red')
    finish('imperial_round_silk_fan','绢丝彩绘团扇与红木展架','decor','tabletop',price=520)

def imperial_landscape_scroll():
    _scroll_frame(1.05,1.35,.76,'mahogany')
    for i in range(5):
        curve([(-.37+i*.18,-.08,.35),(-.18+i*.16,-.08,.65),(.02+i*.12,-.08,.48),(.25+i*.1,-.08,1.16)],.018,'moss_glow',6)
    _cloud(0,-.1,1.22,.13,'gold_antique')
    finish('imperial_landscape_scroll','中式青绿山水长轴挂画','wallart','wall',price=1200)

def imperial_chinese_knot():
    box((0,0,.04),(.13,.05,.13),'mahogany',.015)
    for y,z in ((0,.55),(.0,.76),(.0,.97)):
        ring((0,y,z),.16,.035,'lacquer_red',FRONT,n=20,k=8)
    for x in (-.1,-.03,.04,.11):
        rod((x,-.03,.18),(x,-.03,.02),.012,'gold_antique',n=5)
    ring((0,-.03,1.16),.11,.024,'gold_antique',FRONT,n=18)
    finish('imperial_chinese_knot','朱红大中国结流苏吉祥壁挂','wallart','wall',price=760)

def imperial_fu_plaque():
    cyl((0,0,.04),.48,.07,'lacquer_red',8,FRONT)
    ring((0,-.045,.04),.4,.022,'gold_antique',FRONT,n=8)
    ring((0,-.05,.04),.32,.012,'mahogany',FRONT,n=16)
    for x in (-.24, .24): rod((x,-.07,-.12),(x,-.07,.2),.012,'gold_antique',n=5)
    shape((0,-.09,.04),[(-.18,.2),(.18,.2),(.13,-.2),(-.13,-.2)],.025,'gold_antique')
    finish('imperial_fu_plaque','实木烫金福字八角挂匾','wallart','wall',price=680)

def imperial_round_wall_shelf():
    ring((0,0,.56),.47,.04,'mahogany',FRONT,n=28)
    box((0,-.04,.56),(.7,.08,.06),'walnut_dark',.015)
    cyl((-.2,-.1,.66),.1,.05,'enamel_white',14,FRONT)
    ball((-.2,-.1,.75),(.12,.12,.16),'porcelain_blue',n=10,k=6)
    cyl((.2,-.1,.66),.08,.05,'copper',14,FRONT)
    _cloud(0,-.1,.43,.12,'gold_antique')
    finish('imperial_round_wall_shelf','镂空红木圆形博古小壁架','storage','wall',price=820)

def imperial_opera_mask_wall():
    shape((0,0,.62),[(-.32,.2),(-.2,.42),(0,.5),(.2,.42),(.32,.2),(.26,-.3),(0,-.48),(-.26,-.3)],.1,'lacquer_red')
    ball((-.1,-.08,.74),(.08,.04,.08),'enamel_white',n=8,k=5)
    ball((.1,-.08,.74),(.08,.04,.08),'enamel_white',n=8,k=5)
    rod((-.18,-.1,.93),(.18,-.1,.93),.018,'gold_antique',n=5)
    _cloud(0,-.11,.47,.12,'gold_antique')
    finish('imperial_opera_mask_wall','京剧脸谱彩绘艺术装饰牌','wallart','wall',price=740)

def imperial_lattice_sconce():
    box((0,0,.62),(.63,.08,.8),'mahogany',.02)
    box((0,-.06,.62),(.48,.03,.62),'washi_glow',.01)
    for a in range(-2,3):
        rod((a*.11,-.09,.32),(a*.11,-.09,.92),.009,'gold_antique',n=5)
    for z in (.34,.9): box((0,-.1,z),(.48,.025,.025),'lacquer_red',.006)
    finish('imperial_lattice_sconce','中式木格六角仿羊皮壁灯','lighting','wall',price=790,interact='toggle_light')

def imperial_fan_calligraphy():
    shape((0,0,.6),[(-.42,-.12),(-.26,.25),(0,.43),(.26,.25),(.42,-.12),(.2,-.33),(-.2,-.33)],.08,'washi_glow')
    for x in (-.28,-.14,0,.14,.28): rod((x,-.06,.32),(x*.8,-.06,.84),.012,'mahogany',n=5)
    for x in (-.15,.15): _cloud(x,-.1,.62,.09,'lacquer_red')
    finish('imperial_fan_calligraphy','折扇形书法题字装饰挂框','wallart','wall',price=680)

def imperial_palace_lantern():
    # Ceiling objects live below the attachment plane, so their baked high Z is 0.
    rod((0,0,0),(0,0,-.42),.025,'copper',n=7)
    ring((0,0,-.46),.28,.025,'gold_antique',n=6)
    lathe((0,0,-.67),[(.3,0),(.42,-.1),(.38,-.38),(.28,-.52)],'washi_glow',18,pleats=.14)
    ring((0,0,-1.2),.28,.022,'lacquer_red',n=20)
    for a in range(0,360,60):
        t=a*pi/180; rod((.3*cos(t),.3*sin(t),-.62),(.3*cos(t),.3*sin(t),-1.18),.01,'gold_antique',n=5)
        rod((.34*cos(t),.34*sin(t),-1.22),(.34*cos(t),.34*sin(t),-1.4),.009,'lacquer_red',n=5)
    finish('imperial_palace_lantern','朱红流苏雕花六角大宫灯吊灯','lighting','ceiling',price=1500,interact='toggle_light')

def imperial_red_silk_lantern():
    rod((0,0,0),(0,0,-.25),.022,'copper',n=6)
    for z,r in ((-.45,.3),(-.88,.25)):
        lathe((0,0,z),[(r*.55,0),(r,-.08),(r*.85,-.32),(r*.58,-.4)],'lacquer_red',16,pleats=.12)
        ring((0,0,z-.4),r*.58,.018,'gold_antique',n=18)
    for x in (-.15,0,.15): rod((x,0,-1.3),(x,0,-1.52),.01,'gold_antique',n=5)
    finish('imperial_red_silk_lantern','喜庆双层红灯笼金穗吊灯','lighting','ceiling',price=1200,interact='toggle_light')

def imperial_porcelain_pendant():
    rod((0,0,0),(0,0,-.34),.024,'copper',n=7)
    ring((0,0,-.42),.3,.025,'copper',n=24)
    lathe((0,0,-.68),[(.18,0),(.34,-.13),(.38,-.36),(.28,-.55)],'enamel_white',20)
    ring((0,0,-.83),.3,.018,'porcelain_blue',n=24)
    for a in range(0,360,45):
        t=a*pi/180; rod((.3*cos(t),.3*sin(t),-.48),(.3*cos(t),.3*sin(t),-.8),.009,'porcelain_blue',n=5)
    finish('imperial_porcelain_pendant','镂空青花瓷与铜环雅韵吊灯','lighting','ceiling',price=1350,interact='toggle_light')

def build():
    # 22 floor pieces
    imperial_dining_table(); imperial_horseshoe_chair(); imperial_luohan_daybed(); imperial_canopy_bed()
    imperial_curio_shelf(); imperial_lattice_screen(); imperial_lacquer_chest(); imperial_altar_console()
    imperial_low_tea_table(); imperial_porcelain_stool(); imperial_vase_pedestal(); imperial_moon_gate_arch()
    imperial_guzheng_stand(); imperial_palace_floor_lamp(); imperial_calligraphy_desk(); imperial_cloud_rug()
    imperial_birdcage_stand(); imperial_official_chair(); imperial_bronze_tripod_urn(); imperial_garment_rack()
    imperial_plum_bonsai(); imperial_dimsum_shelf()
    # 18 tabletop pieces
    imperial_gongfu_tea_set(); imperial_dimsum_steamers(); imperial_blue_white_vase(); imperial_copper_hotpot()
    imperial_four_treasures(); imperial_wooden_abacus(); imperial_xiangqi_board(); imperial_jade_cabbage()
    imperial_candy_box(); imperial_lion_dance_mini(); imperial_gaiwan_tea(); imperial_bronze_censer()
    imperial_mooncake_plate(); imperial_gourd_vase(); imperial_tanghulu_plate(); imperial_piggy_tea_pet()
    imperial_mini_bianzhong(); imperial_round_silk_fan()
    # 7 wall pieces
    imperial_landscape_scroll(); imperial_chinese_knot(); imperial_fu_plaque(); imperial_round_wall_shelf()
    imperial_opera_mask_wall(); imperial_lattice_sconce(); imperial_fan_calligraphy()
    # 3 ceiling pieces
    imperial_palace_lantern(); imperial_red_silk_lantern(); imperial_porcelain_pendant()
