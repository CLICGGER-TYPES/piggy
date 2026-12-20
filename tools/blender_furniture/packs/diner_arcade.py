"""American retro diner and basement arcade furniture, 50 sculpted props."""
from math import sin, cos, pi, tau

SERIES_LABEL = '美式复古餐厅与地下室街机'

from kit import box, ball, cyl, lathe, ring, rod, tube, curve, shape, arch, star, heart, finish

FRONT = (pi/2, 0, 0)
SIDES = (-1, 1)


def diner_booth_sofa():
    box((0,0,.10),(1.72,.82,.20),'diner_red',.08)
    box((0,.19,.34),(1.62,.24,.42),'diner_red',.11)
    box((0,.31,.73),(1.68,.18,.76),'diner_cream',.09)
    for x in (-.52,0,.52):
        box((x,-.25,.39),(.47,.40,.28),'diner_red',.12)
        box((x,-.27,.66),(.43,.06,.16),'diner_cream',.035)
    rod((-.79,-.39,.16),(.79,-.39,.16),.025,'chrome',n=10)
    finish('diner_booth_sofa','红白条纹复古卡座沙发','living','floor',price=1800,interact='sit')


def diner_corner_booth():
    box((0,0,.10),(1.56,1.22,.20),'diner_red',.08)
    box((-.50,.27,.41),(.58,.67,.50),'diner_red',.12)
    box((.47,.27,.41),(.58,.67,.50),'diner_red',.12)
    box((-.49,.42,.82),(.60,.18,.72),'diner_cream',.10)
    box((.49,.42,.82),(.60,.18,.72),'diner_cream',.10)
    curve([(-.77,-.35,.42),(-.52,-.55,.33),(0,-.60,.29),(.52,-.55,.33),(.77,-.35,.42)],.055,'chrome',8,3)
    finish('diner_corner_booth','弧形角落红皮卡座','living','floor',price=2050,interact='sit')


def diner_chrome_table():
    cyl((0,0,.56),.57,.10,'diner_cream',32)
    ring((0,0,.62),.54,.035,'chrome',n=32)
    lathe((0,0,0),[(.22,0),(.26,.08),(.14,.17),(.11,.47),(.18,.52)],'chrome',24)
    cyl((0,0,.03),.31,.06,'diner_red',24)
    finish('diner_chrome_table','镀铬圆边美式餐桌','table','floor',price=980,support_top_y=.61)


def diner_bar_stool():
    cyl((0,0,.07),.28,.14,'chrome',24)
    lathe((0,0,.43),[(.07,0),(.08,.07),(.10,.33),(.14,.42),(.29,.45)],'chrome',20)
    ball((0,0,.55),(.48,.48,.20),'leather_red',n=20,k=8)
    ring((0,0,.30),.20,.022,'chrome',n=20)
    finish('diner_bar_stool','红皮旋转高脚吧凳','seating','floor',price=620,interact='sit')


def diner_bar_counter():
    box((0,0,.57),(2.15,.58,1.14),'diner_red',.08)
    box((0,-.34,.63),(2.28,.12,1.26),'diner_cream',.045)
    box((0,-.39,1.20),(2.30,.70,.12),'chrome',.035)
    for x in (-.75,0,.75):
        box((x,-.34,.55),(.54,.045,.72),'diner_teal',.025)
        ring((x,-.38,.55),.17,.018,'chrome',n=20)
    rod((-1.00,-.48,.13),(1.00,-.48,.13),.025,'chrome',n=10)
    finish('diner_bar_counter','长条复古镀铬吧台柜','storage','floor',price=2300,support_top_y=1.26)


def diner_jukebox():
    box((0,0,.25),(.72,.38,.50),'diner_red',.07)
    arch((0,-.01,.51),.70,1.18,.34,'diner_red',.055)
    cyl((0,-.20,.75),.24,.035,'diner_teal',24,FRONT)
    ring((0,-.225,.75),.25,.025,'neon_pink',FRONT,n=24)
    for x in (-.20,0,.20): rod((x,-.24,.28),(x,-.24,.92),.018,'chrome',n=8)
    ring((0,-.25,.95),.23,.018,'neon_cyan',FRONT,n=24)
    finish('diner_jukebox','经典拱顶霓虹点唱机','music','floor',price=1980,interact='play_music')


def diner_arcade_cabinet():
    box((0,0,.74),(.70,.58,1.48),'arcade_purple',.07)
    box((0,-.33,1.23),(.60,.07,.54),'checker_black',.03,(-.20,0,0))
    box((0,-.37,1.28),(.49,.025,.39),'neon_cyan',.02,(-.20,0,0))
    box((0,-.34,.73),(.57,.08,.23),'diner_red',.035)
    cyl((-.15,-.41,.82),.045,.10,'neon_yellow',10,FRONT)
    for x in (-.07,.08): cyl((x,-.41,.76),.038,.022,'neon_pink',12,FRONT)
    box((0,-.02,1.55),(.74,.61,.14),'neon_pink',.04)
    shape((-.22,-.34,1.59),[(0,.09),(.15,0),(0,-.09),(-.15,0)],.02,'neon_yellow',FRONT)
    finish('diner_arcade_cabinet','立式复古像素街机','arcade','floor',price=1700,interact='play_game')


def diner_pinball_machine():
    box((0,0,.43),(1.08,.62,.86),'arcade_purple',.08,(-.22,0,0))
    box((0,-.34,.79),(1.02,.04,.62),'glass',.025,(-.22,0,0))
    box((0,-.37,.49),(.92,.07,.12),'diner_red',.03)
    for x in (-.30,0,.30):
        cyl((x,-.40,.83),.07,.035,('neon_cyan','neon_yellow','neon_pink')[int((x+.3)*5)%3],16,FRONT)
    for x in (-.31,.31):
        rod((x,-.40,.59),(x*.6,-.40,.75),.025,'chrome',n=8)
    ring((0,-.40,1.08),.14,.018,'neon_pink',FRONT,n=18)
    finish('diner_pinball_machine','复古霓虹弹珠机台','arcade','floor',price=1850,interact='play_game')


def diner_pool_table():
    box((0,0,.43),(1.72,.98,.86),'oak',.10)
    box((0,0,.89),(1.53,.78,.08),'felt_green',.035)
    ring((0,0,.91),.67,.018,'diner_cream',n=32)
    for x in (-.69,.69):
        for y in (-.32,.32): cyl((x,y,.93),.075,.10,'checker_black',16)
    for x in (-.69,.69): cyl((x,0,.93),.07,.10,'checker_black',16)
    for i in range(6): ball((-.33+i*.13,.04,.99),(.10,.10,.10),('diner_red','neon_yellow','neon_cyan','diner_cream','arcade_purple','leather_red')[i])
    rod((-.55,-.48,1.07),(.58,.34,1.12),.018,'oak',n=8)
    finish('diner_pool_table','绿绒美式台球桌','arcade','floor',price=2200,support_top_y=.94)


def diner_foosball_table():
    box((0,0,.53),(1.55,.72,1.06),'oak',.07)
    box((0,0,1.05),(1.33,.56,.07),'felt_green',.025)
    for x in (-.48,0,.48):
        rod((x,-.48,1.22),(x,.48,1.22),.018,'chrome',n=8)
        for y in (-.25,0,.25): ball((x,y,1.25),(.09,.09,.25),'diner_red' if int((y+.25)*10)%2 else 'diner_cream')
    for y in (-.28,.28): box((0,y,.22),(1.35,.08,.16),'diner_red',.025)
    finish('diner_foosball_table','双人桌上足球机','arcade','floor',price=1680,interact='play_game')


def diner_retro_fridge():
    box((0,0,.88),(.82,.72,1.76),'diner_teal',.12)
    box((0,-.37,1.18),(.72,.035,.93),'diner_cream',.06)
    box((0,-.37,.49),(.72,.035,.34),'diner_cream',.06)
    rod((-.28,-.42,.98),(-.28,-.42,1.47),.018,'chrome',n=8)
    rod((-.28,-.42,.30),(-.28,-.42,.60),.018,'chrome',n=8)
    ring((.24,-.40,1.37),.10,.018,'neon_pink',FRONT,n=18)
    finish('diner_retro_fridge','薄荷圆角双门复古冰箱','kitchen','floor',price=1460)


def diner_soda_vending():
    box((0,0,.82),(.72,.52,1.64),'diner_red',.06)
    box((0,-.29,1.12),(.58,.025,.73),'glass',.018)
    for z,m in ((.89,'diner_cream'),(1.08,'neon_cyan'),(1.27,'diner_cream')):
        box((0,-.32,z),(.48,.02,.12),m,.018)
        for x in (-.18,0,.18): cyl((x,-.34,z),.045,.025,('diner_red','neon_yellow','neon_pink')[int((x+.2)*8)%3],12,FRONT)
    cyl((-.25,-.35,.48),.07,.025,'chrome',12,FRONT)
    box((.23,-.34,.45),(.18,.03,.12),'checker_black',.02)
    finish('diner_soda_vending','投币复古可乐贩卖机','kitchen','floor',price=1320)


def diner_popcorn_cart():
    box((0,0,.58),(1.18,.55,.16),'diner_red',.04)
    for x in (-.45,.45): cyl((x,.0,.30),.28,.10,'checker_black',24,(0,pi/2,0))
    box((0,0,1.05),(.85,.46,.82),'glass',.035)
    box((0,0,1.51),(.96,.56,.10),'diner_red',.03)
    for x in (-.38,-.13,.13,.38): box((x,0,1.52),(.16,.57,.07),'diner_cream',.02)
    rod((-.52,0,.62),(-.52,0,1.48),.018,'chrome',n=8)
    rod((.52,0,.62),(.52,0,1.48),.018,'chrome',n=8)
    finish('diner_popcorn_cart','红白顶棚爆米花推车','kitchen','floor',price=1280)


def diner_gas_pump():
    box((0,0,.67),(.58,.48,1.34),'diner_red',.08)
    arch((0,-.26,1.05),.48,.55,.05,'diner_cream',.035)
    cyl((0,-.31,1.11),.15,.025,'checker_black',16,FRONT)
    ring((0,-.33,1.11),.16,.018,'neon_yellow',FRONT,n=20)
    curve([(.22,-.28,.62),(.43,-.34,.90),(.35,-.33,1.20)],.018,'chrome',8,3)
    cyl((.34,-.33,.54),.06,.13,'diner_red',12,FRONT)
    finish('diner_gas_pump','复古红色加油泵立摆','display','floor',price=890)


def diner_bowling_rack():
    box((0,0,.55),(1.20,.46,1.10),'oak',.06)
    for z in (.32,.67,.98): box((0,-.27,z),(1.04,.05,.06),'chrome',.02)
    for i in range(5):
        x=-.42+i*.21
        ball((x,-.33,.30),(.17,.17,.25),'diner_cream',n=14,k=8)
        for y in (-.39,-.43): cyl((x,y,.37),.018,.03,'diner_red',10,FRONT)
    box((0,.02,1.20),(1.28,.52,.08),'diner_red',.03)
    finish('diner_bowling_rack','美式保龄球瓶展示架','display','floor',price=1120)


def diner_vinyl_console():
    box((0,0,.62),(1.34,.58,1.24),'oak',.08)
    box((0,-.32,.72),(1.12,.04,.63),'diner_red',.035)
    for x in (-.35,0,.35): ring((x,-.35,.72),.13,.02,'chrome',FRONT,n=18)
    box((0,-.31,1.34),(1.20,.08,.12),'diner_cream',.035)
    rod((-.48,-.37,1.40),(.48,-.37,1.40),.02,'chrome',n=8)
    finish('diner_vinyl_console','复古黑胶唱盘立柜','music','floor',price=1680,support_top_y=1.38)


def diner_tool_cabinet():
    box((0,0,.66),(.90,.55,1.32),'diner_red',.06)
    for i,z in enumerate((.26,.53,.80,1.07)):
        box((0,-.31,z),(.76,.06,.20),'diner_cream',.025)
        rod((-.10,-.36,z),(.10,-.36,z),.014,'chrome',n=8)
    for x in (-.30,.30): cyl((x,-.34,.08),.10,.06,'chrome',18,FRONT)
    box((0,0,1.38),(1.0,.62,.10),'chrome',.03)
    finish('diner_tool_cabinet','红色滚轮工具边柜','storage','floor',price=1240,support_top_y=1.43)


def diner_neon_mirror():
    box((0,.02,.78),(.12,.12,1.56),'diner_red',.035)
    arch((0,-.05,.86),.74,1.34,.05,'chrome',.04)
    box((0,-.12,.78),(.57,.035,1.18),'glass',.02)
    ring((0,-.15,.78),.35,.018,'neon_cyan',FRONT,n=24)
    finish('diner_neon_mirror','霓虹边框立式全身镜','decor','floor',price=1180)


def diner_checker_rug():
    box((0,0,.018),(1.75,1.10,.036),'diner_cream',.035)
    for i in range(7):
        for j in range(4):
            if (i+j)%2: box((-.75+i*.25,-.375+j*.25,.041),(.23,.23,.012),'checker_black',.008)
    for x in (-.84,.84): rod((x,-.48,.045),(x,.48,.045),.025,'diner_red',n=8)
    finish('diner_checker_rug','黑白棋盘格编织地毯','soft','floor',price=480)


def diner_club_armchair():
    box((0,0,.12),(.82,.72,.24),'leather_brown',.12)
    ball((0,.10,.57),(.74,.58,.73),'leather_brown',n=16,k=10)
    ball((0,-.27,.40),(.63,.22,.30),'leather_red',n=16,k=8)
    for x in (-.40,.40): ball((x,.06,.54),(.22,.65,.58),'leather_brown',n=14,k=9)
    for x in (-.28,.28): cyl((x,.18,.10),.06,.20,'oak',12)
    finish('diner_club_armchair','焦糖皮质单人俱乐部椅','seating','floor',price=970,interact='sit')


def diner_barrel_table():
    lathe((0,0,.42),[(.42,0),(.48,.08),(.46,.72),(.40,.82)],'oak',24)
    ring((0,0,.14),.45,.025,'chrome',n=24)
    ring((0,0,.69),.45,.025,'chrome',n=24)
    cyl((0,0,.87),.60,.10,'diner_cream',28)
    ring((0,0,.93),.56,.03,'chrome',n=28)
    for z in (.28,.48,.68): rod((-.39,0,z),(.39,0,z),.016,'diner_red',n=8)
    finish('diner_barrel_table','橡木酒桶吧台高桌','table','floor',price=1060,support_top_y=.93)


def diner_brick_fireplace():
    box((0,0,.68),(1.16,.46,1.36),'brick_warm',.045)
    arch((0,-.25,.62),.72,.86,.08,'brick_warm',.045)
    box((0,-.30,.26),(.58,.06,.28),'checker_black',.025)
    for x in (-.19,0,.19): ball((x,-.34,.32),(.15,.15,.22),'neon_yellow')
    box((0,0,1.42),(1.28,.55,.10),'diner_cream',.025)
    for x in (-.45,-.15,.15,.45): box((x,-.30,1.48),(.18,.04,.22),'brick_warm',.01)
    finish('diner_brick_fireplace','地下室红砖复古小壁炉','living','floor',price=1550)


def diner_cherry_milkshake():
    lathe((0,0,0),[(.14,0),(.16,.04),(.12,.33)],'chrome',20)
    cyl((0,0,.04),.17,.04,'diner_red',24)
    ball((0,0,.48),(.32,.32,.30),'diner_cream',n=16,k=8)
    curve([(-.13,-.02,.52),(-.04,-.07,.63),(.10,-.01,.55)],.018,'neon_pink',8,3)
    ball((0,-.02,.69),(.12,.12,.12),'diner_red')
    finish('diner_cherry_milkshake','樱桃奶油奶昔高脚杯','food','tabletop',price=260)


def diner_burger_fries():
    cyl((0,0,.10),.34,.12,'diner_red',20)
    for x in (-.22,-.11,0,.11,.22): box((x,0,.28),(.045,.045,.35),'pastry_golden',.01)
    ball((0,0,.48),(.62,.55,.18),'diner_red',n=16,k=7)
    box((0,0,.59),(.64,.57,.08),'neon_yellow',.03)
    ball((0,0,.70),(.65,.58,.26),'diner_cream',n=16,k=8)
    for x in (-.22,-.08,.08,.22): ball((x,-.22,.79),(.03,.02,.02),'pastry_golden',n=8,k=5)
    finish('diner_burger_fries','芝士汉堡与炸薯条红篮','food','tabletop',price=390)


def diner_condiment_caddy():
    box((0,0,.06),(.46,.24,.12),'chrome',.025)
    for x,m in ((-.15,'diner_red'),(0,'neon_yellow'),(.15,'diner_teal')):
        cyl((x,0,.24),.075,.28,m,18)
        ball((x,0,.40),(.14,.14,.08),'diner_cream')
    rod((-.21,0,.15),(-.21,0,.48),.018,'chrome',n=8)
    rod((.21,0,.15),(.21,0,.48),.018,'chrome',n=8)
    finish('diner_condiment_caddy','镀铬餐巾盒与番茄酱瓶组','table','tabletop',price=280)


def diner_gramophone():
    box((0,0,.14),(.52,.40,.28),'oak',.05)
    cyl((0,0,.30),.18,.05,'chrome',20)
    ring((0,0,.34),.16,.015,'checker_black',n=20)
    curve([(0,.10,.37),(.18,.12,.55),(.18,.08,.75)],.018,'chrome',8,3)
    lathe((.18,.08,.82),[(.05,0),(.18,.08),(.30,.25),(.12,.30)],'diner_red',24,aspect=.55)
    rod((-.18,-.20,.25),(-.18,-.20,.38),.018,'chrome',n=8)
    finish('diner_gramophone','大喇叭复古黑胶留声机','music','tabletop',price=780)


def diner_rotary_phone():
    box((0,0,.18),(.56,.38,.36),'leather_red',.07)
    ball((0,-.02,.40),(.54,.34,.24),'diner_red',n=16,k=8)
    ring((0,-.21,.40),.14,.025,'chrome',FRONT,n=20)
    for i in range(8):
        a=i*tau/8; cyl((.10*cos(a),-.24,.40+.10*sin(a)),.018,.025,'diner_cream',10,FRONT)
    curve([(-.18,.02,.48),(-.28,-.06,.66),(0,-.09,.65),(.20,.02,.48)],.035,'diner_red',8,3)
    finish('diner_rotary_phone','红壳复古拨盘台式电话','desk','tabletop',price=410)


def diner_retro_radio():
    box((0,0,.25),(.62,.27,.50),'diner_teal',.06)
    box((0,-.15,.30),(.42,.025,.22),'diner_cream',.02)
    ring((-.16,-.18,.30),.07,.015,'chrome',FRONT,n=16)
    ring((.16,-.18,.30),.07,.015,'chrome',FRONT,n=16)
    rod((-.22,-.18,.51),(.22,-.18,.51),.018,'chrome',n=8)
    for x in (-.20,-.06,.08,.22): cyl((x,-.19,.16),.018,.02,'neon_pink',10,FRONT)
    finish('diner_retro_radio','青绿复古桌面收音机','music','tabletop',price=350)


def diner_crt_mini_tv():
    box((0,0,.30),(.62,.42,.52),'diner_cream',.09)
    box((0,-.22,.34),(.45,.025,.30),'checker_black',.04)
    box((0,-.24,.35),(.36,.018,.22),'neon_cyan',.02)
    cyl((-.22,-.25,.17),.035,.025,'diner_red',10,FRONT)
    cyl((-.10,-.25,.17),.035,.025,'neon_yellow',10,FRONT)
    rod((-.18,.04,.57),(-.25,.05,.70),.012,'chrome',n=8)
    rod((.18,.04,.57),(.25,.05,.70),.012,'chrome',n=8)
    finish('diner_crt_mini_tv','老式弧面 CRT 小电视','arcade','tabletop',price=460)


def diner_gamepad_carts():
    box((0,0,.08),(.68,.42,.16),'diner_red',.04)
    for i,x in enumerate((-.22,0,.22)):
        box((x,0,.21),(.16,.25,.08),'diner_cream',.03)
        rod((x-.06,-.14,.25),(x+.06,-.14,.25),.014,'diner_red',n=8)
        box((x,.02,.34),(.14,.20,.035),('neon_cyan','neon_pink','neon_yellow')[i],.01)
        cyl((x-.03,-.10,.40),.018,.02,'chrome',8,FRONT)
    finish('diner_gamepad_carts','红白游戏手柄与卡带堆','arcade','tabletop',price=320)


def diner_gumball_mini():
    cyl((0,0,.09),.15,.18,'chrome',18)
    ball((0,0,.38),(.34,.34,.42),'glass',n=20,k=12)
    for i in range(8):
        a=i*tau/8; ball((.11*cos(a),-.12+.04*sin(a),.39+.12*sin(a)),(.055,.055,.055),('diner_red','neon_yellow','neon_cyan','neon_pink')[i%4])
    ring((0,0,.58),.17,.018,'diner_red',n=20)
    finish('diner_gumball_mini','投币迷你糖果扭蛋球','toy','tabletop',price=290)


def diner_neon_lamp():
    cyl((0,0,.04),.19,.08,'chrome',20)
    rod((0,0,.08),(0,0,.42),.025,'chrome',n=8)
    ring((0,0,.49),.22,.035,'neon_pink',n=28)
    ring((0,0,.49),.14,.022,'neon_cyan',n=24)
    cyl((0,0,.49),.05,.03,'neon_yellow',12)
    finish('diner_neon_lamp','霓虹圆环复古小台灯','light','tabletop',price=520,interact='toggle_light')


def diner_milkshake_mixer():
    box((0,0,.13),(.58,.38,.26),'chrome',.06)
    for x in (-.20,0,.20):
        cyl((x,0,.38),.09,.42,'diner_red' if x else 'diner_teal',18)
        ring((x,0,.61),.09,.018,'chrome',n=18)
        rod((x,0,.38),(x,-.12,.18),.015,'chrome',n=8)
    rod((-.26,.0,.30),(.26,.0,.30),.018,'diner_cream',n=8)
    finish('diner_milkshake_mixer','镀铬三头奶昔搅拌机','kitchen','tabletop',price=670)


def diner_club_sandwich():
    for z,m in ((.11,'diner_cream'),(.20,'diner_red'),(.29,'diner_cream'),(.38,'diner_teal')):
        box((0,0,z),(.48,.42,.10),m,.025)
    box((.29,0,.18),(.12,.34,.08),'diner_cream',.02)
    for x in (-.16,0,.16): cyl((x,-.26,.10),.045,.04,'diner_red',12,FRONT)
    finish('diner_club_sandwich','三明治铁盘配酸黄瓜','food','tabletop',price=360)


def diner_chrome_clock():
    cyl((0,0,.12),.24,.08,'chrome',24)
    ring((0,-.05,.18),.20,.025,'diner_red',FRONT,n=24)
    cyl((0,-.10,.18),.16,.018,'diner_cream',24,FRONT)
    rod((0,-.13,.18),(.10,-.13,.25),.012,'checker_black',n=8)
    rod((0,-.13,.18),(0,-.13,.09),.009,'checker_black',n=8)
    for i in range(12):
        a=i*tau/12; ball((.13*cos(a),-.13,.18+.13*sin(a)),(.018,.018,.018),'diner_red',n=8,k=5)
    finish('diner_chrome_clock','复古半圆镀铬桌面钟','decor','tabletop',price=300)


def diner_tin_car_model():
    box((0,0,.15),(.72,.34,.18),'diner_red',.07)
    box((0,.02,.30),(.43,.28,.16),'diner_cream',.04)
    for x in (-.25,.25): cyl((x,-.19,.12),.10,.06,'checker_black',18,(pi/2,0,0))
    box((0,-.18,.31),(.22,.02,.12),'neon_cyan',.01)
    rod((-.33,.18,.28),(.33,.18,.28),.012,'chrome',n=8)
    finish('diner_tin_car_model','复古红色铁皮敞篷车模','toy','tabletop',price=330)


def diner_cassette_player():
    box((0,0,.16),(.62,.37,.32),'diner_teal',.06)
    box((0,-.20,.21),(.36,.025,.18),'checker_black',.02)
    for x in (-.10,.10): ring((x,-.22,.30),.06,.015,'diner_cream',FRONT,n=16)
    for x in (-.22,.22): cyl((x,-.22,.13),.035,.025,'diner_red',10,FRONT)
    rod((-.18,.05,.35),(.18,.05,.35),.014,'chrome',n=8)
    finish('diner_cassette_player','怀旧磁带堆与随身听','music','tabletop',price=360)


def diner_soda_tray():
    box((0,0,.05),(.86,.56,.10),'chrome',.04)
    for x in (-.27,0,.27):
        cyl((x,0,.25),.12,.35,'glass',18)
        ring((x,0,.43),.115,.018,'diner_red',n=18)
        cyl((x,0,.46),.10,.025,'neon_yellow',18)
        rod((x-.02,0,.47),(x+.03,0,.65),.008,'diner_red',n=6)
    finish('diner_soda_tray','复古金属托盘汽水杯组','food','tabletop',price=410)


def diner_pool_balls_rack():
    shape((0,0,.06),[(-.34,0),(.34,0),(.24,.30),(-.24,.30)],.10,'oak')
    for row in range(3):
        for i in range(row+1):
            ball((-.10*row+.10*i,.08+.11*row,.17),(.12,.12,.12),('diner_red','neon_yellow','neon_cyan','diner_cream','arcade_purple')[row+i],n=12,k=7)
    finish('diner_pool_balls_rack','台球三角架与彩球盒','arcade','tabletop',price=300)


def diner_lollipop_jar():
    cyl((0,0,.06),.18,.12,'diner_red',20)
    ball((0,0,.38),(.40,.40,.58),'glass',n=20,k=12)
    for i in range(9):
        a=i*tau/9; rod((.13*cos(a),.13*sin(a),.23),(.13*cos(a),.13*sin(a),.50),.007,'diner_cream',n=6)
        ball((.13*cos(a),.13*sin(a),.53),(.12,.07,.12),('neon_pink','neon_yellow','neon_cyan')[i%3])
    ring((0,0,.68),.19,.018,'chrome',n=20)
    finish('diner_lollipop_jar','玻璃罐装彩虹棒棒糖','food','tabletop',price=330)


def diner_open_neon_sign():
    box((0,.02,0),(1.30,.10,.66),'diner_red',.04)
    # Hand-bent O, P and E tubes, each with a distinct neon color.
    ring((-.39,-.105,.02),.17,.026,'neon_cyan',FRONT,n=24)
    tube([(-.13,-.105,-.15),(-.13,-.105,.19),(.08,-.105,.19),(.15,-.105,.12),(.08,-.105,.04),(-.13,-.105,.04)],.027,'neon_pink',8)
    tube([(.25,-.105,-.15),(.25,-.105,.19),(.49,-.105,.19)],.027,'neon_yellow',8)
    tube([(.25,-.105,.02),(.45,-.105,.02)],.027,'neon_yellow',8)
    tube([(.25,-.105,-.15),(.49,-.105,-.15)],.027,'neon_yellow',8)
    rod((-.57,-.08,-.25),(.57,-.08,-.25),.018,'chrome',n=8)
    finish('diner_open_neon_sign','OPEN 发光霓虹灯牌','sign','wall',price=650)


def diner_arrow_marquee():
    shape((0,0,0),[(-.62,-.20),(.30,-.20),(.62,0),(.30,.20),(-.62,.20)],.10,'diner_red',FRONT)
    tube([(-.49,-.08,0),(-.22,-.08,.10),(.10,-.08,0),(.36,-.08,.10)],.025,'neon_yellow',8)
    for x in (-.40,-.12,.16,.44): ball((x,-.08,0),(.10,.05,.10),'neon_cyan')
    finish('diner_arrow_marquee','复古美式餐厅箭头灯牌','sign','wall',price=580)


def diner_vinyl_wall_trio():
    for x,m in ((-.42,'diner_red'),(0,'checker_black'),(.42,'arcade_purple')):
        ring((x,0,0),.28,.025,'chrome',FRONT,n=24)
        cyl((x,-.04,0),.23,.025,m,24,FRONT)
        ring((x,-.07,0),.08,.012,'neon_yellow',FRONT,n=18)
    rod((-.72,.02,0),(.72,.02,0),.018,'oak',n=8)
    finish('diner_vinyl_wall_trio','黑胶唱片三联墙饰','music','wall',price=470)


def diner_license_plates():
    box((0,.02,0),(1.12,.10,.62),'diner_cream',.03)
    for i,(x,z,m) in enumerate(((-.36,.17,'diner_red'),(0,.17,'neon_cyan'),(.36,.17,'diner_teal'),(-.18,-.17,'neon_yellow'),(.18,-.17,'arcade_purple'))):
        box((x,-.08,z),(.30,.03,.16),m,.012)
        rod((x-.09,-.10,z),(x+.09,-.10,z),.008,'chrome',n=6)
        for sx in (-.11,.11): cyl((x+sx,-.11,z+.045),.012,.012,'checker_black',8,FRONT)
    finish('diner_license_plates','复古车牌拼贴装饰板','decor','wall',price=520)


def diner_wall_clock():
    ring((0,0,0),.39,.05,'diner_red',FRONT,n=32)
    cyl((0,-.06,0),.32,.05,'diner_cream',28,FRONT)
    for i in range(12):
        a=i*tau/12; rod((0,-.10,0),(.25*cos(a),-.10,.25*sin(a)),.008,'chrome',n=6)
    rod((0,-.13,0),(.16,-.13,.10),.014,'checker_black',n=8)
    rod((0,-.13,0),(0,-.13,-.20),.010,'checker_black',n=8)
    ring((0,-.16,0),.08,.018,'neon_pink',FRONT,n=18)
    finish('diner_wall_clock','红框圆形霓虹餐厅挂钟','decor','wall',price=590)


def diner_dartboard():
    cyl((0,0,0),.42,.10,'oak',32,FRONT)
    cyl((0,-.07,0),.34,.035,'diner_red',28,FRONT)
    ring((0,-.10,0),.26,.026,'diner_cream',FRONT,n=28)
    ring((0,-.12,0),.12,.022,'neon_cyan',FRONT,n=20)
    for x,z,m in ((-.12,.08,'neon_yellow'),(.16,.12,'neon_pink'),(.08,-.17,'diner_red')):
        rod((x,-.16,z),(x+.10,-.16,z+.05),.012,'chrome',n=6)
        star((x+.12,-.16,z+.06),.035,.018,m,FRONT)
    finish('diner_dartboard','经典飞镖靶盘与飞镖','game','wall',price=560)


def diner_lightning_sconce():
    shape((0,0,0),[(-.18,.42),(.03,.10),(.30,.10),(-.04,-.42),(-.30,-.10),(-.52,-.10)],.08,'neon_yellow',FRONT)
    tube([(-.30,-.08,.30),(-.10,-.08,.08),(.10,-.08,.18),(.27,-.08,-.28)],.028,'neon_cyan',8)
    box((-.48,.03,0),(.10,.18,.28),'chrome',.02)
    ring((-.48,-.08,0),.08,.012,'diner_red',FRONT,n=20)
    ring((.22,-.08,.24),.06,.010,'neon_pink',FRONT,n=18)
    finish('diner_lightning_sconce','霓虹闪电造型发光壁灯','light','wall',price=610,interact='toggle_light')


def diner_tiffany_pendant():
    rod((0,0,.92),(0,0,.20),.018,'chrome',n=8)
    cyl((0,0,.12),.10,.06,'chrome',16)
    lathe((0,0,.0),[(.46,0),(.50,.08),(.39,.20),(.20,.29)],'diner_cream',24)
    for i,m in enumerate(('neon_cyan','neon_pink','neon_yellow','diner_teal')):
        a=i*tau/4; shape((.25*cos(a),.25*sin(a),.15),[(0,.10),(.08,0),(0,-.10),(-.08,0)],.03,m)
    ring((0,0,.03),.44,.025,'chrome',n=28)
    finish('diner_tiffany_pendant','蒂芙尼彩色玻璃圆吊灯','light','ceiling',price=920,interact='toggle_light')


def diner_pool_bar_lamp():
    rod((0,0,.98),(0,0,.76),.018,'chrome',n=8)
    rod((-.52,0,.78),(.52,0,.78),.018,'chrome',n=8)
    for x in (-.52,0,.52):
        rod((x,0,.78),(x,0,.48),.014,'chrome',n=8)
        lathe((x,0,.43),[(.20,0),(.25,.07),(.21,.18),(.12,.26)],'felt_green',20)
        ring((x,0,.42),.20,.02,'diner_cream',n=20)
    finish('diner_pool_bar_lamp','台球桌三头绿罩长吊灯','light','ceiling',price=980,interact='toggle_light')


def diner_enamel_pendant():
    rod((0,0,.98),(0,0,.26),.018,'chrome',n=8)
    cyl((0,0,.20),.10,.06,'chrome',16)
    lathe((0,0,.0),[(.42,0),(.48,.08),(.40,.21),(.18,.31)],'diner_red',24)
    ring((0,0,.04),.41,.025,'diner_cream',n=28)
    box((0,0,.15),(.18,.18,.06),'neon_yellow',.025)
    finish('diner_enamel_pendant','复古红白金属圆罩工业吊灯','light','ceiling',price=760,interact='toggle_light')


def build():
    diner_booth_sofa(); diner_corner_booth(); diner_chrome_table(); diner_bar_stool(); diner_bar_counter()
    diner_jukebox(); diner_arcade_cabinet(); diner_pinball_machine(); diner_pool_table(); diner_foosball_table()
    diner_retro_fridge(); diner_soda_vending(); diner_popcorn_cart(); diner_gas_pump(); diner_bowling_rack()
    diner_vinyl_console(); diner_tool_cabinet(); diner_neon_mirror(); diner_checker_rug(); diner_club_armchair()
    diner_barrel_table(); diner_brick_fireplace()
    diner_cherry_milkshake(); diner_burger_fries(); diner_condiment_caddy(); diner_gramophone(); diner_rotary_phone()
    diner_retro_radio(); diner_crt_mini_tv(); diner_gamepad_carts(); diner_gumball_mini(); diner_neon_lamp()
    diner_milkshake_mixer(); diner_club_sandwich(); diner_chrome_clock(); diner_tin_car_model(); diner_cassette_player()
    diner_soda_tray(); diner_pool_balls_rack(); diner_lollipop_jar()
    diner_open_neon_sign(); diner_arrow_marquee(); diner_vinyl_wall_trio(); diner_license_plates(); diner_wall_clock()
    diner_dartboard(); diner_lightning_sconce(); diner_tiffany_pendant(); diner_pool_bar_lamp(); diner_enamel_pendant()
