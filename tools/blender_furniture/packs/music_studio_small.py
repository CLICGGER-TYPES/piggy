"""Music studio tabletop, wall, and ceiling collection."""
from math import sin, cos, pi, tau
from kit import *

SERIES_LABEL = '音乐工作室与黑胶影音'
FRONT = (pi/2, 0, 0)

def music_turntable():
    box((0,0,.10),(1.05,.78,.20),'walnut_dark',.05)
    box((0,-.02,.23),(.88,.62,.12),'mahogany',.025)
    cyl((0,.02,.32),.31,.035,'iron_black',32)
    cyl((0,.02,.345),.27,.012,'checker_black',32)
    ring((0,.02,.354),.08,.012,'gold_antique',n=20)
    rod((.24,-.22,.36),(.24,.27,.36),.014,'chrome',n=8)
    rod((.23,-.19,.36),(.10,-.12,.47),.011,'chrome',n=8)
    cyl((.08,-.10,.46),.027,.035,'gold_antique',12)
    finish('music_turntable','胡桃木底座直驱黑胶唱片机','music','tabletop',price=1280)

def music_tube_amplifier():
    box((0,0,.18),(1.0,.62,.36),'walnut_dark',.06)
    box((0,-.325,.22),(.82,.025,.22),'iron_black',.015)
    for x in (-.25,0,.25):
        cyl((x,-.35,.25),.07,.025,'gold_antique',20,FRONT)
        cyl((x,-.37,.25),.035,.012,'neon_cyan',16,FRONT)
    for x in (-.28,.28):
        cyl((x,0,.47),.075,.18,'glass',16)
        cyl((x,0,.57),.035,.03,'glow',12)
    rod((-.38,.18,.42),(.38,.18,.42),.018,'chrome')
    finish('music_tube_amplifier','暖光电子管胆机复古功放','music','tabletop',price=1460)

def music_mini_mixer():
    box((0,0,.14),(1.20,.72,.28),'iron_black',.06)
    box((0,-.37,.23),(1.08,.04,.18),'chrome',.015)
    for x in (-.43,-.22,0,.22,.43):
        rod((x,-.39,.25),(x,-.39,.38),.012,'chrome',n=8)
        cyl((x,-.40,.39),.028,.03,('neon_cyan','neon_pink')[int((x+1)*3)%2],12,FRONT)
    for x in (-.42,-.14,.14,.42):
        cyl((x,.08,.31),.055,.025,'gold_antique',16,FRONT)
        box((x,.20,.33),(.10,.06,.04),'neon_cyan',.01)
    finish('music_mini_mixer','多推子彩灯数字迷你调音台','music','tabletop',price=980)

def music_beat_pad():
    box((0,0,.12),(1.02,.88,.24),'dark',.05)
    box((0,-.02,.25),(.88,.72,.035),'iron_black',.015)
    colors=('neon_pink','neon_cyan','neon_yellow','violet')
    for i,x in enumerate((-.30,-.10,.10,.30)):
        for j,y in enumerate((-.24,-.08,.08,.24)):
            box((x,y,.285),(.145,.13,.028),colors[(i+j)%4],.018)
    rod((-.42,.38,.30),(.42,.38,.30),.012,'chrome')
    finish('music_beat_pad','十六键彩光节奏打击垫控制器','music','tabletop',price=720)

def music_metronome():
    shape((0,0,.32),[(-.34,0),(-.26,.58),(0,.82),(.26,.58),(.34,0)],.30,'walnut_dark')
    box((0,-.17,.27),(.45,.025,.06),'gold_antique',.01)
    rod((0,-.20,.42),(0,-.20,.94),.014,'chrome')
    ball((0,-.20,.70),(.12,.08,.12),'gold_antique',n=12,k=6)
    cyl((0,-.19,.46),.04,.025,'iron_black',12,FRONT)
    finish('music_metronome','复古木质三角机械摆锤节拍器','music','tabletop',price=480)

def music_trumpet_case():
    box((0,0,.12),(1.04,.46,.24),'velvet_burgundy',.08)
    box((0,-.24,.14),(.88,.03,.15),'gold_antique',.015)
    curve([(-.36,-.08,.29),(-.10,-.10,.35),(.18,-.10,.28),(.35,-.08,.40)],.025,'gold_antique',8)
    curve([(.35,-.08,.40),(.25,-.08,.50),(.05,-.08,.45),(-.12,-.08,.50)],.018,'gold_antique',8)
    for x in (-.18,-.02,.14): cyl((x,-.11,.43),.025,.04,'chrome',12,FRONT)
    finish('music_trumpet_case','经典黄铜小号与天鹅绒礼盒','music','tabletop',price=860)

def music_violin_display():
    box((0,0,.10),(.62,.36,.20),'walnut_dark',.04)
    rod((-.16,0,.22),(.16,0,.22),.018,'gold_antique')
    shape((0,-.02,.53),[(-.09,0),(-.16,.11),(-.10,.23),(-.07,.48),(0,.62),(.07,.48),(.10,.23),(.16,.11),(.09,0)],.07,'mahogany',FRONT)
    rod((0,-.07,.50),(0,-.07,1.02),.012,'walnut_dark')
    rod((-.12,-.09,.72),(.12,-.09,.72),.008,'gold_antique')
    finish('music_violin_display','原木精致小提琴与琴弓展座','music','tabletop',price=760)

def music_ukulele_stand():
    box((0,0,.06),(.54,.38,.12),'walnut_dark',.03)
    rod((-.22,0,.12),(-.14,0,.48),.018,'oak')
    rod((.22,0,.12),(.14,0,.48),.018,'oak')
    ball((0,0,.50),(.32,.12,.40),'mahogany',n=16,k=8)
    box((0,-.08,.60),(.10,.08,.50),'mahogany',.02)
    for z in (.42,.47,.52,.57): rod((-.09,-.15,z),(.09,-.15,z),.004,'gold_antique',n=5)
    finish('music_ukulele_stand','夏威夷实木四弦尤克里里桌架','music','tabletop',price=590)

def music_cassette_deck():
    box((0,0,.16),(1.10,.70,.32),'silver',.05)
    box((0,-.37,.20),(.72,.025,.23),'dark',.012)
    for x in (-.18,.18):
        cyl((x,-.39,.30),.095,.02,'chrome',20,FRONT); ring((x,-.405,.30),.065,.008,'gold_antique',FRONT,n=16)
    for x in (-.38,-.28,.30,.40): cyl((x,-.39,.16),.018,.02,'neon_cyan',10,FRONT)
    finish('music_cassette_deck','复古双声道盒式磁带卡座机','music','tabletop',price=820)

def music_podcast_mic():
    box((0,0,.06),(.55,.34,.12),'walnut_dark',.03)
    rod((0,0,.13),(0,0,.60),.018,'iron_black')
    curve([(-.26,0,.57),(0,0,.72),(.26,0,.57)],.018,'chrome',8)
    cyl((0,-.02,.63),.12,.22,'iron_black',20,(0,pi/2,0))
    ring((0,-.14,.63),.10,.012,'chrome',FRONT,n=20)
    finish('music_podcast_mic','电容广播话筒与桌面悬臂架','music','tabletop',price=660)

def music_accordion():
    box((-.26,0,.30),(.28,.24,.50),'red',.05); box((.26,0,.30),(.28,.24,.50),'cream',.05)
    for x in (-.11,.11):
        for z in (.13,.23,.33,.43): cyl((x,-.14,z),.018,.018,'gold_antique',10,FRONT)
    for x in (-.12,-.04,.04,.12): box((x,0,.58),(.05,.26,.08),'white',.01)
    for x in (-.12,-.04,.04,.12): box((x,0,.66),(.05,.26,.08),'dark',.01)
    for i in range(5): rod((-.12+i*.06,0,.50),(-.12+i*.06,0,.70),.008,'chrome')
    finish('music_accordion','黑白琴键复古迷你手风琴','music','tabletop',price=740)

def music_guitar_pedals():
    for x,m in ((-.28,'neon_pink'),(0,'neon_cyan'),(.28,'gold_antique')):
        box((x,0,.10),(.24,.46,.20),m,.035)
        cyl((x,-.15,.22),.045,.025,'chrome',12,FRONT)
        cyl((x,.14,.20),.028,.02,'dark',12,FRONT)
        rod((x,-.22,.12),(x,.22,.12),.008,'iron_black')
    finish('music_guitar_pedals','蓝红效果器金属单块吉他踏板组','music','tabletop',price=530)

def music_harmonica_box():
    box((0,0,.12),(.72,.25,.24),'mahogany',.035)
    box((0,-.14,.13),(.58,.025,.17),'gold_antique',.01)
    for x in (-.23,-.15,-.07,.01,.09,.17,.25): cyl((x,-.17,.19),.018,.018,'silver',10,FRONT)
    for x in (-.25,.25): box((x,0,.27),(.06,.28,.04),'walnut_dark',.01)
    finish('music_harmonica_box','木盒装复古二十四孔银色口琴','music','tabletop',price=410)

def music_kalimba():
    box((0,0,.13),(.68,.44,.26),'walnut_dark',.07)
    ball((0,-.02,.28),(.54,.12,.24),'mahogany',n=16,k=6)
    for i in range(9):
        x=-.20+i*.05
        rod((x,-.12,.30),(x,-.12,.58-(abs(4-i)*.025)),.008,'silver',n=6)
    cyl((0,-.13,.27),.055,.025,'dark',12,FRONT)
    rod((.30,.1,.28),(.42,.23,.50),.012,'gold_antique')
    finish('music_kalimba','复古卡林巴拇指琴与调音锤','music','tabletop',price=500)

def music_flight_case():
    box((0,0,.20),(1.05,.72,.40),'iron_black',.05)
    for x in (-.47,.47):
        for y in (-.28,.28): cyl((x,y,.20),.035,.44,'chrome',12)
    box((0,-.38,.21),(.72,.025,.16),'gold_antique',.012)
    for x in (-.35,.35): cyl((x,-.40,.20),.035,.03,'chrome',12,FRONT)
    rod((-.42,-.30,.43),(.42,-.30,.43),.018,'chrome')
    finish('music_flight_case','乐队巡演金属边迷你设备航空箱','music','tabletop',price=680)

def music_vinyl_crate():
    box((0,0,.18),(.82,.58,.36),'walnut_dark',.04)
    for x in (-.25,-.08,.09,.26):
        box((x,0,.44),(.12,.46,.48),('red','teal','gold','violet')[int((x+.3)*10)%4],.02)
    for y in (-.31,.31): rod((-.38,y,.18),(.38,y,.18),.018,'mahogany')
    for x in (-.38,.38): rod((x,-.31,.18),(x,.31,.18),.018,'mahogany')
    finish('music_vinyl_crate','黑胶唱片收纳木盒插满彩封','music','tabletop',price=540)

def music_handcrank_box():
    box((0,0,.18),(.68,.48,.36),'mahogany',.06)
    cyl((0,-.25,.30),.18,.025,'gold_antique',20,FRONT)
    ring((0,-.27,.30),.13,.012,'chrome',FRONT,n=16)
    rod((.30,0,.25),(.44,0,.25),.018,'iron_black')
    ball((.47,0,.25),(.10,.10,.10),'gold_antique',n=12,k=6)
    for x in (-.20,-.07,.07,.20): box((x,-.26,.20),(.05,.025,.13),'neon_cyan',.01)
    finish('music_handcrank_box','复古手摇木制圆筒音乐盒','music','tabletop',price=620)

def music_mini_amp_speaker():
    box((0,0,.22),(.76,.50,.44),'diner_red',.06)
    box((0,-.27,.23),(.58,.025,.30),'iron_black',.02)
    cyl((0,-.30,.27),.15,.018,'chrome',24,FRONT); ring((0,-.315,.27),.12,.012,'gold_antique',FRONT,n=24)
    cyl((-.25,-.30,.42),.025,.02,'neon_cyan',12,FRONT); cyl((.25,-.30,.42),.025,.02,'neon_pink',12,FRONT)
    for x in (-.25,.25): rod((x,-.34,.10),(x,-.34,.16),.012,'chrome')
    cyl((.25,.05,.36),.045,.025,'gold_antique',16)
    finish('music_mini_amp_speaker','迷你蓝牙复古音箱与黑胶杯垫','music','tabletop',price=580)

def music_wall_electric_guitar():
    shape((0,0,0),[(-.13,-.50),(-.28,-.36),(-.22,-.18),(-.12,-.08),(-.10,.30),(-.06,.72),(0,.98),(.06,.72),(.10,.30),(.12,-.08),(.22,-.18),(.28,-.36),(.13,-.50)],.10,'red',FRONT)
    rod((0,-.08,.68),(0,-.08,1.55),.018,'walnut_dark')
    for x in (-.04,0,.04): rod((x,-.15,.15),(x,-.15,1.44),.003,'silver')
    box((-.20,-.08,-.58),(.18,.14,.05),'gold_antique',.01)
    finish('music_wall_electric_guitar','复古烈焰红电吉他墙面挂架','music','wall',price=920)

def music_acoustic_hex_panels():
    for x,y,m in ((-.38,0,'teal'),(0,0,'gold_antique'),(.38,0,'pink'),(-.19,.28,'violet'),(.19,.28,'neon_cyan'),(-.19,-.28,'yellow'),(.19,-.28,'red')):
        pts=[(cos(i*pi/3)*.20,sin(i*pi/3)*.20) for i in range(6)]
        shape((x,.02,y),pts,.06,m,FRONT)
        ring((x,-.04,y),.13,.012,'dark',FRONT,n=6)
    finish('music_acoustic_hex_panels','声学六角形彩色吸音棉墙面组','music','wall',price=760)

def music_gold_record_plaque():
    box((0,.02,0),(1.02,.08,1.20),'walnut_dark',.04)
    box((0,-.04,0),(.88,.025,1.06),'gold_antique',.02)
    cyl((0,-.08,0),.34,.025,'checker_black',32,FRONT)
    ring((0,-.10,0),.34,.018,'gold_antique',FRONT,n=32)
    cyl((0,-.12,0),.06,.02,'silver',16,FRONT)
    finish('music_gold_record_plaque','装裱鎏金白金销量黑胶唱片框','music','wall',price=1120)

def music_neon_note_sign():
    curve([(0,0,-.35),(0,0,.12),(.16,0,.30),(.34,0,.18)],.035,'neon_pink',8)
    cyl((.36,0,.12),.10,.035,'neon_cyan',16,FRONT)
    rod((0,0,.32),(0,0,.70),.035,'neon_cyan')
    ball((0,0,.76),(.10,.10,.10),'neon_pink',n=12,k=6)
    box((-.38,.02,0),(.08,.08,.90),'dark',.02)
    finish('music_neon_note_sign','霓虹粉青发光八分音符壁灯','music','wall',price=880,interact='toggle_light')

def music_concert_poster():
    box((0,.03,0),(1.02,.07,1.30),'gold_antique',.04)
    box((0,-.02,0),(.88,.025,1.16),'dark',.01)
    star((-.25,-.05,.22),.20,.025,'neon_pink',FRONT)
    curve([(-.32,-.07,-.28),(0,-.07,.30),(.32,-.07,-.30)],.025,'neon_cyan',8)
    for z in (-.42,-.33): box((.15,-.08,z),(.42,.025,.035),'gold_antique',.006)
    finish('music_concert_poster','经典乐队巡演复古艺术海报框','music','wall',price=650)

def music_vinyl_wall_clock():
    cyl((0,0,0),.45,.06,'checker_black',32,FRONT)
    ring((0,-.04,0),.45,.025,'gold_antique',FRONT,n=32)
    cyl((0,-.08,0),.07,.025,'silver',16,FRONT)
    for i in range(12):
        t=i*tau/12; rod((.34*cos(t),-.10,.34*sin(t)),(.41*cos(t),-.10,.41*sin(t)),.009,'gold_antique',n=6)
    rod((0,-.12,0),(.20,-.12,.24),.012,'neon_pink',n=6)
    rod((0,-.13,0),(-.30,-.13,.08),.009,'neon_cyan',n=6)
    finish('music_vinyl_wall_clock','黑胶唱片改装复古指针挂钟','music','wall',price=720)

def music_cable_headphone_rack():
    box((0,.02,0),(.92,.10,.62),'walnut_dark',.04)
    box((0,-.05,.14),(.78,.03,.05),'gold_antique',.01)
    box((0,-.05,-.14),(.78,.03,.05),'gold_antique',.01)
    for x in (-.28,0,.28):
        rod((x,-.10,.20),(x,-.10,.42),.018,'chrome')
        ring((x,-.14,.04),.12,.014,'teal',FRONT,n=18)
        curve([(x,-.13,.04),(x+.10,-.13,-.12),(x+.16,-.13,-.24)],.008,'neon_pink',6)
    finish('music_cable_headphone_rack','墙面双层耳机与线材收纳木架','music','wall',price=610)

def music_stage_truss_lights():
    rod((-.55,0,.95),(.55,0,.95),.045,'iron_black')
    rod((-.50,0,.92),(.50,0,.92),.018,'chrome')
    for x in (-.38,-.13,.13,.38):
        cyl((x,0,.72),.11,.20,'iron_black',16,(0,pi/2,0))
        cyl((x,-.12,.72),.07,.025,('neon_pink','neon_cyan')[int((x+.5)*10)%2],16,FRONT)
        rod((x,0,.95),(x,0,1.32),.016,'chrome')
    box((0,0,1.38),(.72,.30,.08),'iron_black',.03)
    finish('music_stage_truss_lights','演出舞台四头复古金属聚光灯架','music','ceiling',price=1280,interact='toggle_light')

def music_vinyl_halo_pendant():
    rod((0,0,1.05),(0,0,1.58),.018,'chrome')
    cyl((0,0,1.62),.08,.06,'gold_antique',16)
    ring((0,0,.82),.46,.035,'checker_black',n=32)
    ring((0,0,.82),.30,.025,'gold_antique',n=24)
    ring((0,0,.82),.16,.018,'neon_cyan',n=20)
    for z,r in ((.68,.36),(.76,.46),(.84,.36),(.92,.27)):
        ring((0,0,z),r,.012,'chrome',n=24)
    ball((0,0,.82),(.16,.16,.16),'glow',n=12,k=6)
    finish('music_vinyl_halo_pendant','唱片圆盘多层悬浮录音室吊灯','music','ceiling',price=1480,interact='toggle_light')

def music_acoustic_cloud_light():
    for x,y,z,s in ((-.42,0,.82,.42),(0,0,.90,.52),(.42,0,.82,.42),(0,.22,.76,.36)):
        ball((x,y,z),(s,.28,s*.55),'linen',n=14,k=8)
    for x,y in ((-.28,-.10),(.28,-.10),(0,.18)):
        rod((x,y,.98),(x,y,1.45),.012,'chrome')
        cyl((x,y,.70),.07,.10,'gold_antique',16)
        ball((x,y,.64),(.12,.12,.08),'glow',n=12,k=6)
    box((0,0,1.50),(.76,.36,.08),'iron_black',.025)
    finish('music_acoustic_cloud_light','悬浮声学云朵吸音吊板与射灯','music','ceiling',price=1360,interact='toggle_light')
