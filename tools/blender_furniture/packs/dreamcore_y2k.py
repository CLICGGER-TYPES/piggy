"""Y2K transparent jelly electronics and liminal dreamcore furniture, 50 sculpted props."""
from math import sin, cos, pi, tau

SERIES_LABEL = '千禧梦核与阈限奇观'
from kit import box, ball, cyl, lathe, ring, rod, tube, curve, shape, arch, star, heart, finish

FRONT = (pi/2, 0, 0)


def y2k_inflatable_sofa():
    box((0,0,.16),(1.85,.78,.32),'y2k_jelly_cyan',.14)
    ball((0,.18,.54),(1.72,.42,.62),'y2k_jelly_cyan',n=18,k=10)
    for x in (-.72,.72): ball((x,-.18,.48),(.32,.48,.58),'y2k_jelly_pink',n=14,k=9)
    curve([(-.78,-.40,.20),(-.40,-.46,.12),(0,-.47,.10),(.40,-.46,.12),(.78,-.40,.20)],.035,'y2k_silver',8,3)
    ring((0,-.05,.72),.22,.025,'liminal_glow',n=22)
    finish('y2k_inflatable_sofa','Y2K透明果冻蓝充气沙发','living','floor',price=2200,interact='sit')


def y2k_jelly_armchair():
    box((0,0,.14),(.92,.82,.28),'y2k_jelly_pink',.14)
    ball((0,.18,.55),(.88,.58,.82),'y2k_jelly_pink',n=16,k=10)
    ball((0,-.28,.42),(.70,.22,.35),'y2k_jelly_cyan',n=14,k=8)
    for x in (-.47,.47): ball((x,.05,.53),(.25,.70,.62),'y2k_jelly_pink',n=14,k=9)
    for x in (-.30,.30): cyl((x,.18,.10),.07,.20,'y2k_silver',12)
    ring((0,-.36,.70),.15,.022,'liminal_glow',FRONT,n=20)
    finish('y2k_jelly_armchair','透明果冻粉充气单人豆袋椅','seating','floor',price=1600,interact='sit')


def y2k_poolroom_stairs():
    box((0,.20,.08),(1.55,.82,.16),'pool_tile',.02)
    box((-.27,.04,.22),(1.05,.64,.28),'soap_foam',.025)
    box((-.02,.08,.43),(1.05,.56,.16),'pool_tile',.02)
    box((.26,.12,.64),(1.05,.48,.16),'soap_foam',.02)
    ring((0,-.34,.75),.26,.035,'liminal_glow',FRONT,n=24)
    for x in (-.50,.50): rod((x,.35,.10),(x,.35,.68),.025,'y2k_jelly_cyan',n=8)
    finish('y2k_poolroom_stairs','阈限泳池白瓷砖阶梯雕塑台','display','floor',price=1800,support_top_y=.80)


def y2k_liminal_pool_basin():
    lathe((0,0,.20),[(.86,0),(.90,.10),(.84,.28),(.72,.38)],'pool_tile',28)
    cyl((0,0,.40),.70,.05,'water_clear',32)
    ring((0,0,.43),.67,.028,'liminal_glow',n=28)
    for x in (-.42,0,.42):
        for y in (-.22,.22): ball((x,y,.47),(.12,.08,.035),'y2k_jelly_cyan',n=10,k=6)
    finish('y2k_liminal_pool_basin','泳池蓝格发光浅水倒影池','decor','floor',price=1450)


def y2k_void_doorframe():
    box((-.58,0,.72),(.18,.22,1.44),'soap_foam',.04)
    box((.58,0,.72),(.18,.22,1.44),'soap_foam',.04)
    box((0,0,1.42),(1.34,.22,.18),'pool_tile',.04)
    box((0,-.13,.76),(.90,.035,1.15),'astro_midnight',.02)
    arch((0,-.18,.77),.86,1.14,.035,'liminal_glow')
    ring((0,-.21,.80),.22,.018,'neon_cyan',FRONT,n=20)
    finish('y2k_void_doorframe','通往蓝天的独立虚空门框','display','floor',price=1900)


def y2k_eyeball_cloud_lamp():
    ball((0,0,.34),(1.08,.60,.38),'soap_foam',n=16,k=8)
    for x,y,z in ((-.42,0,.52),(0,.05,.58),(.40,0,.49)):
        ball((x,y,z),(.42,.32,.32),'soap_foam',n=14,k=8)
    ball((0,-.34,.66),(.34,.10,.34),'water_clear',n=14,k=8)
    ball((0,-.40,.66),(.15,.04,.18),'y2k_jelly_cyan',n=12,k=7)
    ring((0,-.43,.66),.16,.018,'liminal_glow',FRONT,n=18)
    rod((0,0,.12),(0,0,.31),.04,'y2k_silver',n=8)
    box((0,0,.08),(.38,.30,.16),'y2k_jelly_pink',.05)
    finish('y2k_eyeball_cloud_lamp','漂浮眼球白云奇观落地灯','light','floor',price=1700,interact='toggle_light')


def y2k_silver_pc_desk():
    box((0,0,.74),(1.72,.70,.12),'y2k_silver',.04)
    for x in (-.70,.70): rod((x,.22,.08),(x,.22,.70),.045,'chrome',n=10)
    box((0,.18,.38),(1.28,.10,.48),'y2k_jelly_cyan',.04)
    ring((0,-.38,.78),.20,.025,'neon_cyan',FRONT,n=22)
    box((0,-.39,.76),(.34,.03,.12),'y2k_jelly_pink',.015)
    for x in (-.52,-.34,-.16,.02,.20,.38): box((x,-.38,.83),(.13,.03,.025),'soap_foam',.005)
    finish('y2k_silver_pc_desk','Y2K银色曲线电脑桌','table','floor',price=2100,support_top_y=.82)


def y2k_crt_tv_tower():
    box((0,0,.10),(.82,.62,.20),'y2k_silver',.05)
    for i,z in enumerate((.52,1.00,1.48)):
        box((0,0,z),(.72,.48,.40),'y2k_silver',.08)
        box((0,-.27,z),(.55,.025,.25),('astro_midnight','neon_cyan','astro_midnight')[i],.02)
        ring((0,-.30,z),.14,.018,('liminal_glow','neon_pink','neon_cyan')[i],FRONT,n=20)
    rod((-.29,-.27,.25),(-.29,-.27,1.68),.018,'y2k_jelly_pink',n=8)
    rod((.29,-.27,.25),(.29,-.27,1.68),.018,'y2k_jelly_cyan',n=8)
    finish('y2k_crt_tv_tower','复古叠罗汉三台CRT监控电视塔','electronics','floor',price=2300)


def y2k_glow_vending_machine():
    box((0,0,.82),(.78,.58,1.64),'y2k_jelly_cyan',.08)
    box((0,-.31,1.08),(.60,.035,.88),'water_clear',.025)
    for z,m in ((.73,'neon_pink'),(.96,'neon_cyan'),(1.19,'liminal_glow')):
        box((0,-.34,z),(.50,.025,.13),m,.012)
        for x in (-.18,0,.18): cyl((x,-.36,z),.043,.025,'soap_foam',12,FRONT)
    cyl((-.27,-.35,.40),.07,.025,'y2k_silver',12,FRONT)
    ring((.22,-.36,.42),.07,.015,'neon_pink',FRONT,n=18)
    finish('y2k_glow_vending_machine','千禧发光冰蓝自动饮料贩卖机','kitchen','floor',price=1800)


def y2k_cd_tower_rack():
    cyl((0,0,.08),.34,.16,'y2k_silver',28)
    rod((0,0,.15),(0,0,1.46),.035,'chrome',n=10)
    for z in (.32,.58,.84,1.10,1.36):
        ring((0,0,z),.30,.028,'y2k_silver',n=24)
        for a,m in ((0,'neon_cyan'),(tau/3,'neon_pink'),(2*tau/3,'liminal_glow')):
            x,y=.24*cos(a),.24*sin(a); cyl((x,y,z),.10,.018,m,18)
    finish('y2k_cd_tower_rack','银色金属光盘塔CD旋转立架','storage','floor',price=1400)


def y2k_jelly_coffee_table():
    ball((0,0,.40),(1.50,.82,.18),'y2k_jelly_cyan',n=18,k=8)
    for x in (-.52,.52):
        for y in (-.22,.22): cyl((x,y,.20),.10,.34,'y2k_jelly_pink',14)
    ring((0,0,.51),.54,.025,'liminal_glow',n=26)
    box((0,-.31,.45),(.42,.035,.06),'water_clear',.01)
    finish('y2k_jelly_coffee_table','透明果冻青波浪形异形茶几','table','floor',price=1550,support_top_y=.51)


def y2k_liminal_grid_bed():
    box((0,0,.15),(1.85,1.02,.30),'pool_tile',.06)
    box((0,.34,.56),(1.82,.18,.84),'soap_foam',.05)
    box((0,-.10,.35),(1.58,.62,.08),'neon_yellow',.02)
    for x in (-.63,-.21,.21,.63):
        for y in (-.33,-.03,.27): box((x,y,.405),(.30,.20,.025),'soap_foam',.004)
    ring((.55,-.22,.65),.16,.022,'liminal_glow',FRONT,n=20)
    finish('y2k_liminal_grid_bed','阈限黄白方格无尽走廊床','bed','floor',price=2400)


def y2k_capsule_stool():
    cyl((0,0,.08),.27,.16,'y2k_silver',24)
    lathe((0,0,.44),[(.08,0),(.09,.08),(.13,.34),(.20,.42)],'chrome',20)
    ball((0,0,.60),(.50,.50,.24),'water_clear',n=16,k=8)
    ring((0,0,.43),.19,.018,'y2k_jelly_cyan',n=22)
    finish('y2k_capsule_stool','银色铬管透明胶囊高脚吧凳','seating','floor',price=850,interact='sit')


def y2k_bubble_tube_lamp():
    cyl((0,0,.72),.22,1.30,'water_clear',24)
    cyl((0,0,.10),.32,.20,'y2k_silver',24)
    cyl((0,0,1.39),.26,.12,'y2k_jelly_cyan',24)
    for z,r,m in ((.27,.13,'neon_pink'),(.52,.10,'liminal_glow'),(.76,.15,'neon_cyan'),(1.03,.09,'y2k_jelly_pink'),(1.25,.12,'liminal_glow')):
        ball((0,-.02,z),(r*2,r*2,r*2),m,n=12,k=7)
    ring((0,0,.18),.25,.018,'neon_cyan',n=20)
    finish('y2k_bubble_tube_lamp','水母泡泡发光圆柱水柱灯','light','floor',price=1650,interact='toggle_light')


def y2k_retro_payphone_booth():
    box((0,0,.75),(.72,.58,1.50),'y2k_silver',.06)
    arch((0,-.32,1.05),.62,1.15,.05,'y2k_jelly_cyan')
    box((0,-.37,1.08),(.50,.035,.68),'water_clear',.018)
    cyl((-.18,-.41,.69),.07,.035,'neon_yellow',14,FRONT)
    curve([(-.25,-.40,.78),(-.42,-.48,.58),(-.27,-.48,.38)],.022,'y2k_jelly_pink',8,3)
    ring((.18,-.41,.77),.10,.018,'neon_pink',FRONT,n=18)
    finish('y2k_retro_payphone_booth','复古公共蓝色投币电话亭','electronics','floor',price=1350)


def y2k_wavy_chrome_mirror():
    curve([(-.48,0,.15),(-.62,0,.48),(-.47,0,.85),(-.60,0,1.25),(-.42,0,1.60)],.055,'y2k_silver',10,4)
    curve([(.48,0,.15),(.62,0,.48),(.47,0,.85),(.60,0,1.25),(.42,0,1.60)],.055,'y2k_silver',10,4)
    box((0,.02,.86),(.72,.08,1.38),'water_clear',.025)
    ring((0,-.08,.85),.28,.018,'neon_cyan',FRONT,n=24)
    star((0,-.12,1.28),.10,.018,'liminal_glow',FRONT)
    finish('y2k_wavy_chrome_mirror','千禧银框波浪扭曲全身魔镜','decor','floor',price=1250)


def y2k_pool_ladder_prop():
    for x in (-.26,.26): rod((x,0,.08),(x,0,1.12),.035,'y2k_silver',n=10)
    for z in (.30,.58,.86): rod((-.26,0,z),(.26,0,z),.028,'chrome',n=10)
    for z in (.15,.98): ring((0,0,z),.33,.018,'water_clear',n=20)
    box((0,.06,.05),(.78,.34,.10),'pool_tile',.025)
    finish('y2k_pool_ladder_prop','泳池边镀铬扶梯独立艺术摆件','decor','floor',price=900)


def y2k_bliss_meadow_rug():
    box((0,0,.025),(1.85,1.18,.05),'sky',.05)
    for x in (-.60,-.20,.20,.60):
        for y in (-.34,0,.34):
            box((x,y,.061),(.29,.21,.016),'pool_tile' if (int((x+.8)*10)+int((y+.5)*10))%2 else 'soap_foam',.008)
            ball((x+.07,y+.04,.08),(.10,.07,.04),'moss_glow',n=10,k=6)
    for x in (-.70,.70): rod((x,-.48,.07),(x,.48,.07),.018,'y2k_jelly_cyan',n=8)
    finish('y2k_bliss_meadow_rug','像素蓝天白云草坪格子地毯','soft','floor',price=620)


def y2k_acrylic_cube_shelf():
    for x in (-.52,.52): box((x,0,.78),(.08,.42,1.56),'y2k_jelly_cyan',.018)
    for z in (.08,.54,1.00,1.46): box((0,0,z),(1.14,.45,.08),'water_clear',.018)
    box((0,.20,.78),(1.12,.05,1.48),'y2k_jelly_pink',.012)
    for x,z,m in ((-.30,.28,'neon_pink'),(.28,.70,'liminal_glow'),(-.22,1.18,'neon_cyan')):
        ball((x,-.24,z),(.22,.18,.20),m,n=12,k=7)
    finish('y2k_acrylic_cube_shelf','荧光透明亚克力魔方陈列柜','storage','floor',price=1750)


def y2k_liminal_arch_gate():
    arch((0,0,.05),1.45,1.48,.22,'y2k_jelly_cyan',.16)
    for i,m in enumerate(('neon_pink','liminal_glow','neon_cyan','neon_yellow')):
        a=pi*(.15+i*.22); rod((-.55*cos(a),-.15,.82+.55*sin(a)),(-.55*cos(a+.16),-.15,.82+.55*sin(a+.16)),.035,m,n=8)
    box((0,.02,.06),(1.50,.35,.12),'y2k_silver',.03)
    finish('y2k_liminal_arch_gate','漂浮彩虹半拱门阈限路障','display','floor',price=1600)


def y2k_space_pod_chair():
    ball((0,.08,.66),(1.22,.92,1.12),'y2k_silver',n=18,k=10)
    box((0,-.40,.66),(.78,.05,.60),'water_clear',.025)
    ball((0,-.47,.47),(.48,.08,.26),'y2k_jelly_cyan',n=14,k=8)
    ring((0,-.49,.77),.28,.025,'liminal_glow',FRONT,n=22)
    cyl((0,0,.10),.30,.18,'chrome',24)
    finish('y2k_space_pod_chair','银色金属未来感太空舱睡椅','seating','floor',price=2100,interact='sit')


def y2k_aero_dolphin_fountain():
    cyl((0,0,.10),.52,.20,'pool_tile',28)
    cyl((0,0,.23),.40,.08,'water_clear',28)
    curve([(-.42,0,.28),(-.16,0,.52),(.05,0,.72),(.32,0,.48)],.07,'y2k_jelly_cyan',10,4)
    ball((.30,-.02,.53),(.28,.16,.16),'y2k_jelly_cyan',n=14,k=8)
    shape((.45,-.04,.62),[(0,.10),(.18,0),(0,-.10),(-.05,0)],.035,'neon_cyan',FRONT)
    tube([(-.20,0,.34),(-.12,0,.82),(0,0,.92),(.12,0,.72)],.018,'liminal_glow',8)
    finish('y2k_aero_dolphin_fountain','发光蓝海豚喷泉Aero玻璃台','decor','floor',price=1500)


def y2k_jelly_imac():
    box((0,0,.40),(.68,.12,.54),'y2k_jelly_cyan',.06)
    box((0,-.08,.42),(.54,.025,.36),'water_clear',.018)
    ring((0,-.11,.42),.12,.015,'liminal_glow',FRONT,n=18)
    rod((0,.02,.10),(0,.02,.24),.035,'y2k_silver',n=8)
    ball((0,0,.06),(.48,.25,.10),'y2k_silver',n=14,k=7)
    box((-.14,-.18,.14),(.12,.04,.025),'soap_foam',.005)
    finish('y2k_jelly_imac','透明蓝果冻壳千禧一体机电脑','electronics','tabletop',price=980)


def y2k_chunky_laptop():
    box((0,0,.10),(.70,.52,.10),'y2k_silver',.035)
    box((0,.18,.34),(.68,.08,.44),'soap_foam',.035,(-.28,0,0))
    box((0,.13,.34),(.54,.025,.30),'astro_midnight',.012,(-.28,0,0))
    for x in (-.20,-.05,.10,.25): box((x,-.15,.17),(.10,.025,.018),'y2k_jelly_cyan',.003)
    ring((0,.07,.35),.08,.012,'neon_pink',(-.28,0,0),n=18)
    finish('y2k_chunky_laptop','复古厚重灰白翻盖笔记本电脑','electronics','tabletop',price=880)


def y2k_lava_lamp():
    cyl((0,0,.06),.22,.12,'y2k_silver',22)
    lathe((0,0,.42),[(.13,0),(.17,.10),(.18,.62),(.13,.76)],'water_clear',20)
    cyl((0,0,.82),.20,.10,'y2k_silver',22)
    for z,r in ((.24,.08),(.42,.12),(.63,.07)):
        ball((0,-.01,z),(r*2,r*2,r*2),'neon_pink',n=12,k=7)
    ring((0,0,.41),.18,.018,'liminal_glow',n=20)
    finish('y2k_lava_lamp','熔岩泡泡发光玻璃锥形熔岩灯','light','tabletop',price=700,interact='toggle_light')


def y2k_plasma_globe():
    cyl((0,0,.06),.23,.12,'y2k_silver',22)
    ball((0,0,.33),(.42,.42,.42),'water_clear',n=16,k=9)
    for a in (0,tau/3,2*tau/3):
        curve([(0,-.18,.33),(.12*cos(a),-.24,.33+.12*sin(a)),(.18*cos(a),-.18,.33+.18*sin(a))],.012,('neon_cyan','neon_pink','liminal_glow')[int(a*3/tau)],6,3)
    ring((0,-.22,.33),.13,.015,'y2k_jelly_cyan',FRONT,n=18)
    box((0,0,.13),(.32,.25,.07),'y2k_jelly_pink',.02)
    finish('y2k_plasma_globe','透明等离子闪电球触控桌灯','light','tabletop',price=760,interact='toggle_light')


def y2k_flip_phone_charm():
    box((0,0,.10),(.34,.20,.10),'y2k_silver',.025)
    box((0,.04,.27),(.34,.08,.28),'y2k_silver',.025)
    box((0,-.07,.29),(.24,.025,.14),'neon_cyan',.012)
    ring((.18,-.02,.18),.08,.015,'y2k_jelly_pink',n=18)
    ball((.30,-.02,.12),(.10,.10,.10),'liminal_glow',n=10,k=6)
    rod((.18,-.02,.16),(.29,-.02,.12),.012,'y2k_jelly_cyan',n=6)
    finish('y2k_flip_phone_charm','银色翻盖千禧手机与水晶挂饰','electronics','tabletop',price=560)


def y2k_clear_handheld():
    box((0,0,.10),(.52,.30,.14),'y2k_jelly_cyan',.06)
    box((0,-.16,.16),(.32,.025,.16),'astro_midnight',.012)
    ring((0,-.18,.16),.10,.014,'liminal_glow',FRONT,n=18)
    cyl((-.17,-.19,.10),.035,.025,'neon_pink',12,FRONT)
    for x in (.13,.19): cyl((x,-.19,.12),.022,.025,'neon_yellow',12,FRONT)
    rod((-.21,.02,.08),(.21,.02,.08),.012,'y2k_silver',n=6)
    finish('y2k_clear_handheld','透明果冻壳复古掌上游戏机','arcade','tabletop',price=650)


def y2k_cd_walkman():
    cyl((0,0,.10),.29,.10,'y2k_silver',28)
    ring((0,-.07,.10),.20,.022,'y2k_jelly_cyan',FRONT,n=24)
    cyl((0,-.08,.10),.07,.018,'liminal_glow',20,FRONT)
    curve([(.20,-.12,.10),(.36,-.18,.02),(.48,-.10,.12)],.012,'y2k_jelly_pink',6,3)
    ball((.49,-.10,.12),(.12,.06,.10),'neon_pink',n=10,k=6)
    finish('y2k_cd_walkman','银色圆形CD随身听与线控耳机','music','tabletop',price=620)


def y2k_floppy_disk_stack():
    for i,z in enumerate((.08,.18,.28,.38)):
        box((0,0,z),(.50,.42,.08),('y2k_jelly_cyan','y2k_jelly_pink','y2k_silver','neon_cyan')[i],.025)
        box((0,-.22,z),(.26,.018,.05),'astro_midnight',.004)
        ring((0,-.24,z),.06,.012,'liminal_glow',FRONT,n=14)
    box((.37,.02,.24),(.16,.42,.46),'water_clear',.02)
    finish('y2k_floppy_disk_stack','3.5寸彩色软盘叠与软盘盒','storage','tabletop',price=430)


def y2k_aero_water_orb():
    ball((0,0,.28),(.50,.50,.50),'water_clear',n=18,k=10)
    ball((-.10,-.18,.32),(.15,.10,.13),'neon_cyan',n=12,k=7)
    ball((.14,-.16,.20),(.10,.08,.08),'liminal_glow',n=10,k=6)
    tube([(-.10,-.16,.32),(.02,-.22,.40),(.18,-.14,.30)],.012,'y2k_jelly_pink',7)
    cyl((0,0,.03),.28,.08,'y2k_silver',24)
    ring((0,0,.08),.23,.018,'liminal_glow',n=22)
    finish('y2k_aero_water_orb','Frutiger Aero水滴玻璃球摆件','decor','tabletop',price=520)


def y2k_jelly_keyboard():
    box((0,0,.08),(.78,.32,.10),'y2k_jelly_cyan',.035)
    for x in (-.28,-.14,0,.14,.28):
        for y in (-.10,0,.10): box((x,y,.145),(.10,.06,.025),'soap_foam',.008)
    ball((.34,-.02,.22),(.24,.28,.20),'water_clear',n=14,k=8)
    ring((.34,-.18,.22),.08,.012,'liminal_glow',FRONT,n=16)
    rod((-.33,.22,.09),(.33,.22,.09),.012,'y2k_silver',n=6)
    finish('y2k_jelly_keyboard','透明蓝果冻台式滚球鼠标与键盘','electronics','tabletop',price=540)


def y2k_tamagotchi_egg():
    ball((0,0,.28),(.42,.32,.58),'y2k_jelly_pink',n=16,k=10)
    box((0,-.18,.32),(.24,.025,.18),'astro_midnight',.012)
    ball((-.07,-.20,.35),(.035,.02,.035),'soap_foam',n=8,k=6)
    ball((.07,-.20,.35),(.035,.02,.035),'soap_foam',n=8,k=6)
    shape((0,-.21,.27),[(-.07,.01),(0,-.03),(.07,.01),(0,.05)],.015,'neon_pink',FRONT)
    cyl((0,0,.02),.24,.06,'y2k_silver',20)
    ring((0,-.20,.50),.10,.012,'liminal_glow',FRONT,n=16)
    finish('y2k_tamagotchi_egg','复古大眼微笑电子宠物蛋','electronics','tabletop',price=480)


def y2k_eyeball_music_box():
    box((0,0,.12),(.48,.40,.24),'y2k_silver',.05)
    ring((0,-.22,.45),.22,.035,'y2k_jelly_pink',FRONT,n=24)
    ball((0,-.23,.45),(.30,.08,.30),'water_clear',n=14,k=8)
    ball((0,-.29,.45),(.13,.03,.15),'neon_cyan',n=12,k=7)
    rod((-.18,-.25,.20),(.18,-.25,.20),.012,'liminal_glow',n=6)
    star((0,-.34,.45),.08,.018,'neon_yellow',FRONT)
    finish('y2k_eyeball_music_box','怪异漂浮眼球旋转八音盒','music','tabletop',price=720,interact='play_music')


def y2k_static_mini_tv():
    for x,m in ((-.25,'y2k_silver'),(0,'y2k_jelly_cyan'),(.25,'y2k_silver')):
        box((x,0,.24),(.24,.22,.40),m,.035)
        box((x,-.12,.27),(.17,.018,.16),'astro_midnight',.008)
        for z in (.22,.27,.32): rod((x-.06,-.14,z),(x+.06,-.14,z),.006,'soap_foam',n=5)
        ring((x,-.15,.42),.05,.010,'liminal_glow',FRONT,n=14)
    box((0,0,.04),(.80,.26,.08),'y2k_silver',.02)
    finish('y2k_static_mini_tv','银色三连迷你电视雪花屏摆件','electronics','tabletop',price=680)


def y2k_liquid_motion_timer():
    cyl((0,0,.05),.20,.10,'y2k_silver',20)
    cyl((0,0,.42),.12,.66,'water_clear',18)
    cyl((0,0,.79),.20,.10,'y2k_silver',20)
    ball((0,-.01,.29),(.15,.15,.18),'neon_pink',n=12,k=7)
    ball((0,.01,.55),(.10,.10,.12),'neon_cyan',n=12,k=7)
    tube([(-.05,0,.68),(.03,0,.50),(-.02,0,.35)],.014,'liminal_glow',7)
    ring((0,0,.42),.13,.015,'y2k_jelly_cyan',n=18)
    finish('y2k_liquid_motion_timer','荧光液态水波纹亚克力沙漏','decor','tabletop',price=610)


def y2k_mini_pool_float():
    ring((0,0,.18),.28,.10,'pool_tile',n=28,k=8)
    ring((0,0,.18),.18,.035,'water_clear',n=24,k=7)
    box((-.08,-.28,.18),(.16,.03,.08),'neon_pink',.008)
    box((.08,-.28,.18),(.16,.03,.08),'neon_cyan',.008)
    cyl((0,0,.06),.34,.06,'soap_foam',24)
    finish('y2k_mini_pool_float','泳池白瓷砖迷你游泳圈模型','decor','tabletop',price=390)


def y2k_iridescent_cd_stack():
    for i,z in enumerate((.08,.18,.28,.38,.48)):
        cyl((0,0,z),.28,.07,('y2k_silver','neon_pink','neon_cyan','liminal_glow','water_clear')[i],28)
        ring((0,0,z+.04),.20,.018,'y2k_jelly_cyan',n=24)
    star((0,-.30,.34),.12,.025,'liminal_glow',FRONT)
    finish('y2k_iridescent_cd_stack','彩虹反光光盘堆叠底座摆件','decor','tabletop',price=520)


def y2k_digicam_tripod():
    box((0,0,.24),(.40,.25,.30),'y2k_silver',.045)
    box((0,-.14,.28),(.22,.018,.16),'y2k_jelly_cyan',.008)
    ring((0,-.16,.28),.07,.012,'liminal_glow',FRONT,n=16)
    for x,y in ((-.18,0),(.18,0),(0,.17)): rod((0,0,.07),(x,y,-.02),.018,'y2k_silver',n=7)
    cyl((0,0,.08),.12,.06,'y2k_jelly_pink',16)
    finish('y2k_digicam_tripod','千禧银色数码相机与迷你三脚架','electronics','tabletop',price=590)


def y2k_dream_tv_nightlight():
    box((0,0,.12),(.38,.28,.22),'y2k_jelly_pink',.04)
    box((0,-.16,.34),(.34,.04,.30),'water_clear',.018)
    box((0,-.19,.35),(.23,.018,.16),'neon_cyan',.008)
    ball((0,-.21,.60),(.30,.22,.18),'soap_foam',n=14,k=8)
    for x in (-.10,.10): ball((x,-.30,.60),(.06,.03,.06),'liminal_glow',n=10,k=6)
    ring((0,-.32,.60),.13,.015,'neon_pink',FRONT,n=18)
    finish('y2k_dream_tv_nightlight','发光蘑菇云小电视夜灯','light','tabletop',price=620,interact='toggle_light')


def y2k_exit_glow_sign():
    box((0,0,.34),(1.20,.10,.52),'y2k_silver',.025)
    box((0,-.07,.34),(.98,.025,.30),'moss_glow',.012)
    shape((-.34,-.10,.34),[(0,.13),(.18,0),(0,-.13),(-.18,0)],.018,'soap_foam',FRONT)
    for x in (-.05,.08,.21): box((x,-.11,.40),(.07,.018,.05),'soap_foam',.003)
    rod((-.32,-.11,.26),(.32,-.11,.26),.012,'y2k_jelly_cyan',n=6)
    finish('y2k_exit_glow_sign','发光绿色阈限安全出口EXIT灯牌','light','wall',price=580,interact='toggle_light')


def y2k_dreamcore_eye_clock():
    ring((0,0,.48),.42,.055,'y2k_jelly_pink',FRONT,n=30)
    cyl((0,-.04,.48),.34,.06,'soap_foam',30,FRONT)
    ball((0,-.10,.48),(.18,.05,.18),'neon_cyan',n=14,k=8)
    ball((0,-.14,.48),(.07,.02,.08),'astro_midnight',n=10,k=6)
    rod((0,-.16,.48),(.18,-.16,.60),.012,'y2k_silver',n=7)
    rod((0,-.16,.48),(-.04,-.16,.30),.010,'y2k_silver',n=7)
    star((0,-.18,.88),.08,.018,'liminal_glow',FRONT)
    finish('y2k_dreamcore_eye_clock','怪异微笑太阳与蓝眼挂墙钟','decor','wall',price=690)


def y2k_fake_sky_window():
    box((0,0,.62),(1.32,.12,1.08),'soap_foam',.06)
    box((0,-.08,.62),(1.08,.025,.84),'sky',.018)
    for x,y,z in ((-.30,-.11,.76),(.18,-.12,.56),(.34,-.11,.82)):
        ball((x,y,z),(.34,.06,.16),'soap_foam',n=12,k=7)
    ring((0,-.14,.62),.35,.018,'liminal_glow',FRONT,n=24)
    box((0,.04,.62),(.08,.18,1.02),'y2k_jelly_cyan',.02)
    box((0,.04,.62),(1.30,.18,.08),'y2k_jelly_cyan',.02)
    finish('y2k_fake_sky_window','假蓝天白云发光室内假窗户','decor','wall',price=880)


def y2k_cd_wall_matrix():
    box((0,.02,.54),(1.30,.08,1.08),'y2k_silver',.025)
    for x in (-.39,0,.39):
        for z in (.20,.50,.80):
            ring((x,-.06,z),.11,.025,('neon_cyan','neon_pink','liminal_glow')[(int((x+.5)*10)+int(z*10))%3],FRONT,n=14)
            cyl((x,-.08,z),.06,.015,'water_clear',12,FRONT)
    finish('y2k_cd_wall_matrix','银色彩虹光盘网格壁挂矩阵','decor','wall',price=760)


def y2k_butterfly_neon_wall():
    heart((-.22,-.08,.52),.38,.42,.025,'neon_pink',FRONT)
    heart((.22,-.08,.52),.38,.42,.025,'neon_cyan',FRONT)
    rod((0,-.12,.20),(0,-.12,.82),.018,'liminal_glow',n=8)
    star((0,-.14,.90),.08,.018,'neon_yellow',FRONT)
    ring((-.22,-.12,.52),.22,.012,'liminal_glow',FRONT,n=18)
    ring((.22,-.12,.52),.22,.012,'liminal_glow',FRONT,n=18)
    finish('y2k_butterfly_neon_wall','荧光粉青千禧蝴蝶霓虹壁灯','light','wall',price=640,interact='toggle_light')


def y2k_popup_window_art():
    box((0,0,.52),(1.18,.10,1.00),'y2k_silver',.035)
    box((0,-.07,.52),(1.00,.025,.82),'sky',.012)
    box((0,-.10,.78),(.90,.02,.16),'neon_cyan',.006)
    box((0,-.11,.46),(.82,.02,.42),'soap_foam',.01)
    box((0,-.13,.57),(.56,.018,.24),'astro_midnight',.008)
    box((0,-.15,.68),(.44,.02,.08),'neon_pink',.005)
    box((.30,-.15,.41),(.10,.018,.05),'neon_yellow',.003)
    finish('y2k_popup_window_art','复古Windows蓝屏弹窗装饰画','decor','wall',price=610)


def y2k_led_digital_clock():
    box((0,0,.38),(1.16,.12,.48),'y2k_silver',.05)
    box((0,-.08,.40),(.88,.025,.27),'astro_midnight',.012)
    for x in (-.32,-.12,.12,.32):
        box((x,-.11,.40),(.11,.018,.20),'neon_cyan',.004)
        box((x,-.125,.40),(.06,.012,.12),'liminal_glow',.003)
    ring((-.48,-.11,.40),.05,.012,'neon_pink',FRONT,n=16)
    rod((-.40,-.12,.23),(.40,-.12,.23),.012,'y2k_jelly_cyan',n=6)
    finish('y2k_led_digital_clock','银色流线型千禧数字LED挂钟','electronics','wall',price=720)


def y2k_chrome_disco_orb():
    rod((0,0,1.02),(0,0,.26),.018,'y2k_silver',n=8)
    cyl((0,0,.22),.10,.08,'chrome',18)
    ball((0,0,.05),(.58,.58,.58),'y2k_silver',n=18,k=10)
    for a in (0,tau/6,tau/3,tau/2,2*tau/3,5*tau/6):
        x,y=.34*cos(a),.34*sin(a); star((x,y,-.02),.08,.018,'liminal_glow')
    ring((0,0,.05),.32,.012,'neon_cyan',n=24)
    finish('y2k_chrome_disco_orb','悬浮镜面迪斯科球与星芒吊饰','light','ceiling',price=980,interact='toggle_light')


def y2k_liminal_troffer_light():
    box((0,0,.10),(1.50,.62,.16),'soap_foam',.025)
    box((0,0,.00),(1.24,.42,.04),'liminal_glow',.012)
    for x in (-.52,0,.52): rod((x,-.25,.20),(x,.25,.20),.012,'y2k_silver',n=7)
    box((0,0,.25),(1.34,.08,.05),'y2k_jelly_cyan',.012)
    finish('y2k_liminal_troffer_light','阈限办公室冰白格栅荧光灯盘','light','ceiling',price=820,interact='toggle_light')


def y2k_aero_bubble_mobile():
    rod((0,0,1.00),(0,0,.26),.018,'y2k_silver',n=8)
    ring((0,0,.22),.34,.018,'y2k_jelly_cyan',n=24)
    for x,y,z,r,m in ((-.35,0,.02,.20,'water_clear'),(.35,0,.12,.16,'y2k_jelly_pink'),(0,.30,.04,.13,'water_clear'),(0,-.30,.10,.11,'liminal_glow')):
        rod((0,0,.22),(x,y,z+r),.010,'y2k_silver',n=6)
        ball((x,y,z),(r,r,r),m,n=14,k=8)
    for x,y,z in ((-.35,-.03,.02),(.35,-.03,.12),(0,.27,.04)):
        ball((x-.04,y-.15,z+.03),(.06,.04,.05),'neon_cyan',n=10,k=6)
    finish('y2k_aero_bubble_mobile','漂浮发光玻璃泡泡与鱼群吊饰','decor','ceiling',price=900)


def build():
    y2k_inflatable_sofa(); y2k_jelly_armchair(); y2k_poolroom_stairs(); y2k_liminal_pool_basin(); y2k_void_doorframe()
    y2k_eyeball_cloud_lamp(); y2k_silver_pc_desk(); y2k_crt_tv_tower(); y2k_glow_vending_machine(); y2k_cd_tower_rack()
    y2k_jelly_coffee_table(); y2k_liminal_grid_bed(); y2k_capsule_stool(); y2k_bubble_tube_lamp(); y2k_retro_payphone_booth()
    y2k_wavy_chrome_mirror(); y2k_pool_ladder_prop(); y2k_bliss_meadow_rug(); y2k_acrylic_cube_shelf(); y2k_liminal_arch_gate()
    y2k_space_pod_chair(); y2k_aero_dolphin_fountain(); y2k_jelly_imac(); y2k_chunky_laptop(); y2k_lava_lamp()
    y2k_plasma_globe(); y2k_flip_phone_charm(); y2k_clear_handheld(); y2k_cd_walkman(); y2k_floppy_disk_stack()
    y2k_aero_water_orb(); y2k_jelly_keyboard(); y2k_tamagotchi_egg(); y2k_eyeball_music_box(); y2k_static_mini_tv()
    y2k_liquid_motion_timer(); y2k_mini_pool_float(); y2k_iridescent_cd_stack(); y2k_digicam_tripod(); y2k_dream_tv_nightlight()
    y2k_exit_glow_sign(); y2k_dreamcore_eye_clock(); y2k_fake_sky_window(); y2k_cd_wall_matrix(); y2k_butterfly_neon_wall()
    y2k_popup_window_art(); y2k_led_digital_clock(); y2k_chrome_disco_orb(); y2k_liminal_troffer_light(); y2k_aero_bubble_mobile()
