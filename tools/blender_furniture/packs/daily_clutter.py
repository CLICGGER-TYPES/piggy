"""Daily clutter, a warm Animal Crossing household assortment."""
from math import pi, tau, sin, cos

SERIES_LABEL = '动森日常烟火杂货'

from kit import box, cyl, ball, rod, ring, lathe, shape, tube, curve, finish


def plank(x, y, z, sx, sy, sz, m='oak'):
    box((x, y, z), (sx, sy, sz), m, min(.035, min(sx, sy, sz)*.22))


def knob(x, y, z, m='gold', r=.055):
    ball((x, y, z), (r*2, r*1.1, r*2), m, n=10, k=6)


def label_strip(x, y, z, w, h, m='red'):
    box((x, y, z), (w, .025, h), m, .008)


def paper(x, y, z, sx, sz, m='white', tilt=0):
    box((x, y, z), (sx, .018, sz), m, .008, (0, tilt, 0))


def wood_frame(w, h, z, y=-.30, m='oak'):
    box((0, y, z+h/2), (w, .08, .08), m, .018)
    box((0, y, z-h/2), (w, .08, .08), m, .018)
    box((-w/2+.04, y, z), (.08, .08, h), m, .018)
    box((w/2-.04, y, z), (.08, .08, h), m, .018)


def shoe_rack():
    for z, w in ((.17,1.20),(.55,1.08),(.93,.96)):
        plank(0,0,z,w,.48,.10,'oak')
        for side in (-1,1): rod((side*w*.38,.12,z+.05),(side*w*.38,.12,z+.30),.025,'walnut')
    for x in (-.50,0,.50):
        rod((x,-.16,.06),(x,-.16,1.14),.034,'walnut')
    for x,m in ((-.32,'red'),(0,'mint'),(.32,'blue')):
        box((x,-.29,.22),(.28,.16,.10),m,.035)
        box((x,-.30,.29),(.25,.11,.09),'cream',.025)
    finish('shoe_rack','原木多层玄关换鞋与拖鞋架','storage','floor',support_top_y=1.00)


def air_purifier():
    box((0,0,.58),(.68,.52,1.16),'white',.12)
    box((0,-.28,.59),(.48,.025,.70),'ice',.025)
    box((0,-.30,.93),(.20,.03,.045),'mint',.015)
    for z in (.34,.43,.52): box((0,-.31,z),(.30,.025,.018),'silver',.006)
    cyl((0,-.30,1.05),.035,.018,'mint',16, (pi/2,0,0))
    finish('air_purifier','奶油白极简空气净化器','appliance','floor')


def water_dispenser():
    box((0,0,.47),(.62,.54,.82),'cream',.08)
    box((0,-.29,.63),(.48,.025,.18),'silver',.018)
    for x,m in ((-.11,'red'),(.11,'blue')): cyl((x,-.33,.70),.035,.035,m,14,(pi/2,0,0))
    cyl((0,0,1.15),.27,.42,'glass',24)
    cyl((0,0,1.37),.23,.05,'blue',24)
    cyl((0,0,1.40),.18,.07,'glass',20)
    rod((0,0,1.42),(0,0,1.58),.025,'silver')
    finish('water_dispenser','复古立式冰水热饮水机配水桶','appliance','floor')


def mini_fridge():
    box((0,0,.77),(.85,.70,1.54),'cream',.09)
    box((0,-.365,.78),(.72,.025,1.35),'white',.025)
    box((0,-.39,.79),(.055,.025,1.13),'silver',.012)
    for x,z in ((-.18,1.29),(.18,.48)):
        box((x,-.405,z),(.13,.018,.13),'mint',.02)
        knob(x,-.43,z,'gold',.025)
    box((-.15,-.42,1.42),(.16,.02,.035),'red',.008)
    finish('mini_fridge','迷你单门宿舍奶油色小冰箱','appliance','floor',support_top_y=1.54)


def pedal_trash():
    lathe((0,0,.55),[(.36,0),(.39,.08),(.34,.95),(.27,1.08)],'silver',24)
    box((0,-.03,1.12),(.72,.72,.10),'white',.04)
    box((0,-.38,.13),(.28,.12,.08),'silver',.02)
    rod((0,.22,1.18),(0,.22,1.34),.025,'silver')
    box((0,-.39,.82),(.38,.02,.12),'dark',.015)
    finish('pedal_trash_bin','经典翻盖脚踏不锈钢厨房垃圾桶','appliance','floor')


def luggage_set():
    box((-.30,0,.43),(.58,.42,.76),'rose',.10)
    box((-.30,-.23,.43),(.42,.025,.58),'pink',.025)
    rod((-.30,0,.82),(-.30,0,1.18),.022,'silver')
    box((-.30,0,1.20),(.34,.06,.07),'silver',.02)
    for x in (-.50,-.10): cyl((x,-.22,.08),.08,.04,'dark',16,(pi/2,0,0))
    box((.34,.02,.35),(.48,.34,.62),'blue',.08)
    box((.34,-.18,.43),(.30,.025,.38),'sky',.02)
    for x in (.16,.52): rod((x,.13,.68),(x,.13,.98),.018,'blue')
    box((.34,-.22,.72),(.16,.03,.07),'yellow',.01)
    finish('luggage_set','彩色轮滑行李箱与双肩旅行包','storage','floor')


def cat_tree():
    cyl((0,0,.055),.56,.11,'cocoa',24)
    cyl((0,0,.57),.10,1.05,'straw',16)
    cyl((-.35,.05,.35),.075,.56,'straw',14)
    box((0,0,1.15),(.68,.56,.12),'oak',.05)
    ball((0,0,1.36),(.66,.54,.30),'cream',n=16,k=8)
    cyl((-.35,.05,.68),.22,.13,'pink',20)
    for x,y in ((-.14,-.02),(.14,.02)): ring((x,y,.89),.11,.022,'moss')
    finish('cat_tree','温馨猫爬架与剑麻抓柱猫窝','pets','floor')


def city_bicycle():
    for x in (-.43,.43): ring((x,0,.37),.30,.028,'teal',n=24,k=8)
    rod((-.43,0,.37),(0,0,.55),.025,'red'); rod((0,0,.55),(.43,0,.37),.025,'red')
    rod((0,0,.55),(.11,0,.83),.025,'teal'); rod((.11,0,.83),(.32,0,.83),.022,'dark')
    rod((-.43,0,.37),(-.34,0,.82),.025,'red'); rod((-.34,0,.82),(-.15,0,.82),.022,'dark')
    box((-.26,-.02,.91),(.34,.25,.07),'oak',.03)
    cyl((.15,0,.74),.08,.03,'gold',16,(pi/2,0,0))
    finish('city_bicycle','复古双色城市通勤自行车架','transport','floor')


def standing_fan():
    cyl((0,0,.06),.42,.12,'mint',24)
    rod((0,0,.12),(0,0,1.25),.035,'silver')
    ring((0,0,1.37),.42,.035,'silver',n=24,k=8)
    cyl((0,0,1.37),.09,.12,'yellow',16,(pi/2,0,0))
    for i in range(5):
        a=i*tau/5; rod((0,0,1.37),(.34*cos(a),-.01,.34*sin(a)+1.37),.045,'mint')
    finish('standing_fan','复古站立式五叶薄荷电风扇','appliance','floor',interact='toggle_fan')


def umbrella_bucket():
    lathe((0,0,.34),[(.28,0),(.31,.08),(.26,.62),(.21,.70)],'white',20)
    for x,m in ((-.11,'red'),(0,'yellow'),(.11,'blue')): rod((x,0,.55),(x*.8,0,1.82),.027,m)
    for x,m in ((-.11,'red'),(0,'yellow'),(.11,'blue')):
        curve([(x*.8,0,1.82),(x*.8-.05,-.02,1.96),(x*.8+.03,-.02,2.02)],.025,m,6)
    finish('umbrella_bucket','陶瓷雨伞桶插彩虹长柄晴雨伞','entry','floor')


def robot_vacuum_dock():
    box((0,.08,.34),(.56,.24,.68),'white',.10)
    box((0,-.08,.35),(.42,.03,.42),'mint',.05)
    cyl((0,-.12,.18),.29,.10,'white',24,(pi/2,0,0))
    cyl((0,-.18,.19),.18,.02,'silver',20,(pi/2,0,0))
    box((0,.20,.85),(.28,.04,.10),'white',.025)
    finish('robot_vacuum_dock','极简白瓷圆润扫地机器人充电桩','appliance','floor')


def snack_cart():
    for z,w in ((.22,1.0),(.66,.88),(1.10,.76)):
        box((0,0,z),(w,.50,.10),'oak',.035)
        for x in (-w*.42,w*.42): rod((x,0,z),(x,0,z+.22),.025,'walnut')
    for x in (-.43,.43): rod((x,0,.18),(x,0,1.27),.03,'walnut')
    for x,m in ((-.28,'orange'),(0,'pink'),(.28,'mint')):
        box((x,-.23,.70),(.20,.10,.22),m,.03)
        ball((x,-.25,.88),(.12,.08,.11),'yellow')
    for x in (-.4,.4): cyl((x,-.02,.07),.09,.04,'dark',16,(pi/2,0,0))
    finish('snack_cart','原木三层滚轮零食杂物收纳推车','storage','floor',support_top_y=1.20)


def magazine_side_table():
    box((0,0,.82),(.74,.54,.10),'oak',.04)
    for x in (-.27,.27): rod((x,.17,.08),(x,.17,.78),.035,'walnut')
    box((0,.04,.42),(.56,.36,.08),'cane',.025)
    paper(-.16,-.22,.50,.28,.30,'blue',-.18); paper(.15,-.22,.50,.26,.34,'rose',.14)
    cyl((-.18,.08,.94),.13,.16,'white',16)
    cyl((-.18,.08,1.04),.09,.05,'green',16)
    finish('magazine_side_table','客厅落地式双层绿植与杂志边几','living','floor',support_top_y=.87)


def drying_clothes_rack():
    for x in (-.55,.55): rod((x,0,.07),(x,0,1.55),.03,'silver')
    rod((-.55,0,1.55),(.55,0,1.55),.03,'silver')
    rod((-.55,0,.07),(.55,0,.07),.025,'silver')
    box((-.12,-.04,1.12),(.50,.08,.70),'sky',.04)
    box((.37,-.04,1.04),(.35,.07,.48),'yellow',.035)
    rod((-.55,0,.07),(.55,0,1.55),.02,'silver')
    finish('drying_clothes_rack','折叠金属家用晾衣架挂衬衫','storage','floor')


def stick_vacuum():
    box((.24,.06,.08),(.42,.28,.14),'white',.05)
    rod((.24,.06,.18),(.24,.06,1.55),.045,'silver')
    box((.24,.06,1.02),(.25,.22,.42),'mint',.06)
    box((.24,-.07,1.18),(.18,.03,.18),'ice',.02)
    rod((.24,.06,1.55),(.10,.06,1.82),.04,'white')
    box((.24,-.04,.08),(.55,.38,.08),'blue',.03)
    finish('stick_vacuum','无线立式吸尘器与充电底座','appliance','floor')


def yoga_dumbbell_rack():
    cyl((0,0,.23),.30,.46,'teal',20)
    cyl((0,0,.47),.24,.06,'pink',20)
    for x in (-.52,.52):
        rod((x,0,.05),(x,0,.50),.025,'silver')
        for z in (.18,.38):
            ball((x,-.02,z),(.16,.16,.12),'pink')
            ball((x,-.02,z+.11),(.08,.08,.10),'rose')
    cyl((0,.02,.05),.31,.05,'mint',24)
    finish('yoga_dumbbell_rack','居家健身瑜伽垫桶与粉色哑铃架','leisure','floor')


def cardboard_boxes():
    box((-.30,.03,.27),(.65,.55,.54),'linen',.04)
    box((.29,.02,.23),(.55,.48,.46),'honey',.035)
    box((0,-.02,.73),(.62,.48,.40),'oak',.035)
    for x in (-.30,.29,0): box((x,-.27,.29 if x else .74),(.04,.02,.42),'cocoa',.008)
    for x,z in ((-.45,.56),(.40,.50),(.12,.92)): label_strip(x,-.30,z,.16,.08,'red')
    finish('cardboard_boxes','实木可折叠快递箱与搬家纸箱堆','storage','floor',support_top_y=.95)


def pet_feeding_station():
    box((0,0,.20),(.92,.48,.18),'oak',.06)
    box((0,.12,.52),(.72,.16,.66),'cream',.04)
    cyl((-.25,-.26,.34),.17,.12,'teal',20)
    cyl((.25,-.26,.34),.17,.12,'pink',20)
    cyl((0,.20,.84),.22,.35,'honey',20)
    cyl((0,.20,1.04),.18,.06,'cream',20)
    ball((0,.20,1.14),(.18,.18,.12),'red')
    finish('pet_feeding_station','宠物食盆支架与胖狗粮储藏桶','pets','floor')


def welcome_doormat():
    box((0,0,.045),(1.35,.72,.09),'cocoa',.08)
    box((0,-.02,.095),(1.18,.58,.025),'linen',.02)
    for x in (-.38,-.13,.13,.38): box((x,-.31,.12),(.16,.03,.025),'gold',.006)
    for x in (-.32,-.10,.12,.34): box((x,.28,.12),(.12,.03,.025),'rose',.006)
    finish('welcome_doormat','温馨欢迎回家英文玄关蹭脚垫','entry','floor')


def appliance_cabinet():
    box((0,0,.78),(1.20,.62,1.56),'walnut',.06)
    for x in (-.30,.30):
        box((x,-.33,.84),(.50,.035,1.24),'cream',.025)
        box((x,-.36,1.03),(.38,.02,.36),'dark',.02)
        box((x,-.37,.52),(.38,.02,.30),'silver',.02)
        knob(x,-.40,1.40,'gold',.03)
    box((0,-.35,.18),(1.0,.05,.08),'oak',.02)
    finish('appliance_cabinet','复古双开门微波炉烤箱一体柜','appliance','floor',support_top_y=1.56)


def folding_camp_chair():
    for x in (-.34,.34):
        rod((x,0,.08),(x,0,1.10),.025,'walnut')
        rod((x,0,.08),(x,-.36,.50),.025,'walnut')
    rod((-.34,0,1.10),(.34,0,1.10),.025,'walnut')
    box((0,-.10,.62),(.68,.42,.08),'teal',.035)
    box((0,.08,1.02),(.68,.08,.62),'mint',.035)
    finish('folding_camp_chair','阳台折叠木质露营休闲靠背椅','leisure','floor')


def shopping_basket_stand():
    rod((-.42,0,.06),(-.42,0,1.18),.028,'silver'); rod((.42,0,.06),(.42,0,1.18),.028,'silver')
    box((0,0,.55),(.82,.58,.08),'red',.035)
    for z in (.20,.42,.64,.86): rod((-.39,-.30,z),(.39,-.30,z),.018,'silver')
    for x in (-.28,0,.28): rod((x,-.30,.18),(x,-.30,.90),.014,'silver')
    box((0,0,1.14),(.50,.30,.08),'blue',.025)
    rod((-.22,0,1.20),(.22,0,1.20),.02,'silver')
    finish('shopping_basket_stand','复古手推超市购物蓝铁丝筐车','storage','floor')


def rice_cooker():
    cyl((0,0,.18),.34,.36,'cream',24)
    cyl((0,0,.38),.28,.04,'white',24)
    box((0,-.32,.19),(.28,.025,.10),'mint',.015)
    knob(0,-.34,.36,'gold',.04)
    ring((0,0,.39),.27,.018,'silver',n=24,k=6)
    finish('rice_cooker','奶油白圆润智能微压电饭煲','kitchen','tabletop')


def retro_microwave():
    box((0,0,.34),(.78,.56,.55),'mint',.08)
    box((0,-.30,.36),(.54,.025,.34),'glass',.025)
    for z in (.20,.31,.42): box((.28,-.33,z),(.08,.025,.035),'yellow',.008)
    cyl((.28,-.36,.53),.045,.02,'gold',16,(pi/2,0,0))
    finish('retro_microwave','薄荷绿复古旋转按钮微波炉','kitchen','tabletop')


def fruit_blender():
    cyl((0,0,.12),.30,.24,'white',20)
    lathe((0,0,.40),[(.25,0),(.28,.10),(.23,.48),(.17,.58)],'glass',20)
    cyl((0,0,.70),.19,.05,'white',20)
    ball((-.08,-.20,.43),(.10,.10,.12),'orange'); ball((.10,-.18,.50),(.10,.10,.12),'berry')
    finish('fruit_blender','透明玻璃杯破壁果汁料理机','kitchen','tabletop')


def toaster_oven():
    box((0,0,.28),(.82,.54,.56),'cream',.07)
    box((0,-.29,.30),(.58,.025,.34),'glass',.02)
    box((.26,-.32,.50),(.12,.035,.05),'gold',.01)
    for x in (-.25,-.08): box((x,-.32,.50),(.08,.025,.04),'red',.008)
    for x in (-.22,.0,.22): box((x,-.30,.20),(.16,.02,.03),'pastry',.006)
    finish('toaster_oven','奶油色便携小烤箱配烤吐司','kitchen','tabletop')


def lunch_bento():
    box((0,0,.20),(.72,.48,.34),'pink',.06)
    box((0,0,.39),(.68,.44,.07),'cream',.035)
    box((0,-.25,.20),(.12,.03,.17),'mint',.01)
    ball((-.20,-.18,.24),(.20,.16,.08),'white')
    ball((.12,-.17,.24),(.14,.12,.07),'rose')
    box((.22,.14,.24),(.20,.13,.06),'green',.015)
    finish('lunch_bento','热气腾腾双层便携可爱便当盒','kitchen','tabletop')


def cup_noodles():
    lathe((0,0,.25),[(.25,0),(.29,.06),(.25,.48)],'cream',20)
    cyl((0,0,.51),.27,.04,'red',20)
    rod((0,-.06,.54),(0,-.06,.86),.015,'silver')
    ring((0,-.06,.86),.09,.016,'silver',n=16,k=6)
    box((-.17,-.27,.28),(.12,.02,.08),'yellow',.01)
    finish('cup_noodles','经典杯面泡面桶与盖压叉子','kitchen','tabletop')


def snack_assortment():
    box((-.22,0,.18),(.35,.28,.36),'orange',.04)
    box((.24,0,.17),(.33,.22,.34),'cocoa',.035)
    lathe((0,-.16,.12),[(.25,0),(.27,.05),(.24,.10)],'cream',20)
    for x in (-.29,-.19,.25): rod((x,-.20,.40),(x,-.20,.66),.012,'gold')
    ball((-.25,-.20,.68),(.12,.08,.10),'yellow'); ball((.23,-.18,.55),(.10,.08,.12),'berry')
    finish('snack_assortment','薯片袋巧克力棒与零食小碗盘','kitchen','tabletop')


def first_aid_kit():
    box((0,0,.24),(.78,.48,.42),'white',.06)
    box((0,-.26,.25),(.52,.025,.26),'red',.02)
    box((0,-.28,.25),(.28,.03,.07),'white',.008)
    box((0,-.28,.25),(.07,.03,.28),'white',.008)
    rod((-.20,0,.47),(.20,0,.47),.025,'silver')
    finish('first_aid_kit','红十字白色复古铁皮急救医药箱','utility','tabletop')


def tissue_box():
    box((0,0,.26),(.70,.46,.52),'cream',.08)
    box((0,-.24,.54),(.34,.02,.18),'white',.03)
    box((0,-.26,.62),(.24,.025,.12),'pink',.03)
    ball((-.22,-.27,.24),(.16,.05,.16),'pink'); ball((.22,-.27,.24),(.16,.05,.16),'pink')
    finish('tissue_box','奶油色抽取式可爱小猪纸巾盒','utility','tabletop')


def stationery_caddy():
    lathe((0,0,.24),[(.28,0),(.30,.06),(.27,.46)],'mint',20)
    for x,m in ((-.15,'red'),(0,'blue'),(.15,'yellow')):
        cyl((x,0,.56),.045,.42,m,12)
        ball((x,0,.79),(.09,.09,.18),m)
    cyl((.24,-.18,.25),.10,.08,'pink',16,(pi/2,0,0))
    ring((.24,-.19,.25),.07,.014,'white',n=16,k=6)
    finish('stationery_caddy','多格旋转桌面文具剪刀胶带筒','study','tabletop')


def switch_console():
    box((0,0,.13),(.70,.22,.12),'dark',.03)
    box((0,-.13,.30),(.52,.035,.34),'glass',.025)
    box((-.34,0,.18),(.12,.27,.22),'red',.03); box((.34,0,.18),(.12,.27,.22),'blue',.03)
    box((0,-.16,.32),(.12,.02,.10),'yellow',.01)
    finish('switch_console','红蓝手柄主机底座便携游戏机','leisure','tabletop')


def water_carafe_set():
    lathe((0,.06,.32),[(.20,0),(.22,.05),(.18,.55),(.12,.65)],'glass',20)
    cyl((0,.06,.68),.13,.04,'silver',20)
    curve([(0,.27,.58),(.20,.35,.70),(.28,.20,.45)],.018,'silver',6)
    for x,m in ((-.30,'pink'),(.30,'mint')):
        cyl((x,0,.20),.14,.30,'glass',20)
        cyl((x,0,.35),.12,.03,m,20)
    finish('water_carafe_set','透明玻璃保温水壶与双彩水杯','kitchen','tabletop')


def instant_camera():
    box((0,0,.30),(.62,.33,.46),'yellow',.05)
    box((0,-.19,.35),(.35,.02,.22),'dark',.02)
    cyl((-.18,-.21,.51),.07,.03,'silver',16,(pi/2,0,0))
    box((.18,-.21,.46),(.08,.02,.08),'red',.01)
    for i,(x,z,m) in enumerate(((-.25,.10,'pink'),(-.08,.08,'sky'),(.10,.11,'mint'))):
        paper(x,-.24,z,.20,.25,m,(-.12+i*.1))
    finish('instant_camera','复古拍立得相机与相纸照片叠','study','tabletop')


def journal_thermos():
    box((-.20,0,.30),(.40,.10,.56),'lilac',.04)
    box((-.20,-.08,.30),(.28,.02,.40),'white',.015)
    cyl((.28,0,.33),.14,.48,'mint',20)
    cyl((.28,0,.60),.12,.05,'gold',20)
    rod((.20,-.14,.33),(.34,-.14,.33),.012,'rose')
    finish('journal_thermos','卡通手账本钢笔与咖啡保温杯','study','tabletop')


def piggy_coin_bank():
    ball((0,0,.30),(.62,.48,.52),'pink',n=20,k=10)
    ball((0,-.22,.35),(.30,.08,.20),'blush')
    for x in (-.18,.18): ball((x,-.23,.58),(.08,.06,.08),'dark')
    for x in (-.22,.22): cyl((x,0,.08),.10,.06,'rose',16)
    box((0,-.02,.60),(.18,.025,.035),'gold',.01)
    ball((0,0,.72),(.18,.18,.18),'pink')
    finish('piggy_coin_bank','陶瓷招财小猪零钱存钱罐','decor','tabletop')


def pizza_box():
    box((0,0,.18),(.82,.70,.24),'red',.045)
    box((0,.30,.44),(.82,.08,.50),'cream',.03,(.45,0,0))
    cyl((0,-.01,.34),.28,.03,'pastry',20)
    for x,y in ((-.12,-.10),(.12,-.02),(.02,.14)): ball((x,y,.37),(.07,.04,.05),'rose')
    finish('pizza_box','彩色外卖披萨方盒半开露披萨','kitchen','tabletop')


def desk_mini_fan():
    box((0,0,.08),(.42,.28,.16),'white',.04)
    rod((0,0,.15),(0,0,.52),.025,'silver')
    ring((0,0,.64),.27,.028,'mint',n=20,k=7)
    cyl((0,-.01,.64),.07,.08,'yellow',16,(pi/2,0,0))
    for i in range(4):
        a=i*tau/4; rod((0,-.02,.64),(.20*cos(a),-.02,.64+.20*sin(a)),.025,'sky')
    finish('desk_mini_fan','迷你桌面空气循环小风扇','appliance','tabletop')


def breakfast_skillet():
    cyl((0,0,.10),.34,.12,'dark',24)
    rod((.27,0,.11),(.72,0,.11),.06,'dark')
    ball((-.10,-.02,.18),(.28,.18,.04),'white'); ball((-.10,-.02,.20),(.10,.08,.04),'yellow')
    box((.18,-.18,.18),(.20,.10,.04),'rose',.02)
    box((-.02,.24,.18),(.18,.10,.04),'pastry',.02)
    finish('breakfast_skillet','平底煎锅与荷包蛋培根早餐盘','kitchen','tabletop')


def wall_ac_unit():
    box((0,-.14,.42),(1.18,.22,.38),'white',.08)
    box((0,-.27,.36),(.82,.025,.08),'ice',.02)
    for x in (-.30,-.18,-.06,.06,.18,.30): box((x,-.30,.36),(.05,.02,.025),'sky',.006)
    cyl((.42,-.28,.52),.035,.02,'mint',14,(pi/2,0,0))
    finish('wall_ac_unit','极简白壁挂式变频空调室内机','appliance','wall')


def cork_pinboard():
    box((0,-.06,.52),(1.18,.12,.86),'cane',.05)
    wood_frame(1.22,.90,.52,-.14,'oak')
    for x,z,m in ((-.36,.72,'pink'),(-.08,.38,'sky'),(.24,.70,'yellow'),(.38,.35,'mint'),(-.30,.42,'white')):
        paper(x,-.23,z,.22,.17,m,(x*.2))
        ball((x,-.26,z),(.04,.03,.04),'red')
    finish('cork_pinboard','原木软木板贴满拍立得与便签','study','wall')


def entry_key_rack():
    box((0,-.06,.42),(.98,.12,.60),'oak',.05)
    for x in (-.32,0,.32):
        rod((x,-.16,.30),(x,-.30,.30),.025,'gold')
        ball((x,-.32,.30),(.10,.04,.08),'gold')
    box((-.28,-.20,.68),(.30,.04,.08),'dark',.015)
    ring((.30,-.20,.64),.10,.018,'gold',n=18,k=6)
    finish('entry_key_rack','玄关木质钥匙挂钩与墨镜壁架','entry','wall')


def wall_calendar():
    box((0,-.08,.56),(.64,.10,.88),'cream',.04)
    box((0,-.15,.72),(.55,.02,.48),'white',.02)
    for x in (-.20,0,.20):
        for z in (.57,.70,.83): box((x,-.17,z),(.10,.015,.025),'red' if (x==0 and z==.70) else 'blue',.005)
    rod((0,-.20,1.13),(.30,-.20,1.13),.015,'red')
    curve([(.30,-.20,1.13),(.40,-.25,1.08),(.34,-.25,.98)],.012,'red',6)
    finish('wall_calendar','温馨日历撕页挂历与红笔','study','wall')


def intercom_thermostat():
    box((-.23,-.08,.52),(.42,.12,.66),'white',.04)
    box((-.23,-.16,.62),(.25,.02,.30),'dark',.02)
    box((.28,-.08,.52),(.34,.12,.58),'cream',.04)
    box((.28,-.16,.57),(.22,.02,.16),'sky',.02)
    cyl((.28,-.18,.40),.06,.02,'red',14,(pi/2,0,0))
    finish('intercom_thermostat','复古挂墙对讲门铃与温湿度计','utility','wall')


def wall_magazine_rack():
    box((0,-.08,.46),(.88,.10,.08),'dark',.03)
    for x in (-.34,0,.34):
        rod((x,-.14,.43),(x,-.32,.10),.022,'silver')
        paper(x,-.34,.34,.25,.42,'red' if x<0 else 'blue',x*.1)
    box((0,-.10,.82),(.84,.08,.08),'silver',.025)
    finish('wall_magazine_rack','铁艺网格杂志架壁挂期刊袋','storage','wall')


def minimal_sconce():
    box((0,-.05,.42),(.52,.12,.62),'white',.12)
    box((0,-.16,.42),(.34,.025,.42),'glow',.08)
    rod((-.16,-.20,.42),(.16,-.20,.42),.018,'gold')
    finish('minimal_sconce','简约奶白圆角方形走廊小壁灯','lighting','wall',interact='toggle_light')


def flush_ceiling_light():
    cyl((0,0,-.08),.58,.16,'white',28)
    cyl((0,0,-.18),.44,.05,'glow',28)
    ring((0,0,-.22),.46,.025,'gold',n=28,k=6)
    for x,y in ((-.18,-.12),(.16,-.10),(-.10,.14),(.20,.13)):
        ball((x,y,-.25),(.06,.06,.04),'sky')
    finish('flush_ceiling_light','极简奶油圆盘星空柔和吸顶灯','lighting','ceiling',interact='toggle_light')


def track_spotlight():
    box((0,0,-.08),(1.20,.12,.12),'white',.03)
    for x in (-.40,0,.40):
        rod((x,0,-.12),(x,0,-.34),.022,'silver')
        cyl((x,0,-.43),.11,.20,'white',18)
        cyl((x,-.01,-.55),.07,.02,'glow',18)
    finish('track_spotlight','现代双轨三头可调角度白色射灯','lighting','ceiling',interact='toggle_light')


def origami_house_lamp():
    shape((0,0,-.58),[(-.46,0),(-.46,.50),(0,.92),(.46,.50),(.46,0)],.52,'linen')
    shape((0,-.28,-.58),[(-.38,0),(-.38,.42),(0,.72),(.38,.42),(.38,0)],.03,'glow')
    ring((0,0,-.58),.34,.018,'gold',n=24,k=6)
    rod((-.34,0,-.58),(.34,0,-.58),.014,'oak')
    rod((-.24,-.12,-.30),(.24,-.12,-.30),.014,'oak')
    rod((0,0,-.02),(0,0,-.24),.025,'oak')
    box((0,0,-.67),(.12,.12,.05),'gold',.015)
    finish('origami_house_lamp','温馨小木屋造型纸艺折纸吊灯','lighting','ceiling',interact='toggle_light')


def build():
    shoe_rack(); air_purifier(); water_dispenser(); mini_fridge(); pedal_trash(); luggage_set(); cat_tree(); city_bicycle(); standing_fan(); umbrella_bucket(); robot_vacuum_dock(); snack_cart(); magazine_side_table(); drying_clothes_rack(); stick_vacuum(); yoga_dumbbell_rack(); cardboard_boxes(); pet_feeding_station(); welcome_doormat(); appliance_cabinet(); folding_camp_chair(); shopping_basket_stand()
    rice_cooker(); retro_microwave(); fruit_blender(); toaster_oven(); lunch_bento(); cup_noodles(); snack_assortment(); first_aid_kit(); tissue_box(); stationery_caddy(); switch_console(); water_carafe_set(); instant_camera(); journal_thermos(); piggy_coin_bank(); pizza_box(); desk_mini_fan(); breakfast_skillet()
    wall_ac_unit(); cork_pinboard(); entry_key_rack(); wall_calendar(); intercom_thermostat(); wall_magazine_rack(); minimal_sconce()
    flush_ceiling_light(); track_spotlight(); origami_house_lamp()
