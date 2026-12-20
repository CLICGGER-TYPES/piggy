"""Ranch Farmhouse, hand-built Animal Crossing inspired country furniture."""
from math import pi, sin, cos, tau
from kit import *

SERIES_LABEL = '动森田园乡村牧场'
FRONT = (pi/2, 0, 0)

# Each catalogue entry has its own construction function.  Small recurring
# joinery details are deliberately repeated so every asset reads as a complete
# hand-modelled prop in the contact sheet.
def _legs(w, d, h, material='walnut', r=.045):
    for x in (-1, 1):
        for y in (-1, 1):
            rod((x*w*.42,y*d*.42,0),(x*w*.5,y*d*.5,h),r,material)

def _plank_top(w,d,z,m='oak'):
    box((0,0,z),(w,d,.09),m,.035,seg=3)
    for x in (-.38,-.13,.13,.38):
        if abs(x)<w/2:
            rod((x*w, -d*.46,z+.048),(x*w,d*.46,z+.048),.012,'honey',n=6)

def _cloth_patch(x,y,z,w,d,m):
    box((x,y,z),(w,d,.025),m,.012,seg=2)

def _rimmed_pot(p,z,r,m='iron_black'):
    lathe((p[0],p[1],z),[(r*.78,0),(r,.08),(r*.94,.24),(r*.77,.31)],m,24)
    ring((p[0],p[1],z+.31),r*.79,.025,'copper',n=20)

def table():
    _legs(1.72,.82,.67,'walnut',.065)
    _plank_top(2.02,.98,.72,'enamel_white')
    for x in (-.74,-.24,.26,.76): box((x,0,.77),(.035,.87,.055),'oak',.012)
    for x in (-.78,.78): rod((x,-.42,.18),(x,.42,.18),.028,'iron_black')
    finish('table','做旧奶白实木乡村大餐桌','kitchen',support_top_y=.77,price=2480)

def crossback_chair():
    _legs(.52,.50,.43,'oak',.045)
    box((0,0,.47),(.65,.57,.10),'honey',.035)
    _cloth_patch(0,-.01,.535,.57,.49,'linen_oat')
    for x in (-.29,.29): rod((x,.22,.55),(x,.22,1.22),.032,'walnut')
    rod((-.29,.22,.99),(.29,.22,1.22),.032,'walnut')
    rod((-.29,.22,1.22),(.29,.22,.99),.032,'walnut')
    rod((-.30,.20,1.27),(.30,.20,1.27),.028,'oak')
    finish('crossback_chair','交叉木背田园农舍餐椅','kitchen',interact='sit',price=720)

def plaid_sofa():
    _legs(1.42,.65,.20,'walnut',.055)
    box((0,0,.36),(1.67,.82,.34),'barn_red',.08,seg=3)
    box((0,.04,.66),(1.55,.70,.36),'linen_oat',.13,seg=4)
    for x in (-.48,0,.48):
        box((x,-.37,.66),(.04,.025,.62),'barn_red',.01)
        box((x,-.37,.66),(.35,.025,.025),'barn_red',.01)
    for x in (-.61,.61): box((x,.02,.70),(.28,.72,.62),'linen_oat',.11,seg=3)
    box((0,.31,.88),(1.52,.16,.24),'denim_blue',.07)
    finish('plaid_sofa','格子布艺乡村三人软沙发','living',interact='sit',price=2850)

def rocking_chair():
    curve([(-.46,-.32,.06),(-.50,-.10,.035),(-.38,.22,.04),(0,.34,.06),(.38,.22,.04),(.50,-.10,.035),(.46,-.32,.06)],.045,'walnut',8)
    box((0,-.02,.43),(.72,.68,.10),'oak',.035)
    _cloth_patch(0,-.03,.50,.63,.56,'linen_oat')
    for x in (-.27,0,.27): rod((x,.24,.54),(x,.24,1.34),.025,'honey')
    rod((-.36,.24,1.30),(.36,.24,1.30),.04,'oak')
    for x in (-.28,0,.28): box((x,-.04,.92),(.045,.09,.60),'honey',.01)
    finish('rocking_chair','弧轨高背原木摇摇安乐椅','living',interact='sit',price=1320)

def china_hutch():
    box((0,0,.82),(1.40,.47,1.64),'honey',.06,seg=3)
    box((0,-.25,.43),(1.27,.035,.70),'oak',.025)
    for x in (-.30,.30): box((x,-.272,.45),(.49,.025,.58),'enamel_white',.02)
    box((0,.01,1.35),(1.30,.42,.62),'glass',.035)
    for x in (-.42,0,.42): rod((x,-.22,1.10),(x,-.22,1.60),.013,'walnut')
    for x in (-.44,0,.44): ball((x,-.30,.48),(.055,)*3,'gold')
    _plank_top(1.52,.56,1.66,'oak')
    finish('china_hutch','带玻璃门乡村高餐边碗柜','kitchen',support_top_y=1.71,price=3100)

def kitchen_island():
    box((0,0,.57),(1.62,.72,1.08),'honey',.06,seg=3)
    box((0,-.37,.53),(1.48,.035,.72),'denim_blue',.02)
    for x in (-.50,0,.50): box((x,-.40,.55),(.36,.03,.50),'linen_oat',.02)
    for x in (-.62,.62): rod((x,-.39,.17),(x,-.39,.94),.018,'gold')
    _cloth_patch(0,.05,1.14,1.56,.67,'enamel_white')
    for x in (-.56,0,.56): rod((x,.40,.18),(x,.40,.84),.018,'walnut')
    finish('kitchen_island','田园双层挂巾厨房岛台柜','kitchen',support_top_y=1.14,price=2650)

def cast_iron_stove():
    box((0,0,.52),(.86,.72,1.03),'iron_black',.09,seg=4)
    box((0,-.37,.60),(.58,.035,.47),'iron_black',.035)
    ring((0,-.39,.60),.22,.025,'copper',n=20)
    for x in (-.22,.22): ball((x,-.42,.60),(.045,)*3,'gold')
    for x in (-.23,0,.23): ring((x,0,1.05),.13,.022,'iron_black',n=16)
    rod((0,0,1.03),(0,0,1.92),.12,'iron_black',n=16)
    rod((0,0,1.92),(.12,0,2.08),.09,'iron_black',n=12)
    for x in (-.32,-.18,.18,.32): rod((x,-.45,.15),(x+.05,-.42,.30),.035,'walnut')
    finish('cast_iron_stove','复古黑铁柴火炉灶带烟囱','kitchen',price=1880)

def cottage_bed():
    _legs(1.36,1.85,.24,'oak',.06)
    box((0,0,.31),(1.60,2.08,.20),'honey',.07)
    box((0,.93,.78),(1.62,.13,.98),'denim_blue',.06)
    for x in (-.58,-.29,0,.29,.58): rod((x,.92,.50),(x,.92,1.26),.018,'oak')
    box((0,-.13,.53),(1.48,1.55,.26),'linen_oat',.11)
    box((0,.31,.71),(1.50,.34,.17),'cream',.05)
    finish('cottage_bed','奶油蓝栏杆农舍木架床','bedroom',interact='lie',price=3500)

def dresser_chest():
    _legs(1.00,.40,.10,'walnut',.04)
    box((0,0,.72),(1.18,.54,1.32),'oak',.06,seg=3)
    for z in (.31,.61,.91,1.21):
        box((0,-.29,z),(1.04,.025,.22),'barn_red',.02)
        for x in (-.24,.24): ball((x,-.33,z),(.045,)*3,'gold')
    _plank_top(1.25,.59,1.42,'honey')
    finish('dresser_chest','圆润做旧田园五斗衣柜','bedroom',support_top_y=1.47,price=2200)

def wooden_bench():
    _legs(1.34,.38,.38,'walnut',.05)
    for x in (-.44,0,.44): box((x,0,.47),(.40,.52,.11),'oak',.035)
    box((0,0,.58),(1.48,.54,.10),'honey',.035)
    for x in (-.58,-.29,0,.29,.58): rod((x,-.25,.63),(x,.25,.63),.012,'walnut')
    finish('wooden_bench','原木板条乡村长条餐凳','living',interact='sit',price=690)

def wagon_wheel_table():
    _legs(.72,.72,.40,'iron_black',.035)
    ring((0,0,.34),.52,.065,'walnut',n=28)
    for a in range(0,360,45):
        t=a*pi/180; rod((0,0,.34),(.52*cos(t),.52*sin(t),.34),.024,'oak')
    cyl((0,0,.63),.68,.08,'glass',32)
    ring((0,0,.68),.67,.025,'gold',n=32)
    finish('wagon_wheel_table','复古马车轮玻璃面圆茶几','living',support_top_y=.72,price=1780)

def iron_flower_rack():
    for x in (-.42,.42): rod((x,0,0),(x,0,1.25),.035,'iron_black')
    box((0,0,.38),(.98,.48,.06),'iron_black',.02)
    box((0,0,.83),(.86,.43,.06),'iron_black',.02)
    for x in (-.35,0,.35):
        _rimmed_pot((x,-.02,.43),.43,.14,'terracotta_warm')
        ball((x,-.02,.62),(.20,.20,.24),'green')
    for x in (-.24,.24): ball((x,0,1.02),(.16,.16,.20),'green')
    finish('iron_flower_rack','黑色铁艺双层盆栽梯形花架','garden',price=1260)

def milk_can_planter():
    lathe((0,0,.45),[(.25,0),(.31,.08),(.29,.50),(.20,.73),(.13,.86)],'gold',28)
    ring((0,0,.84),.14,.022,'iron_black')
    tube([(-.13,0,.74),(-.34,0,.95),(0,0,1.03),(.34,0,.95),(.13,0,.74)],.022,'iron_black')
    ball((0,0,1.00),(.40,.40,.28),'green')
    for a in range(0,360,72):
        t=a*pi/180; ball((.22*cos(t),.22*sin(t),1.06),(.15,.15,.10),'butter_yellow')
    finish('milk_can_planter','复古金属大牛奶桶干花器','garden',price=980)

def garden_wheelbarrow():
    ring((0,-.47,.30),.27,.065,'iron_black',n=24)
    rod((-.27,-.47,.30),(.27,-.47,.30),.04,'gold')
    box((0,.03,.47),(.92,1.00,.38),'oak',.08,seg=3,rot=(.10,0,0))
    box((0,.46,.83),(.78,.12,.08),'honey',.03)
    for x in (-.32,.32): rod((x,.34,.55),(x,.88,1.00),.035,'walnut')
    for x in (-.28,.28): ball((x,.91,1.00),(.11,.11,.11),'honey')
    ball((0,.02,.78),(.34,.34,.26),'green')
    for x in (-.18,0,.18): ball((x,.02,.92),(.11,.11,.11),'butter_yellow')
    finish('garden_wheelbarrow','木质手推花园独轮车花盆','garden',price=1160)

def hay_bale_seat():
    box((0,0,.40),(.92,.74,.74),'straw',.11,seg=4)
    for z in (.20,.40,.60): tube([(-.49,-.39,z),(.49,-.39,z)],.018,'linen_oat',8)
    for x in (-.35,0,.35): tube([(x,-.40,.06),(x,-.40,.74)],.015,'linen_oat',8)
    box((0,-.02,.80),(.86,.70,.10),'linen_oat',.05)
    finish('hay_bale_seat','麻绳捆扎稻草捆乡村坐墩','living',interact='sit',price=560)

def apron_sink_cabinet():
    box((0,0,.53),(1.34,.62,1.00),'honey',.06,seg=3)
    box((0,-.33,.45),(1.16,.035,.67),'oak',.03)
    for x in (-.31,.31): box((x,-.36,.44),(.48,.03,.56),'walnut',.025)
    box((0,-.01,1.07),(1.40,.70,.18),'enamel_white',.05)
    for x in (-.35,.35): box((x,-.38,1.18),(.47,.25,.20),'enamel_white',.07)
    for x in (-.2,.2): rod((x,.05,1.29),(x,.05,1.44),.022,'gold')
    ring((0,.05,1.46),.06,.018,'gold')
    finish('apron_sink_cabinet','复古双槽农舍白瓷水槽柜','kitchen',support_top_y=1.16,price=2860)

def louvered_cabinet():
    box((0,0,.95),(1.06,.50,1.90),'oak',.06,seg=3)
    for x in (-.27,.27):
        box((x,-.27,.96),(.49,.03,1.63),'honey',.025)
        for z in (.34,.54,.74,.94,1.14,1.34,1.54): rod((x-.19,-.30,z),(x+.19,-.30,z+.10),.014,'walnut')
        ball((x,-.34,.95),(.042,)*3,'gold')
    _plank_top(1.14,.57,1.95,'walnut')
    finish('louvered_cabinet','木框百叶门田园储物高柜','storage',support_top_y=2.00,price=2440)

def braided_oval_rug():
    # Concentric hand-braided elliptical cords, with a woven underlay.
    for rx, ry, m in ((.90,.55,'barn_red'),(.75,.45,'butter_yellow'),(.60,.35,'denim_blue'),(.45,.25,'linen_oat'),(.30,.15,'green')):
        pts=[(rx*cos(i*tau/40),ry*sin(i*tau/24),.055) for i in range(25)]
        tube(pts,.055,m,n=6,closed=True)
    box((0,0,.022),(1.84,1.10,.025),'linen_oat',.14,seg=3)
    for x in (-.6,-.3,0,.3,.6): rod((x,-.37,.045),(x,.37,.045),.010,'barn_red')
    finish('braided_oval_rug','手工编织椭圆彩色拼布地毯','living',price=480)

def hall_tree():
    box((0,0,.08),(1.22,.46,.16),'walnut',.04)
    for x in (-.42,0,.42): rod((x,0,.14),(x,0,1.50),.035,'oak')
    rod((-.42,0,.60),(.42,0,.60),.026,'honey')
    for x in (-.40,-.20,0,.20,.40): ball((x,-.05,1.48),(.08,)*3,'gold')
    for x in (-.48,0,.48): box((x,-.27,.35),(.25,.04,.25),'honey',.02)
    box((0,.01,1.56),(1.18,.42,.10),'oak',.03)
    finish('hall_tree','实木田园玄关挂衣换鞋架','storage',price=1500)

def garden_trellis():
    for x in (-.62,.62): rod((x,0,0),(x,0,1.62),.045,'oak')
    arch((0,0,1.40),1.30,.66,.08,'walnut')
    for x in (-.42,0,.42): rod((x,0,.12),(x,0,1.32),.018,'honey')
    for z in (.42,.75,1.08): rod((-.55,0,z),(.55,0,z),.018,'honey')
    for x in (-.36,0,.36):
        curve([(x-.12,-.04,.20),(x,-.04,.60),(x+.10,-.04,1.06),(x-.02,-.04,1.35)],.018,'green',6)
        leaf((x-.02,-.07,.86),(x+.12,-.10,1.02),.10,'green')
    finish('garden_trellis','乡村拱门木质攀援花棚架','garden',price=930)

def treadle_side_table():
    box((0,0,.86),(1.02,.56,.10),'honey',.04)
    for x in (-.38,.38): rod((x,0,.13),(x,0,.82),.035,'iron_black')
    ring((0,0,.40),.35,.035,'iron_black',n=24)
    rod((-.35,0,.40),(.35,0,.40),.024,'iron_black')
    cyl((0,0,.26),.32,.045,'iron_black',24)
    box((0,0,.18),(.62,.18,.05),'iron_black',.02)
    finish('treadle_side_table','复古铸铁脚缝纫机改装边桌','living',support_top_y=.91,price=1380)

def lantern_floor_lamp():
    box((0,0,.07),(.48,.48,.14),'walnut',.04)
    rod((0,0,.14),(0,0,1.58),.038,'oak')
    box((0,0,1.62),(.36,.36,.42),'honey',.04)
    box((0,-.19,1.62),(.22,.02,.28),'glass',.01)
    ring((0,0,1.82),.22,.022,'gold',n=20)
    box((0,0,1.86),(.28,.28,.05),'walnut',.02)
    finish('lantern_floor_lamp','乡村木柱复古提灯落地灯','lighting',price=1120)

def apple_pie():
    lathe((0,0,.16),[(.38,0),(.47,.05),(.50,.13),(.44,.22)],'pastry_golden',28)
    for x in (-.28,-.14,0,.14,.28): rod((x,-.40,.25),(x,.40,.25),.014,'butter_yellow',n=6)
    for y in (-.28,-.14,0,.14,.28): rod((-.40,y,.27),(.40,y,.27),.014,'pastry_golden',n=6)
    ring((0,0,.23),.42,.018,'terracotta_warm',n=28)
    finish('apple_pie','金黄编织网格烤苹果派','food',mount='tabletop',price=320)

def honey_jar():
    lathe((0,0,.24),[(.24,0),(.30,.06),(.32,.30),(.28,.48),(.19,.58)],'glass',24)
    cyl((0,0,.28),.265,.30,'honey',24)
    ring((0,0,.59),.20,.025,'gold')
    box((0,0,.66),(.30,.30,.08),'walnut',.025)
    rod((.12,-.02,.72),(.27,-.02,.20),.025,'oak',.038)
    ring((0,0,.18),.22,.015,'pastry_golden')
    finish('honey_jar','玻璃罐金色蜂蜜与木蘸棒','food',mount='tabletop',price=260)

def sunflower_pitcher():
    lathe((0,0,.28),[(.23,0),(.29,.08),(.30,.42),(.20,.63),(.13,.72)],'porcelain_blue',24)
    tube([(.20,0,.48),(.45,0,.65),(.48,0,.87)],.07,'porcelain_blue',8)
    ring((0,0,.72),.13,.018,'enamel_white')
    rod((0,0,.70),(0,0,1.14),.018,'green')
    for a in range(0,360,60):
        t=a*pi/180; ball((.09*cos(t),.09*sin(t),1.15),(.12,.06,.06),'butter_yellow')
    ball((0,0,1.15),(.08,)*3,'barn_red')
    finish('sunflower_pitcher','蓝白陶瓷大水罐插向日葵','decor',mount='tabletop',price=350)

def hen_egg_basket():
    lathe((0,0,.18),[(.35,0),(.39,.08),(.34,.25),(.26,.34)],'cane',24)
    tube([(-.28,0,.26),(-.30,0,.65),(0,0,.82),(.30,0,.65),(.28,0,.26)],.025,'oak')
    ball((0,-.02,.55),(.56,.44,.44),'enamel_white',n=16,k=10)
    ball((0,-.24,.58),(.20,.12,.17),'barn_red')
    ball((-.08,-.28,.68),(.055,)*3,'dark')
    for x in (-.18,0,.18): ball((x,-.02,.28),(.13,.13,.16),'cream')
    finish('hen_egg_basket','陶瓷胖母鸡造型鸡蛋收纳篮','decor',mount='tabletop',price=390)

def cheese_board():
    lathe((0,0,.07),[(.48,0),(.55,.06),(.49,.12)],'oak',28,aspect=.62)
    rod((.42,0,.08),(.65,0,.08),.035,'walnut')
    lathe((-.13,0,.21),[(.12,0),(.16,.06),(.13,.20)],'butter_yellow',20,aspect=1.15)
    box((.30,0,.20),(.07,.03,.30),'gold',.01,rot=(0,pi/4,0))
    lathe((.12,0,.30),[(.09,0),(.11,.04),(.10,.30),(.08,.36)],'barn_red',20)
    box((.12,0,.50),(.12,.12,.06),'walnut',.02)
    finish('cheese_board','木质切菜板与奶酪红酒瓶','food',mount='tabletop',price=420)

def dutch_oven():
    lathe((0,0,.20),[(.29,0),(.36,.08),(.34,.27),(.26,.34)],'barn_red',24)
    cyl((0,0,.39),.27,.06,'iron_black',24)
    rod((-.18,0,.44),(.18,0,.44),.025,'iron_black')
    for x in (-.28,.28): box((x,0,.19),(.08,.20,.12),'iron_black',.02)
    finish('dutch_oven','樱桃红铸铁荷兰炖锅','kitchen',mount='tabletop',price=480)

def enamel_kettle():
    lathe((0,0,.24),[(.24,0),(.32,.08),(.34,.27),(.25,.42),(.12,.50)],'enamel_white',24)
    tube([(-.20,0,.36),(-.36,0,.62),(0,0,.72),(.36,0,.62),(.20,0,.36)],.025,'gold')
    tube([(.24,0,.37),(.47,0,.43),(.52,0,.57)],.06,'enamel_white')
    ring((0,0,.50),.12,.018,'barn_red')
    finish('enamel_kettle','奶油白复古搪瓷烧水壶','kitchen',mount='tabletop',price=330)

def jam_jar_trio():
    for x,m in ((-.28,'berry'),(0,'moss'),(.28,'pastry_golden')):
        lathe((x,0,.20),[(.15,0),(.18,.06),(.18,.34),(.13,.42)],'glass',20)
        cyl((x,0,.23),.15,.25,m,20)
        box((x,0,.45),(.25,.25,.04),'linen_oat',.02)
        ring((x,0,.47),.12,.015,'barn_red',n=16)
    finish('jam_jar_trio','格布封口手工果酱罐三件套','food',mount='tabletop',price=370)

def harvest_basket():
    lathe((0,0,.20),[(.38,0),(.47,.08),(.40,.30),(.27,.40)],'cane',28,aspect=.78)
    tube([(-.33,0,.30),(-.34,0,.70),(0,0,.89),(.34,0,.70),(.33,0,.30)],.024,'cane')
    for x in (-.22,0,.22): ball((x,-.02,.52),(.24,.24,.22),'pastry_golden')
    for x in (-.32,.32): ball((x,.04,.36),(.13,.13,.28),'orange')
    for x in (-.32,.32): leaf((x,.05,.50),(x+.08,.05,.70),.09,'green')
    finish('harvest_basket','藤编丰收南瓜与胡萝卜篮','garden',mount='tabletop',price=450)

def bread_box():
    box((0,0,.26),(.68,.45,.42),'enamel_white',.07,seg=3)
    arch((0,-.24,.50),.64,.30,.04,'butter_yellow')
    box((0,-.27,.30),(.55,.025,.05),'gold',.02)
    ring((0,0,.47),.20,.018,'barn_red')
    finish('bread_box','奶油色铁皮掀盖面包储藏盒','kitchen',mount='tabletop',price=310)

def kerosene_lamp():
    lathe((0,0,.12),[(.22,0),(.27,.08),(.19,.18)],'gold',24)
    box((0,0,.36),(.25,.25,.30),'glass',.03)
    cyl((0,0,.58),.10,.06,'gold',20)
    ring((0,0,.67),.19,.024,'gold',n=20)
    box((0,0,.71),(.26,.26,.04),'gold',.015)
    tube([(-.17,0,.42),(-.28,0,.68),(0,0,.80),(.28,0,.68),(.17,0,.42)],.022,'gold')
    finish('kerosene_lamp','复古黄铜手提玻璃煤油灯','lighting',mount='tabletop',price=360)

def butter_dish():
    lathe((0,0,.08),[(.28,0),(.34,.06),(.31,.12)],'enamel_white',24,aspect=.72)
    lathe((0,0,.25),[(.20,0),(.24,.07),(.21,.22),(.14,.28)],'enamel_white',24,aspect=.72)
    box((.36,0,.18),(.30,.04,.05),'gold',.02,rot=(0,pi/8,0))
    ball((.20,0,.20),(.22,.12,.14),'butter_yellow')
    finish('butter_dish','奶白陶瓷带盖黄油碟与刀','kitchen',mount='tabletop',price=290)

def spice_rack():
    box((0,0,.14),(.72,.25,.07),'oak',.025)
    box((0,0,.42),(.72,.25,.07),'oak',.025)
    for x in (-.25,0,.25):
        for z in (.27,.55):
            lathe((x,0,z),[(.08,0),(.09,.12),(.08,.22)],'glass',16)
            cyl((x,0,z+.13),.07,.035,('pastry_golden' if x<0 else 'moss' if x else 'berry'),16)
    for x in (-.33,.33): rod((x,0,.08),(x,0,.68),.025,'walnut')
    finish('spice_rack','双层原木香料玻璃瓶小架','kitchen',mount='tabletop',price=340)

def lavender_jug():
    lathe((0,0,.22),[(.22,0),(.30,.07),(.27,.38),(.15,.58)],'terracotta_warm',24)
    for x in (-.10,-.03,.04,.11):
        rod((x,0,.49),(x-.05,0,1.00),.012,'green')
        for z in (.76,.84,.92): ball((x-.05,0,z),(.07,.07,.10),'violet')
    finish('lavender_jug','陶土花瓶插干薰衣草花束','decor',mount='tabletop',price=280)

def kitchen_scale():
    box((0,0,.12),(.54,.36,.22),'sage',.05)
    cyl((0,0,.39),.23,.08,'enamel_white',24,rot=(0,pi/2,0))
    rod((0,-.02,.42),(0,-.02,.62),.018,'gold')
    lathe((0,0,.65),[(.18,0),(.21,.06),(.17,.10)],'enamel_white',20)
    for a in (-.65,-.32,0,.32,.65): rod((0,-.02,.40),(.17*sin(a),-.03,.40+.17*cos(a)),.008,'barn_red')
    finish('kitchen_scale','奶油绿复古指针厨房台秤','kitchen',mount='tabletop',price=360)

def cocoa_cookies():
    cyl((-.15,0,.18),.18,.28,'enamel_white',24)
    ring((-.15,0,.33),.19,.018,'barn_red')
    tube([(-.30,0,.25),(-.43,0,.40),(-.43,0,.58),(-.25,0,.66)],.018,'gold')
    lathe((.22,0,.08),[(.27,0),(.31,.04),(.27,.07)],'enamel_white',24)
    for x in (.08,.22,.36): ball((x,0,.14),(.12,.12,.06),'pastry_golden')
    finish('cocoa_cookies','搪瓷热可可杯与曲奇饼盘','food',mount='tabletop',price=300)

def carved_farm_duo():
    ball((-.22,0,.22),(.34,.25,.38),'honey')
    ball((-.22,-.20,.40),(.22,.20,.23),'honey')
    for x in (-.28,-.16): ball((x,-.28,.42),(.025,)*3,'iron_black')
    ball((.25,0,.20),(.38,.26,.30),'oak')
    ball((.25,-.20,.40),(.22,.18,.20),'pink')
    for x in (.18,.32): ball((x,-.28,.42),(.02,)*3,'iron_black')
    for x in (-.38,.38): rod((x,0,.04),(x,0,.12),.025,'walnut')
    finish('carved_farm_duo','手工木刻绵羊与小猪摆件','decor',mount='tabletop',price=410)

def cottage_frame():
    box((0,0,.08),(.72,.12,.08),'walnut',.025)
    box((0,0,.45),(.72,.08,.68),'oak',.04)
    box((0,-.06,.45),(.57,.025,.51),'linen_oat',.02)
    arch((0,-.09,.48),.48,.42,.025,'honey')
    ball((-.16,-.11,.45),(.12,.03,.12),'barn_red')
    leaf((.02,-.12,.38),(.19,-.12,.60),.10,'green')
    rod((-.28,-.11,.25),(.26,-.11,.25),.012,'gold')
    finish('cottage_frame','田园原木雕花台式相框','decor',mount='tabletop',price=260)

def pot_utensil_rack():
    box((0,0,.40),(1.14,.08,.10),'oak',.025)
    rod((-.47,0,.30),(-.47,0,.95),.03,'iron_black')
    rod((.47,0,.30),(.47,0,.95),.03,'iron_black')
    for x in (-.30,0,.30):
        ring((x,0,.36),.12,.018,'iron_black')
        rod((x,0,.36),(x,0,.16),.018,'gold')
    _rimmed_pot((-.30,0),.16,.12,'iron_black')
    for x in (0,.30): rod((x,0,.33),(x+.04,0,.04),.014,'oak')
    finish('pot_utensil_rack','铁艺挂锅与木勺厨房壁架','wall',mount='wall',price=620)

def sunflower_wreath():
    ring((0,0,.72),.53,.10,'green',FRONT,n=32)
    for a in range(0,360,45):
        t=a*pi/180
        ball((.53*cos(t),0,.72+.53*sin(t)),(.22,.07,.12),'butter_yellow')
    ring((0,-.01,.72),.18,.025,'oak',FRONT)
    for x in (-.18,0,.18): rod((x,0,.12),(x-.06,0,.52),.012,'straw')
    finish('sunflower_wreath','向日葵麦穗田园迎宾门环','wall',mount='wall',price=520)

def barn_calendar():
    box((0,0,.68),(1.02,.08,1.22),'barn_red',.05)
    box((0,-.05,.66),(.82,.025,1.00),'chalkboard',.025)
    rod((-.34,0,1.27),(.34,0,1.27),.03,'honey')
    for x in (-.25,0,.25): box((x,-.08,.78),(.08,.02,.08),'enamel_white',.01)
    for x in (-.30,-.10,.10,.30): rod((x,-.08,.42),(x,-.08,.88),.009,'enamel_white')
    finish('barn_calendar','谷仓门框造型黑板挂历','wall',mount='wall',price=460)

def mail_key_box():
    box((0,0,.58),(.88,.16,.70),'oak',.05)
    box((0,-.10,.56),(.68,.025,.48),'linen_oat',.02)
    box((0,-.13,.78),(.58,.025,.06),'barn_red',.01)
    for x in (-.24,0,.24): rod((x,-.15,.35),(x,-.15,.52),.015,'gold')
    for x in (-.30,.30): ring((x,-.14,.83),.08,.018,'gold')
    finish('mail_key_box','乡村木质钥匙信件收纳挂盒','wall',mount='wall',price=530)

def enamel_wall_clock():
    ring((0,0,.74),.49,.06,'enamel_white',FRONT,n=32)
    cyl((0,-.01,.74),.42,.05,'enamel_white',32,rot=(pi/2,0,0))
    for a in range(0,360,45):
        t=a*pi/180; ball((.33*cos(t),-.06,.74+.33*sin(t)),(.045,)*3,'iron_black')
    rod((0,-.08,.74),(0,-.08,1.02),.014,'iron_black')
    rod((0,-.08,.74),(.18,-.08,.64),.014,'iron_black')
    finish('enamel_wall_clock','复古奶白搪瓷挂墙大钟','wall',mount='wall',price=690)

def gingham_valance():
    box((0,0,.98),(1.42,.07,.10),'oak',.02)
    for x in (-.55,-.28,0,.28,.55):
        box((x,-.02,.70),(.25,.03,.53),'enamel_white',.02)
        box((x,-.04,.70),(.12,.02,.53),'barn_red',.01)
    for x in (-.64,.64): ring((x,0,.94),.08,.018,'gold')
    finish('gingham_valance','红白格子田园短窗帘挂饰','wall',mount='wall',price=380)

def barn_wall_sconce():
    box((0,0,.72),(.16,.10,.56),'iron_black',.025)
    curve([(.04,0,.96),(.32,0,1.12),(.48,0,.96),(.44,0,.70)],.035,'iron_black',8)
    box((.43,-.02,.72),(.27,.24,.38),'glass',.035)
    ring((.43,-.02,.92),.16,.024,'gold')
    ball((.43,-.02,.72),(.08,.08,.08),'glow')
    finish('barn_wall_sconce','复古黑铁弯臂玻璃提灯壁灯','wall',mount='wall',price=680)

def wagon_chandelier():
    ring((0,0,0),.62,.07,'walnut',n=32)
    for a in range(0,360,60):
        t=a*pi/180; rod((0,0,0),(.62*cos(t),.62*sin(t),0),.025,'oak')
        rod((.62*cos(t),.62*sin(t),-.02),(.62*cos(t),.62*sin(t),-.25),.018,'gold')
        cyl((.62*cos(t),.62*sin(t),-.34),.07,.16,'glow',16)
    rod((0,0,0),(0,0,.72),.035,'gold')
    box((0,0,.76),(.18,.18,.08),'oak',.02)
    finish('wagon_chandelier','木质马车轮六头烛台吊灯','lighting',mount='ceiling',price=1380)

def enamel_barn_lamp():
    rod((0,0,.54),(0,0,0),.035,'gold')
    lathe((0,0,-.18),[(.18,0),(.48,.12),(.56,.25),(.42,.33)],'enamel_white',28)
    ring((0,0,-.20),.42,.025,'barn_red',n=28)
    cyl((0,0,-.23),.15,.05,'glow',20)
    finish('enamel_barn_lamp','奶油白搪瓷农舍大碗吊灯','lighting',mount='ceiling',price=920)

def herb_drying_rack():
    ring((0,0,-.12),.47,.05,'oak',n=28)
    for a in range(0,360,60):
        t=a*pi/180; rod((0,0,-.12),(.47*cos(t),.47*sin(t),-.12),.018,'walnut')
        rod((.47*cos(t),.47*sin(t),-.12),(.47*cos(t),.47*sin(t),-.50),.012,'linen_oat')
        for j in range(3): leaf((.47*cos(t),.47*sin(t),-.20-.10*j),(.35*cos(t),.35*sin(t),-.30-.10*j),.08,'green')
    rod((0,0,0),(0,0,.72),.03,'gold')
    ring((0,0,.72),.09,.018,'walnut')
    finish('herb_drying_rack','倒挂干花束与香草木圈吊架','lighting',mount='ceiling',price=760)

def build():
    table(); crossback_chair(); plaid_sofa(); rocking_chair(); china_hutch(); kitchen_island(); cast_iron_stove(); cottage_bed(); dresser_chest(); wooden_bench(); wagon_wheel_table(); iron_flower_rack(); milk_can_planter(); garden_wheelbarrow(); hay_bale_seat(); apron_sink_cabinet(); louvered_cabinet(); braided_oval_rug(); hall_tree(); garden_trellis(); treadle_side_table(); lantern_floor_lamp()
    apple_pie(); honey_jar(); sunflower_pitcher(); hen_egg_basket(); cheese_board(); dutch_oven(); enamel_kettle(); jam_jar_trio(); harvest_basket(); bread_box(); kerosene_lamp(); butter_dish(); spice_rack(); lavender_jug(); kitchen_scale(); cocoa_cookies(); carved_farm_duo(); cottage_frame()
    pot_utensil_rack(); sunflower_wreath(); barn_calendar(); mail_key_box(); enamel_wall_clock(); gingham_valance(); barn_wall_sconce()
    wagon_chandelier(); enamel_barn_lamp(); herb_drying_rack()
