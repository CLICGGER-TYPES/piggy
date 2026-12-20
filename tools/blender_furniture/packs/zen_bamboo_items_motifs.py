"""Zen bamboo props, hand-built Japanese onsen and tea-room miniatures."""
from kit import *

FRONT = (pi/2, 0, 0)

# Ground pieces 16-22

def stepping_stone_rug():
    # mossy gravel bed with seven individually rounded stepping stones
    box((0,0,.035),(1.72,1.05,.07),'stone_moss',.06,seg=3)
    for x,y,s in [(-.58,-.31,.27),(-.18,-.18,.22),(.26,-.33,.25),(.60,-.10,.20),(-.38,.18,.23),(.06,.33,.28),(.49,.31,.19)]:
        lathe((x,y,.10),[(s*.82,0),(s,.025),(s*.92,.075),(s*.70,.105)],'stone_moss',14,aspect=.72)
        ring((x,y,.145),s*.72,.012,'bamboo_tan',n=12,k=5)
    for x in (-.72,-.22,.28,.73):
        cyl((x,.43,.10),.025,.14,'bamboo_green',8)
    finish('stepping_stone_rug','青石汀步碎石庭院地毯','garden',mount='floor',price=740)


def bamboo_shelf():
    # tall shelf with bamboo uprights and three thick slatted shelves
    for x in (-.47,.47):
        rod((x,-.02,0),(x,-.02,1.62),.055,'bamboo_green',r2=.048,n=8)
        for z in (.34,.75,1.16,1.57):
            ring((x,-.02,z),.057,.012,'bamboo_tan',n=8,k=4)
    for z,w in [(.12,1.08),(.53,1.04),(.94,.98),(1.35,.92)]:
        box((0,0,z),(w,.34,.075),'bamboo_tan',.025,seg=2)
        for i in range(-4,5): rod((i*w/10,-.19,z+.055),(i*w/10,.19,z+.055),.009,'bamboo_green',n=4)
    # teacups displayed on shelves
    for z,x in [(.23,-.22),(.64,.2),(1.05,-.18),(1.46,.18)]:
        lathe((x,-.04,z),[(.075,0),(.09,.025),(.073,.10),(.052,.12)],'enamel_white',10)
        ring((x,-.04,z+.12),.052,.009,'porcelain_blue',n=8,k=4)
    finish('bamboo_shelf','竹节镂空多层茶器博古架','storage',mount='floor',price=1220)


def tatami_zabuton_pair():
    # pair of round woven rush cushions on a tatami mat
    box((0,0,.035),(1.20,.76,.07),'tatami',.035,seg=3)
    for x,m in [(-.34,'indigo_cloth'),(.34,'lacquer_red')]:
        lathe((x,0,.19),[(.29,0),(.35,.045),(.34,.14),(.27,.20)],m,20,aspect=.87)
        ring((x,0,.20),.255,.018,'bamboo_tan',n=20,k=6)
        for i in range(8):
            a=i*tau/8
            rod((x+.12*cos(a),.015+.12*sin(a),.20),(x+.22*cos(a),.02+.22*sin(a),.22),.008,'linen_oat',n=5)
    finish('tatami_zabuton_pair','编织蔺草圆蒲团双人座','seating',mount='floor',price=880,interact='sit')


def tokonoma_alcove():
    # compact alcove display with dark timber frame and raised platform
    box((0,.02,.10),(1.26,.54,.20),'walnut_dark',.035,seg=3)
    box((0,.02,.27),(1.16,.48,.10),'hinoki',.018,seg=3)
    for x in (-.55,.55): box((x,.02,.88),(.09,.48,1.22),'walnut_dark',.02)
    box((0,.02,1.48),(1.18,.48,.10),'walnut_dark',.02)
    box((0,.24,.86),(1.02,.045,1.08),'washi_glow',.018)
    # scroll, vase and ikebana branch
    box((-.30,.20,.96),(.30,.025,.61),'indigo_cloth',.012)
    rod((-.30,.18,.70),(-.30,.18,1.23),.018,'bamboo_tan',n=7)
    lathe((.25,.10,.34),[(.10,0),(.14,.03),(.12,.16),(.07,.24)],'enamel_white',16)
    curve([(.25,.1,.49),(.19,.1,.72),(.09,.1,.90),(.16,.1,1.05)],.012,'bamboo_green',6,3)
    leaf((.15,.1,.87),(.02,.1,1.02),.08,'bamboo_green')
    finish('tokonoma_alcove','和风茶室实木壁龛展示台','display',mount='floor',price=1460,support_top_y=.37)


def onsen_basket_rack():
    # hinoki rack holding two woven bathing baskets
    for x in (-.42,.42):
        rod((x,-.18,0),(x,-.18,.96),.045,'hinoki',n=9)
        rod((x,.18,0),(x,.18,.96),.045,'hinoki',n=9)
    for z in (.16,.52,.89): box((0,0,z),(1.02,.45,.055),'bamboo_tan',.018)
    for x in (-.28,.28):
        lathe((x,-.02,.32),[(.19,0),(.24,.04),(.22,.25),(.18,.30)],'bamboo_tan',16,aspect=.75)
        for a in range(-2,3): rod((x+a*.045,-.205,.12),(x+a*.045,-.205,.42),.009,'bamboo_green',n=5)
        ring((x,-.02,.47),.16,.018,'bamboo_green',n=18,k=5)
    finish('onsen_basket_rack','温泉木架竹编衣物收纳篮','storage',mount='floor',price=1050)


def hibachi_brazier():
    # cast iron brazier with charcoal, ash rim and three-legged stand
    for x,y in [(-.22,-.16),(.22,-.16),(0,.20)]:
        rod((x,y,0),(x*.9,y*.9,.27),.035,'iron_black',n=8)
    lathe((0,0,.36),[(.30,0),(.42,.08),(.44,.23),(.38,.32),(.30,.38)],'iron_black',22)
    ring((0,0,.70),.33,.035,'gold_antique',n=24,k=7)
    for x,y in [(-.15,-.08),(.10,-.12),(.20,.09),(-.08,.13)]: ball((x,y,.72),(.10,.09,.07),'cocoa',n=8,k=5)
    cyl((0,0,.745),.25,.018,'lacquer_red',20)
    for a in range(0,360,45): rod((0,0,.76),(.27*cos(radians(a)),.27*sin(radians(a)),.76),.008,'gold_antique',n=5)
    finish('hibachi_brazier','日式铸铁壶炭火钵暖炉','hearth',mount='floor',price=980)


def bamboo_grove_pot():
    # ceramic planter with a clustered stand of segmented green bamboo
    lathe((0,0,.18),[(.24,0),(.32,.06),(.29,.30),(.22,.36)],'enamel_white',20,aspect=.82)
    ring((0,0,.37),.23,.025,'bamboo_tan',n=20,k=6)
    for x,y,h in [(-.13,0,1.25),(0,.03,1.52),(.13,.02,1.12),(.04,-.07,1.35)]:
        rod((x,y,.35),(x,y,h),.035,'bamboo_green',r2=.028,n=8)
        for z in (.60,.88,1.16,1.42):
            if z<h-.04: ring((x,y,z),.041,.012,'bamboo_tan',n=10,k=5)
        leaf((x,y,h-.03),(x+.13,y,h+.12),.08,'bamboo_green')
        leaf((x,y,h-.12),(x-.12,y,h+.01),.07,'bamboo_green')
    finish('bamboo_grove_pot','翠绿青竹直立节柱装饰丛','plant',mount='floor',price=860)

# Tabletop props 23-40

def matcha_whisk_set():
    lathe((-.22,0,.035),[(.12,0),(.16,.025),(.15,.06),(.10,.075)],'enamel_white',16)
    lathe((-.22,0,.08),[(.10,0),(.12,.03),(.10,.12),(.075,.15)],'matcha',16)
    for i in range(11):
        a=-.5+i*.1
        curve([(-.22,0,.20),(-.22+.18*a,-.01,.31),(-.22+.25*a,.01,.40)],.006,'bamboo_tan',5,2)
    rod((.18,-.02,.03),(.18,-.02,.34),.018,'bamboo_tan',n=7)
    box((.18,-.02,.18),(.05,.18,.035),'bamboo_green',.01)
    finish('matcha_whisk_set','抹茶茶碗竹茶筅与茶勺组','tea',mount='tabletop',price=420,support_top_y=.35)


def cast_iron_teapot():
    lathe((0,0,.12),[(.12,0),(.22,.05),(.24,.16),(.20,.25),(.12,.30)],'iron_black',20,aspect=.85)
    ring((0,0,.30),.13,.018,'gold_antique',n=18,k=5)
    curve([(-.19,.02,.18),(-.27,.02,.32),(-.18,.02,.43),(0,.02,.44),(.18,.02,.43),(.27,.02,.32),(.19,.02,.18)],.018,'iron_black',8,3)
    curve([(.18,-.01,.21),(.31,-.01,.24),(.35,-.01,.31)],.024,'iron_black',7,2)
    for x in (-.23,.18):
        lathe((x,-.22,.07),[(.07,0),(.10,.02),(.09,.12),(.06,.15)],'enamel_white',10)
        ring((x,-.22,.19),.06,.009,'porcelain_blue',n=8,k=5)
    box((0,-.22,.025),(.63,.36,.03),'bamboo_tan',.012)
    finish('cast_iron_teapot','铸铁急须茶壶与粗陶茶杯盘','tea',mount='tabletop',price=620,support_top_y=.46)


def jubako_bento():
    for z,s in [(.08,.56),(.25,.52),(.42,.48)]:
        box((0,0,z),(s,.46,.14),'lacquer_red',.025,seg=3)
        ring((0,0,z+.072),s*.42,.012,'gold_antique',n=20,k=5)
        box((0,0,z+.075),(.018,.40,.12),'gold_antique',.005)
        box((0,0,z+.075),(.50,.018,.12),'gold_antique',.005)
    box((0,0,.59),(.60,.50,.07),'lacquer_red',.02)
    box((0,0,.635),(.34,.025,.20),'gold_antique',.008)
    finish('jubako_bento','朱漆三层重箱和风便当盒','food',mount='tabletop',price=580,support_top_y=.68)


def sushi_boat():
    shape((0,0,.08),[(-.56,0),(-.38,.16),(.38,.16),(.56,0),(.34,-.10),(-.34,-.10)],.20,'walnut_dark')
    for x in (-.34,-.12,.12,.34):
        ball((x,-.01,.22),(.19,.13,.10),'enamel_white',n=10,k=6)
        box((x,-.01,.275),(.16,.07,.025),'lacquer_red',.01)
    for x in (-.34,-.12,.12,.34): box((x,-.01,.30),(.14,.06,.035),'lacquer_red' if x<.2 else 'porcelain_blue',.01)
    curve([(-.45,.1,.25),(-.44,.1,.48),(-.32,.1,.57),(-.20,.1,.48)],.012,'bamboo_tan',6,2)
    finish('sushi_boat','木船手握三文鱼寿司拼盘','food',mount='tabletop',price=520,support_top_y=.34)


def ramen_bowl():
    lathe((0,0,.08),[(.24,0),(.34,.04),(.38,.15),(.32,.25),(.18,.29)],'porcelain_blue',24)
    lathe((0,0,.22),[(.29,0),(.31,.02),(.27,.06)],'water_clear',20)
    for i in range(6): curve([(-.22+i*.08,-.02,.27),(-.12+i*.08,-.01,.31),(-.04+i*.08,.01,.28)],.009,'cream',5,3)
    lathe((.11,-.08,.31),[(.07,0),(.09,.02),(.08,.08),(.04,.11)],'enamel_white',10)
    box((-.12,.04,.31),(.17,.09,.05),'lacquer_red',.012)
    for x in (-.08,-.02): rod((x,-.18,.30),(x+.02,-.18,.62),.008,'bamboo_tan',n=5)
    finish('ramen_bowl','青花大碗热气叉烧拉面','food',mount='tabletop',price=560,support_top_y=.36)


def hanami_dango():
    box((0,0,.025),(.60,.34,.035),'porcelain_blue',.015)
    for i,m in enumerate(('pink','enamel_white','matcha')):
        ball((-.18+i*.18,0,.16),(.18,.18,.18),m,n=12,k=7)
    rod((-.34,0,.16),(.36,0,.16),.012,'bamboo_tan',n=6)
    ring((0,0,.055),.24,.012,'gold_antique',n=20,k=5)
    finish('hanami_dango','粉白绿三色团子竹签瓷盘','food',mount='tabletop',price=340,support_top_y=.27)


def maneki_neko():
    ball((0,0,.22),(.34,.30,.38),'enamel_white',n=16,k=9)
    ball((0,0,.54),(.28,.25,.25),'enamel_white',n=14,k=8)
    shape((-.12,-.05,.68),[(-.09,0),(-.04,.15),(.04,.02)],.08,'enamel_white')
    shape((.12,-.05,.68),[(-.04,.02),(.04,.15),(.09,0)],.08,'enamel_white')
    ball((-.14,-.14,.55),(.035,.025,.035),'iron_black',n=8,k=5); ball((.14,-.14,.55),(.035,.025,.035),'iron_black',n=8,k=5)
    ring((0,-.16,.40),.14,.018,'lacquer_red',n=20,k=5)
    ball((0,-.17,.38),(.08,.06,.07),'gold_antique',n=10,k=6)
    rod((.18,-.02,.35),(.32,-.02,.68),.04,'enamel_white',n=8)
    finish('maneki_neko','举爪微笑白瓷招财猫摆件','lucky',mount='tabletop',price=440,support_top_y=.72)


def daruma_doll():
    lathe((0,0,.18),[(.16,0),(.27,.07),(.30,.22),(.25,.42),(.13,.53)],'lacquer_red',20)
    ball((0,-.15,.35),(.13,.03,.15),'enamel_white',n=12,k=7)
    ball((-.05,-.18,.36),(.025,.02,.025),'iron_black',n=8,k=5); ball((.05,-.18,.36),(.025,.02,.025),'iron_black',n=8,k=5)
    shape((0,-.19,.29),[(-.06,0),(-.03,.03),(.03,.03),(.06,0)],.01,'iron_black')
    ring((0,0,.52),.10,.012,'gold_antique',n=16,k=5)
    finish('daruma_doll','朱红达摩不倒翁吉祥摆件','lucky',mount='tabletop',price=390,support_top_y=.55)


def folding_fan_stand():
    box((0,0,.05),(.40,.18,.10),'walnut_dark',.02)
    for i in range(9):
        a=-.85+i*.2125
        rod((0,0,.10),(sin(a)*.42,.02,cos(a)*.42+.10),.012,'bamboo_tan',n=6)
    shape((0,.02,.31),[(-.42,0),(-.34,.16),(-.14,.25),(.1,.27),(.30,.20),(.42,0)],.025,'washi_glow')
    for x in (-.25,0,.25): leaf((x,.01,.27),(x+.05,.01,.40),.06,'sakura_pink')
    finish('folding_fan_stand','和纸彩绘折扇与木展架','decor',mount='tabletop',price=410,support_top_y=.52)


def moss_jizo_mini():
    lathe((0,0,.09),[(.13,0),(.18,.04),(.17,.18),(.12,.24)],'stone_moss',16)
    ball((0,0,.33),(.18,.16,.20),'stone_moss',n=14,k=8)
    box((0,-.09,.32),(.05,.025,.07),'iron_black',.008)
    box((-.06,-.10,.34),(.02,.02,.02),'washi_glow',.004); box((.06,-.10,.34),(.02,.02,.02),'washi_glow',.004)
    ring((0,0,.24),.17,.016,'bamboo_tan',n=16,k=5)
    finish('moss_jizo_mini','青苔迷你圆石地藏小景','garden',mount='tabletop',price=360,support_top_y=.45)


def sake_set():
    lathe((-.15,0,.08),[(.10,0),(.14,.04),(.12,.28),(.08,.34)],'enamel_white',16)
    ring((-.15,0,.35),.09,.012,'sakura_pink',n=16,k=5)
    for x in (.13,.30):
        lathe((x,0,.05),[(.06,0),(.08,.02),(.07,.10),(.05,.12)],'porcelain_blue',14)
        ring((x,0,.17),.05,.008,'gold_antique',n=12,k=5)
    leaf((-.17,-.09,.25),(-.02,-.09,.37),.045,'sakura_pink')
    finish('sake_set','樱花瓷瓶清酒壶与双酒盅','tea',mount='tabletop',price=470,support_top_y=.43)


def onsen_bucket_towel():
    lathe((0,0,.09),[(.14,0),(.20,.04),(.19,.24),(.14,.30)],'hinoki',18,aspect=.86)
    ring((0,0,.31),.16,.014,'bamboo_tan',n=18,k=5)
    curve([(-.16,0,.19),(-.25,0,.33),(-.16,0,.48),(0,0,.50),(.16,0,.48),(.25,0,.33),(.16,0,.19)],.013,'bamboo_tan',7,3)
    box((.25,-.01,.06),(.26,.15,.08),'linen_oat',.025)
    for i in range(4): box((.25+i*.045,-.09,.06),(.018,.02,.08),'indigo_cloth',.004)
    finish('onsen_bucket_towel','桧木温泉木桶泡澡瓢与毛巾','bath',mount='tabletop',price=380,support_top_y=.49)


def incense_burner():
    lathe((0,0,.08),[(.15,0),(.20,.04),(.18,.18),(.13,.24)],'gold_antique',18)
    ring((0,0,.24),.12,.018,'iron_black',n=18,k=5)
    for i in range(6): rod((-.09+i*.036,-.06,.28),(-.09+i*.036,.06,.28),.006,'iron_black',n=5)
    box((.27,0,.055),(.22,.16,.11),'walnut_dark',.02)
    box((.27,-.085,.055),(.14,.012,.05),'lacquer_red',.004)
    finish('incense_burner','青铜荷叶线香炉与香盒','decor',mount='tabletop',price=430,support_top_y=.34)


def calligraphy_set():
    box((0,0,.05),(.58,.30,.10),'walnut_dark',.02)
    lathe((-.14,0,.13),[(.10,0),(.12,.02),(.10,.09),(.06,.12)],'stone_moss',14)
    box((-.14,0,.205),(.16,.10,.025),'water_clear',.006)
    for x in (.05,.14,.23):
        rod((x,-.07,.11),(x+.06,.06,.38),.014,'bamboo_tan',n=6)
        ball((x+.06,.06,.38),(.025,.025,.06),'iron_black',n=8,k=5)
    finish('calligraphy_set','竹制毛笔架与砚台文房组','study',mount='tabletop',price=450,support_top_y=.43)


def origami_crane_dome():
    lathe((0,0,.05),[(.20,0),(.24,.03),(.23,.08)],'walnut_dark',18)
    # transparent dome and folded crane silhouette
    lathe((0,0,.08),[(.20,0),(.22,.03),(.19,.28),(.13,.40),(.02,.47)],'water_clear',18)
    shape((0,-.02,.29),[(-.17,0),(-.05,.08),(0,.20),(.05,.08),(.18,0),(.04,-.03),(0,-.13),(-.04,-.03)],.018,'washi_glow')
    rod((0,0,.10),(0,0,.28),.008,'bamboo_tan',n=5)
    finish('origami_crane_dome','折纸千纸鹤透明玻璃罩','decor',mount='tabletop',price=420,support_top_y=.52)


def koi_vase():
    lathe((0,0,.07),[(.10,0),(.14,.04),(.13,.19),(.08,.30),(.06,.37)],'enamel_white',18)
    ring((0,0,.38),.057,.01,'porcelain_blue',n=16,k=5)
    # two koi and ripples
    ball((-.08,-.08,.13),(.16,.06,.06),'lacquer_red',n=10,k=6)
    ball((.08,.02,.18),(.13,.05,.05),'gold_antique',n=10,k=6)
    for x in (-.08,.08): ball((x-.045,-.12,.14),(.018,.012,.012),'iron_black',n=8,k=5)
    ring((0,0,.11),.15,.008,'water_clear',n=20,k=5)
    finish('koi_vase','鲤鱼跃浪陶瓷桌面小花插','decor',mount='tabletop',price=390,support_top_y=.46)


def roasted_chestnuts():
    lathe((0,0,.04),[(.20,0),(.27,.03),(.25,.08)],'bamboo_tan',18)
    for x,y,z in [(-.10,-.02,.15),(.03,-.01,.17),(.14,.01,.14),(-.02,.07,.16)]:
        ball((x,y,z),(.15,.12,.10),'cocoa',n=10,k=6)
        rod((x-.04,y-.06,z+.03),(x+.03,y-.08,z+.05),.007,'gold_antique',n=5)
    ball((-.16,.10,.13),(.12,.10,.08),'pastry_golden',n=10,k=6)
    finish('roasted_chestnuts','竹筛盛装烤红薯与糖炒栗子','food',mount='tabletop',price=350,support_top_y=.26)


def andon_table_lamp():
    box((0,0,.04),(.28,.24,.08),'walnut_dark',.018)
    box((0,0,.39),(.25,.22,.62),'bamboo_tan',.018)
    for x in (-.11,.11): box((x,0,.39),(.025,.24,.62),'bamboo_green',.008)
    for z in (.10,.68): box((0,0,z),(.28,.24,.025),'bamboo_green',.008)
    box((0,-.005,.39),(.19,.015,.49),'washi_glow',.004)
    finish('andon_table_lamp','和纸竹框方形床头小灯笼','lighting',mount='tabletop',price=480,support_top_y=.76)

# Wall pieces 41-47, geometry extends from y=0 outward

def fuji_scroll():
    box((0,.03,.56),(.58,.06,1.05),'washi_glow',.018)
    box((0,.10,1.11),(.72,.10,.08),'walnut_dark',.018)
    box((0,.10,.02),(.72,.10,.08),'walnut_dark',.018)
    shape((0,.08,.48),[(-.24,0),(-.14,.18),(0,.35),(.15,.18),(.25,0)],.018,'indigo_cloth')
    shape((0,.065,.64),[(-.30,0),(-.12,.18),(.02,.12),(.16,.28),(.31,0)],.012,'stone_moss')
    finish('fuji_scroll','水墨富士山木轴竖幅挂画','wall',mount='wall',price=520)


def wave_noren_wall():
    box((0,.03,.52),(1.05,.07,.08),'walnut_dark',.02)
    for x in (-.40,-.13,.14,.41):
        box((x,.04,.22),(.24,.035,.56),'indigo_cloth',.01)
        for i in range(3):
            curve([(x-.09+i*.08,.015,.18),(x-.05+i*.08,.015,.25),(x-.09+i*.08,.015,.32)],.008,'washi_glow',5,2)
    ring((-.45,.02,.52),.08,.012,'bamboo_tan',n=16,k=5); ring((.45,.02,.52),.08,.012,'bamboo_tan',n=16,k=5)
    finish('wave_noren_wall','靛蓝浮世绘海浪短挂帘','wall',mount='wall',price=470)


def onsen_wood_plaque():
    box((0,.02,.35),(.78,.10,.48),'hinoki',.035,seg=3)
    box((0,-.045,.35),(.58,.012,.24),'lacquer_red',.01)
    # raised stylized 湯 mark
    box((0,-.06,.35),(.34,.018,.035),'gold_antique',.004)
    box((-.13,-.06,.39),(.035,.018,.14),'gold_antique',.004)
    box((.13,-.06,.31),(.035,.018,.14),'gold_antique',.004)
    for x in (-.32,.32): ring((x,.02,.35),.05,.012,'bamboo_tan',n=14,k=5)
    finish('onsen_wood_plaque','实木烫印温泉汤字木牌','wall',mount='wall',price=390)


def shimenawa_wreath():
    ring((0,.03,.45),.36,.065,'straw',n=28,k=8)
    curve([(-.36,.03,.46),(-.22,.02,.55),(0,.02,.49),(.22,.02,.55),(.36,.03,.46)],.025,'straw',7,3)
    for x in (-.18,0,.18):
        box((x,-.01,.12),(.08,.025,.18),'washi_glow',.006)
    ring((-.09,-.01,.73),.10,.025,'lacquer_red',n=16,k=5)
    ring((.09,-.01,.73),.10,.025,'lacquer_red',n=16,k=5)
    rod((0,-.01,.70),(0,-.01,.78),.018,'gold_antique',n=7)
    finish('shimenawa_wreath','稻草编织注连绳红结挂饰','wall',mount='wall',price=510)


def circle_zen_art():
    ring((0,.04,.44),.43,.055,'bamboo_tan',FRONT,n=32,k=8)
    cyl((0,.035,.44),.37,.025,'stone_moss',28,rot=(pi/2,0,0))
    for r in (.10,.18,.27):
        ring((0,.015,.44),r,.009,'stone_moss',FRONT,n=28,k=5)
    curve([(-.30,.00,.34),(-.12,.00,.52),(.03,.00,.36),(.22,.00,.53),(.31,.00,.40)],.011,'bamboo_green',6,3)
    finish('circle_zen_art','竹框圆形枯山水浮雕壁饰','wall',mount='wall',price=560)


def wall_gold_fan():
    box((0,.03,.08),(.10,.08,.70),'walnut_dark',.012)
    for i in range(11):
        a=-.85+i*.17
        rod((0,.02,.08),(sin(a)*.58,.02,cos(a)*.58+.08),.014,'gold_antique',n=6)
    shape((0,.04,.37),[(-.57,0),(-.45,.30),(-.18,.48),(.15,.54),(.42,.40),(.57,0)],.028,'lacquer_red')
    for x in (-.27,0,.27): leaf((x,.01,.35),(x+.04,.01,.56),.08,'gold_antique')
    finish('wall_gold_fan','朱红金箔折叠大扇壁挂','wall',mount='wall',price=590)


def shoji_wall_sconce():
    box((0,.04,.40),(.72,.12,.70),'walnut_dark',.02)
    box((0,-.03,.40),(.59,.02,.57),'washi_glow',.006)
    for x in (-.18,0,.18): box((x,-.05,.40),(.018,.025,.57),'bamboo_tan',.004)
    for z in (.20,.40,.60): box((0,-.05,z),(.59,.025,.018),'bamboo_tan',.004)
    box((0,.13,.40),(.18,.08,.08),'walnut_dark',.012)
    finish('shoji_wall_sconce','木格和纸长方暖光壁灯','wall',mount='wall',price=540)

# Ceiling pieces 48-50, top of geometry is z=0

def round_paper_lantern():
    rod((0,0,-.05),(0,0,-.38),.018,'bamboo_tan',n=7)
    lathe((0,0,-.68),[(.05,0),(.26,-.10),(.37,-.26),(.38,-.43),(.25,-.60),(.06,-.70)],'washi_glow',24,aspect=1)
    for z in (-.22,-.40,-.58): ring((0,0,z),.34 if z==-0.40 else .29,.012,'lacquer_red',n=24,k=5)
    ring((0,0,-.71),.08,.018,'bamboo_tan',n=16,k=5)
    finish('round_paper_lantern','日式红白丸形和纸灯笼吊灯','lighting',mount='ceiling',price=640)


def furin_chime_cluster():
    rod((0,0,-.03),(0,0,-.34),.016,'bamboo_tan',n=7)
    box((0,0,-.37),(.32,.07,.05),'bamboo_tan',.012)
    for i,(x,y,c) in enumerate([(-.18,0,'sky'),(0,-.02,'pink'),(.18,.01,'porcelain_blue')]):
        lathe((x,y,-.58),[(.07,0),(.10,-.04),(.09,-.18),(.055,-.24)],c,14)
        rod((x,y,-.38),(x,y,-.72),.006,'gold_antique',n=5)
        shape((x,y,-.75),[(-.06,0),(0,-.06),(.06,0)],.012,'washi_glow')
    finish('furin_chime_cluster','彩绘玻璃夏日风铃串吊饰','decor',mount='ceiling',price=510)


def bamboo_hat_pendant():
    rod((0,0,-.03),(0,0,-.30),.018,'bamboo_tan',n=7)
    shape((0,0,-.57),[(-.47,0),(-.32,-.16),(0,-.23),(.32,-.16),(.47,0)],.28,'bamboo_tan')
    ring((0,0,-.60),.40,.018,'bamboo_green',n=28,k=5)
    for a in range(0,360,30):
        rod((0,0,-.43),(.39*cos(radians(a)),.39*sin(radians(a)),-.59),.009,'bamboo_green',n=5)
    box((0,0,-.62),(.12,.12,.04),'washi_glow',.012)
    finish('bamboo_hat_pendant','竹编斗笠形禅意编织吊灯','lighting',mount='ceiling',price=620)


def build():
    stepping_stone_rug(); bamboo_shelf(); tatami_zabuton_pair(); tokonoma_alcove(); onsen_basket_rack(); hibachi_brazier(); bamboo_grove_pot()
    matcha_whisk_set(); cast_iron_teapot(); jubako_bento(); sushi_boat(); ramen_bowl(); hanami_dango(); maneki_neko(); daruma_doll(); folding_fan_stand(); moss_jizo_mini(); sake_set(); onsen_bucket_towel(); incense_burner(); calligraphy_set(); origami_crane_dome(); koi_vase(); roasted_chestnuts(); andon_table_lamp()
    fuji_scroll(); wave_noren_wall(); onsen_wood_plaque(); shimenawa_wreath(); circle_zen_art(); wall_gold_fan(); shoji_wall_sconce()
    round_paper_lantern(); furin_chime_cluster(); bamboo_hat_pendant()
