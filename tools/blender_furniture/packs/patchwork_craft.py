"""Patchwork craft workshop, fifty hand-built low-poly furniture vignettes."""
from math import sin, cos, pi, tau
from kit import *

SERIES_LABEL = '拼布手工与缝纫工坊'
P = ('pink','sky','sage','yellow','blue','red','linen','oak','honey','clay','gold','teal')
PAIR = (-1,1)
FRONT = (pi/2,0,0)


def patch_grid(w,d,z,cols=4,rows=2, mats=P[:4], thickness=.035, yoff=0):
    cw, ch = w/cols, d/rows
    for j in range(rows):
        for i in range(cols):
            box(((i-(cols-1)/2)*cw,yoff+(j-(rows-1)/2)*ch,z),(cw*.96,ch*.96,thickness),mats[(i+j)%len(mats)],.018)


def wooden_legs(w,d,h,m='oak',r=.045):
    for x in PAIR:
        for y in PAIR:
            rod((x*(w/2-.05),y*(d/2-.05),0),(x*(w/2),y*(d/2),h),r,m,n=7)


def button(p,r,m='yellow'):
    cyl(p,r,.035,m,16,FRONT)
    for a in (0,pi/2):
        rod((p[0]-r*.55*cos(a),p[1]-.025,p[2]-r*.55*sin(a)),(p[0]+r*.55*cos(a),p[1]-.025,p[2]+r*.55*sin(a)),.009,'cocoa',n=5)


def spool(p,r,h,m='red'):
    cyl(p,r,h,m,14)
    cyl((p[0],p[1],p[2]+h/2+.018),r*1.22,.036,'oak',14)
    cyl((p[0],p[1],p[2]-h/2-.018),r*1.22,.036,'oak',14)


def quilt_top(w,d,z):
    patch_grid(w,d,z,5,3,("pink","sky","sage","yellow","blue","red"),.045)
    for x in (-w*.32,0,w*.32):
        rod((x,-d/2,z+.028),(x,d/2,z+.028),.008,'linen',n=5)
    for y in (-d*.28,0,d*.28):
        rod((-w/2,y,z+.029),(w/2,y,z+.029),.008,'linen',n=5)


def patchwork_sofa():
    wooden_legs(1.65,.72,.22,'walnut')
    box((0,0,.31),(1.82,.82,.25),'linen',.08)
    for i,x in enumerate((-.63,-.21,.21,.63)):
        box((x,0,.59),(.4,.72,.42),P[i],.1)
    box((0,.04,.83),(1.76,.66,.22),'pink',.1)
    for x,m in zip((-.66,-.22,.22,.66),('sky','sage','yellow','blue')):
        box((x,-.03,.85),(.36,.58,.18),m,.07)
    for x in PAIR: button((x*.47,-.38,.57),.045,'yellow')
    finish('patchwork_sofa','动森彩色拼布双人软包沙发','living','floor',price=2480,interact='sit')


def patchwork_armchair():
    wooden_legs(.72,.7,.2,'honey')
    box((0,0,.34),(.86,.8,.28),'blue',.09)
    box((0,.19,.75),(.82,.25,.8),'red',.1)
    box((0,-.17,.72),(.73,.5,.3),'yellow',.11)
    for x in PAIR:
        box((x*.43,0,.63),(.16,.78,.63),'sage',.055)
        button((x*.36,-.42,.64),.035,'pink')
    patch_grid(.68,.42,.86,3,2,('pink','sky','linen'),.028,yoff=-.18)
    finish('patchwork_armchair','撞色拼布单人扶手休闲椅','living','floor',price=1680,interact='sit')


def patchwork_quilt_bed():
    wooden_legs(1.45,1.9,.2,'walnut')
    box((0,0,.28),(1.62,2.06,.2),'oak',.05)
    box((0,.89,.74),(1.6,.13,.92),'sky',.05)
    box((0,0,.46),(1.5,1.82,.16),'linen',.04)
    quilt_top(1.48,1.75,.58)
    for x in PAIR:
        box((x*.37,-.48,.71),(.6,.4,.22),('pink','sage')[x==1],.08)
    finish('patchwork_quilt_bed','拼布被面彩色方格双人床','bedroom','floor',price=3280,interact='lie')


def patchwork_low_table():
    wooden_legs(1.18,.68,.34,'oak',.055)
    patch_grid(1.32,.78,.39,4,2,('red','yellow','teal','blue'),.07)
    box((0,0,.445),(1.38,.82,.06),'honey',.025)
    for x in (-.42,0,.42): button((x,-.43,.48),.03,'pink')
    finish('patchwork_low_table','彩色拼木方块低矮大茶几','living','floor',support_top_y=.48)


def patchwork_dining_chair():
    wooden_legs(.48,.48,.43,'honey',.035)
    box((0,0,.48),(.58,.56,.1),'yellow',.05)
    box((0,.2,.94),(.56,.12,.9),'red',.045)
    box((0,-.03,.69),(.5,.45,.24),'pink',.08)
    for x in PAIR: rod((x*.2,.0,.54),(x*.25,.16,1.22),.022,'oak',n=6)
    button((0,-.28,.7),.035,'blue')
    finish('patchwork_dining_chair','拼布圆润软垫餐椅','kitchen','floor',interact='sit')


def patchwork_cutting_table():
    wooden_legs(1.52,.82,.68,'oak',.055)
    box((0,0,.73),(1.72,.94,.13),'linen',.04)
    box((0,-.03,.81),(1.57,.75,.08),'sage',.022)
    for x,m in zip((-.57,-.19,.19,.57),('pink','sky','yellow','blue')):
        box((x,-.42,.88),(.3,.09,.24),m,.025)
        rod((x,-.44,.91),(x+.1,-.5,.91),.012,'red',n=5)
    for x in PAIR: box((x*.5,.26,.39),(.44,.08,.2),'red',.02)
    finish('patchwork_cutting_table','缝纫工坊宽大裁剪工作台','workshop','floor',support_top_y=.86)


def patchwork_dress_form():
    cyl((0,0,.06),.32,.08,'oak',16)
    rod((0,0,.1),(0,0,.64),.035,'honey')
    lathe((0,0,.7),[(.24,.46),(.31,.58),(.26,.85),(.22,1.06),(.11,1.22)],'linen',20,aspect=.72)
    box((0,-.22,.76),(.32,.035,.3),'pink',.02)
    for x,m in zip((-.12,0,.12),('sky','yellow','red')): button((x,-.26,.82),.028,m)
    finish('patchwork_dress_form','裁缝亚麻人台模特展示架','workshop','floor',price=1540)


def patchwork_yarn_shelf():
    box((0,0,1.02),(1.38,.44,2.04),'oak',.035)
    for z in (.37,.76,1.16,1.55): box((0,-.24,z),(1.26,.06,.055),'honey',.018)
    for i,x in enumerate((-.45,-.15,.15,.45)):
        for j,z in enumerate((.22,.62,1.02,1.42)):
            ball((x,-.31,z),(.25,.22,.25),P[(i+j)%6],n=8,k=5)
            rod((x-.08,-.43,z),(x+.08,-.43,z+.06),.008,'gold',n=5)
    finish('patchwork_yarn_shelf','多格彩色毛线团木质高货架','workshop','floor',price=1890)


def patchwork_treadle_sewing():
    box((0,0,.86),(1.34,.6,.11),'oak',.035)
    for x in PAIR:
        rod((x*.48,0,.05),(x*.48,0,.81),.05,'walnut')
        box((x*.48,0,.05),(.42,.42,.08),'honey',.025)
    cyl((0,.02,1.04),.27,.32,'teal',16,FRONT)
    box((-.24,-.05,1.28),(.55,.34,.1),'linen',.025)
    rod((-.18,-.28,1.22),(.18,-.28,1.22),.018,'silver')
    cyl((.04,-.27,1.26),.07,.05,'gold',12,FRONT)
    finish('patchwork_treadle_sewing','复古脚踏木质老式缝纫机台','workshop','floor',support_top_y=.93)


def patchwork_weaving_loom():
    for x in PAIR: rod((x*.62,0,0),(x*.62,0,1.85),.06,'oak')
    rod((-.7,0,1.82),(.7,0,1.82),.07,'honey')
    rod((-.58,0,.27),(.58,0,.27),.045,'walnut')
    box((0,-.04,1.02),(1.08,.12,.88),'linen',.025)
    for i,m in enumerate(('red','blue','yellow','sage','pink','teal','red')):
        box((-.48+i*.16,-.13,1.02),(.13,.04,.78),m,.01)
    for i in range(7): rod((-.52+i*.17,-.16,.65),(-.52+i*.17,-.16,1.4),.009,'gold',n=5)
    finish('patchwork_weaving_loom','落地原木立式手工织布机','workshop','floor',price=2250)


def patchwork_button_stool():
    cyl((0,0,.34),.4,.14,'blue',20)
    cyl((0,0,.47),.28,.18,'pink',20)
    for a,m in zip((0,pi/2,pi,3*pi/2),('yellow','red','sage','sky')): button((.17*cos(a),-.28,.51),.07,m)
    wooden_legs(.48,.48,.3,'honey',.04)
    finish('patchwork_button_stool','撞色大纽扣造型彩色矮凳','living','floor',interact='sit')


def patchwork_fabric_roll_rack():
    wooden_legs(.82,.46,.08,'oak',.03)
    for x in (-.3,0,.3):
        rod((x,-.16,.1),(x,-.16,1.22),.03,'honey')
        cyl((x,-.16,.46),.17,.72,('pink','sky','sage')[int((x+.3)*5)%3],16,FRONT)
        rod((x,-.16,.08),(x,-.16,.86),.014,'walnut')
    box((0,0,1.24),(.94,.5,.08),'oak',.025)
    finish('patchwork_fabric_roll_rack','彩色布卷斜插立式收纳桶架','workshop','floor',price=1180)


def patchwork_pottery_wheel():
    cyl((0,0,.45),.46,.1,'teal',24)
    cyl((0,0,.29),.3,.28,'oak',20)
    cyl((0,0,.13),.2,.08,'honey',16)
    lathe((0,0,.56),[(.12,0),(.17,.08),(.23,.18),(.14,.31),(.08,.4)],'clay',18)
    box((-.52,0,.33),(.16,.46,.3),'yellow',.035)
    for x in PAIR: button((x*.25,-.48,.48),.03,'pink')
    finish('patchwork_pottery_wheel','电动拉坯机陶艺手作台','workshop','floor',price=1760)


def patchwork_artist_easel():
    for x in (-.48,0,.48): rod((0,.1,0),(x,.1,1.6),.035,'oak')
    box((0,-.02,1.02),(.78,.07,.9),'linen',.025)
    box((0,-.075,1.02),(.68,.025,.8),'sky',.01)
    for p,m in [((-.2,-.11,1.2),'red'),((.16,-.11,1.03),'yellow'),((.05,-.11,.82),'teal')]: ball(p,(.18,.03,.18),m,n=10,k=6)
    rod((-.43,-.1,.61),(.43,-.1,.61),.025,'honey')
    finish('patchwork_artist_easel','画家实木三脚大画架配彩画','workshop','floor',price=1320)


def patchwork_craft_cart():
    box((0,0,.62),(1.15,.62,.12),'oak',.035)
    for x in PAIR: rod((x*.45,0,.08),(x*.45,0,.58),.038,'walnut')
    for x in PAIR: cyl((x*.42,-.02,.06),.12,.06,'blue',16,FRONT)
    for i,x in enumerate((-.35,0,.35)):
        box((x,-.34,.37),(.28,.08,.24),P[i+2],.02)
        box((x,-.34,.83),(.28,.08,.24),P[i+3],.02)
    rod((-.47,.22,.92),(.47,.22,.92),.025,'honey')
    finish('patchwork_craft_cart','手作木工工具收纳大推车','workshop','floor',support_top_y=.68)


def patchwork_quilt_rug():
    quilt_top(1.85,1.34,.025)
    box((0,0,-.005),(1.92,1.41,.025),'linen',.025)
    for x in (-.92,.92):
        for y in (-.64,.64): rod((x*.99,y*.99,.06),(x*1.04,y*1.04,.06),.018,'red',n=5)
    finish('patchwork_quilt_rug','彩色方块拼接手工被褥地毯','soft','floor',price=720)


def patchwork_fabric_floor_lamp():
    cyl((0,0,.04),.4,.08,'oak',20)
    rod((0,0,.08),(0,0,1.38),.035,'honey')
    lathe((0,0,1.52),[(.08,0),(.3,.12),(.46,.35),(.5,.48)],'linen',20,pleats=.12)
    for i,m in enumerate(('pink','sky','yellow','sage','red','blue')):
        box((.34*cos(i*tau/6),-.34,1.48+.12*sin(i*tau/6)),(.16,.035,.16),m,.01,rot=(0,i*tau/6,0))
    finish('patchwork_fabric_floor_lamp','拼接布艺圆罩原木落地灯','living','floor',price=1280,interact='toggle_light')


def patchwork_cubby_cabinet():
    box((0,0,1.0),(1.38,.5,1.98),'oak',.04)
    for i in range(3):
        for j in range(3):
            x=(i-1)*.4; z=.42+j*.56
            box((x,-.28,z),(.34,.06,.44),('pink','sky','sage','yellow','blue')[((i+j)%5)],.02)
            button((x,-.33,z),.028,'gold')
    box((0,0,2.03),(1.48,.57,.08),'honey',.025)
    finish('patchwork_cubby_cabinet','彩色格子抽屉手工艺收纳柜','workshop','floor',support_top_y=2.07)


def patchwork_knitting_basket():
    lathe((0,0,.45),[(.42,0),(.48,.12),(.5,.62),(.38,.8)],'cane',20,aspect=.8)
    for z in (.15,.35,.56): ring((0,0,z),.43,.018,'honey',n=24,k=5)
    for a in (-.6,.6): curve([(a*.45,0,.8),(a*.5,.02,1.0),(a*.42,.02,1.25)],.025,'oak')
    ball((-.12,-.03,.75),(.35,.3,.35),'pink',n=12,k=7)
    ball((.15,-.02,.82),(.3,.25,.3),'sky',n=12,k=7)
    for x in PAIR: rod((x*.08,-.27,.96),(x*.36,-.29,1.36),.012,'honey',n=5)
    finish('patchwork_knitting_basket','大型藤编毛线球与织针落地篮','workshop','floor',price=980)


def patchwork_quilt_ladder():
    for x in PAIR: rod((x*.34,.0,0),(x*.5,.04,1.78),.045,'oak')
    for z in (.32,.72,1.12,1.52): rod((-.39,.02,z),(.39,.02,z),.03,'honey')
    box((0,-.05,1.1),(.76,.035,.72),'pink',.02)
    patch_grid(.72,.68,1.1,3,3,('sky','yellow','sage','red'),.026,yoff=-.08)
    finish('patchwork_quilt_ladder','原木折梯挂彩色拼布被毯架','workshop','floor',price=1090)


def patchwork_dressing_screen():
    for x,a,m in [(-.66,-.18,'pink'),(0,0,'sky'),(.66,.18,'sage')]:
        box((x,0,.8),(.62,.08,1.6),m,.025,rot=(0,a,0))
        patch_grid(.5,1.35,.8,2,3,('yellow','red','blue'),.018,yoff=-.08)
        rod((x,-.12,.08),(x,.0,1.55),.025,'oak')
    finish('patchwork_dressing_screen','撞色布艺三折裁缝试衣屏风','workshop','floor',price=1540)


def patchwork_drying_rack():
    for x in PAIR: rod((x*.48,0,0),(x*.48,0,1.72),.04,'oak')
    for z in (.35,.78,1.21,1.58):
        rod((-.55,0,z),(.55,0,z),.03,'honey')
        for x in (-.36,-.12,.12,.36):
            cyl((x,-.03,z+.08),.08,.13,('clay','pink','sky','yellow')[int((x+.4)*6)%4],16,FRONT)
    box((0,.08,1.76),(1.18,.2,.07),'linen',.02)
    finish('patchwork_drying_rack','手作彩泥与陶瓷晾干多层架','workshop','floor',price=1240)


def patchwork_mini_sewing_machine():
    box((0,0,.12),(.82,.5,.12),'mint',.035)
    box((-.18,0,.34),(.42,.32,.42),'cream',.04)
    box((.16,0,.59),(.1,.25,.62),'pink',.02)
    cyl((.16,-.18,.58),.1,.05,'gold',14,FRONT)
    rod((-.02,-.27,.44),(.43,-.27,.44),.014,'silver',n=5)
    spool((-.1,-.19,.59),.08,.16,'sky')
    button((-.29,-.27,.24),.035,'red')
    finish('mini_sewing_machine','奶油薄荷便携式台式缝纫机','workshop','tabletop',price=980)


def patchwork_pincushion():
    lathe((0,0,.13),[(.22,0),(.28,.07),(.25,.18),(.12,.28)],'berry',18)
    ball((0,-.01,.31),(.44,.35,.3),'pink',n=14,k=8)
    for a in range(8):
        t=a*tau/8; rod((.13*cos(t),-.2,.31+.1*sin(t)),(.13*cos(t),-.2,.51+.1*sin(t)),.007,'gold',n=5)
    ball((-.05,-.25,.31),(.12,.04,.12),'red',n=10,k=6)
    finish('pincushion','草莓番茄造型大针插与珠针','crafts','tabletop',price=420)


def patchwork_spool_rack():
    box((0,0,.06),(.76,.4,.12),'oak',.025)
    for i,x in enumerate((-.27,0,.27)):
        rod((x,0,.1),(x,0,.72+.12*i),.018,'honey')
        spool((x,0,.35+.12*i),.11,.22,('pink','sky','sage')[i])
        for y in (-.15,.15): box((x,y,.1),(.12,.08,.08),'yellow',.01)
    finish('spool_rack','木质多层彩色线轴宝塔架','crafts','tabletop',price=510)


def patchwork_button_tin():
    cyl((0,0,.14),.34,.24,'red',20)
    cyl((0,0,.27),.36,.045,'silver',20)
    ring((0,0,.295),.29,.018,'gold',n=20,k=5)
    for i,m in enumerate(('pink','sky','yellow','sage')): button((-.15+.1*i,-.32,.18),.036,m)
    box((0,-.03,.33),(.28,.04,.1),'linen',.015)
    finish('button_tin','复古铁皮纽扣与花边收纳盒','crafts','tabletop',price=360)


def patchwork_yarn_bowl():
    lathe((0,0,.04),[(.32,0),(.36,.05),(.34,.19),(.26,.25)],'honey',20,aspect=.85)
    ball((-.11,-.02,.2),(.29,.25,.29),'pink',n=12,k=7)
    ball((.16,-.02,.22),(.25,.21,.25),'blue',n=12,k=7)
    for a in (-.4,.4): rod((a*.25,-.18,.27),(a*.8,-.25,.72),.013,'oak',n=5)
    finish('yarn_bowl','撞色编织毛线球与竹棒针篮','crafts','tabletop',price=440)


def patchwork_tailor_tools():
    box((0,0,.06),(1.0,.5,.12),'linen',.04)
    rod((-.25,-.1,.13),(.15,-.1,.13),.025,'silver')
    rod((-.25,-.1,.13),(-.38,-.1,.36),.022,'silver')
    cyl((.33,-.07,.16),.13,.08,'yellow',16,FRONT)
    box((-.05,.1,.16),(.18,.12,.14),'blue',.02)
    rod((.12,.1,.24),(.35,.1,.24),.01,'red',n=5)
    for x,m in zip((-.4,-.2,0,.2),('pink','sky','sage','red')): button((x,-.27,.13),.025,m)
    finish('tailor_tools','裁缝剪刀软尺与划粉工具盘','crafts','tabletop',price=390)


def patchwork_embroidery_kit():
    ring((0,0,.16),.29,.035,'oak',FRONT,n=24,k=6)
    ring((0,-.01,.16),.22,.014,'linen',FRONT,n=24,k=5)
    for a,m in enumerate(('red','pink','yellow','blue','sage','teal')):
        t=a*tau/6; rod((.05*cos(t),-.08,.16+.05*sin(t)),(.26*cos(t),-.12,.16+.13*sin(t)),.01,m,n=5)
    for x,m in zip((-.32,-.16,0,.16,.32),('pink','blue','yellow','red','sage')): spool((x,-.05,.1),.05,.13,m)
    finish('embroidery_kit','刺绣木绷子与五彩绣线组','crafts','tabletop',price=460)


def patchwork_paint_palette():
    shape((0,0,.08),[(-.42,0),(-.3,.2),(.05,.28),(.4,.12),(.43,-.16),(.18,-.26),(-.28,-.23)],.1,'oak',FRONT)
    for x,z,m in [(-.23,.15,'red'),(-.02,.2,'yellow'),(.2,.13,'blue'),(.27,-.08,'sage'),(-.1,-.14,'pink')]: ball((x,-.08,z+.08),(.12,.04,.12),m,n=10,k=6)
    box((.48,.02,.2),(.2,.22,.38),'linen',.02)
    for x,m in zip((.44,.51,.58),('red','blue','yellow')): rod((x,-.13,.35),(x+.06,-.13,.7),.012,'honey',n=5)
    finish('paint_palette','调色盘画笔筒与水彩颜料盒','crafts','tabletop',price=430)


def patchwork_clay_sculpt_set():
    box((0,0,.06),(.88,.45,.12),'oak',.025)
    for x,m in zip((-.3,-.1,.1,.3),('pink','sky','yellow','sage')): ball((x,-.02,.18),(.18,.16,.18),m,n=10,k=6)
    for i,a in enumerate((-0.3,-.1,.1,.3)):
        rod((a,.18,.1),(a+.04,.18,.52),.012,'honey',n=5)
        cyl((a,.18,.55),.025,.12,'silver',10,FRONT)
    finish('clay_sculpt_set','迷你手工彩泥粘土工具套组','crafts','tabletop',price=380)


def patchwork_rag_bear():
    ball((0,0,.35),(.48,.32,.58),'linen',n=14,k=8)
    ball((0,-.02,.83),(.55,.4,.5),'pink',n=14,k=8)
    for x in PAIR:
        ball((x*.29,0,1.14),(.2,.18,.2),('sky','yellow')[x==1],n=10,k=6)
        ball((x*.28,-.25,.79),(.17,.13,.17),'sage',n=10,k=6)
        button((x*.12,-.3,.86),.025,'cocoa')
    button((0,-.3,.69),.035,'red')
    box((0,-.34,.94),(.25,.03,.08),'blue',.01)
    finish('rag_bear','拼布小熊造型手作布偶摆件','toys','tabletop',price=520)


def patchwork_origami_station():
    box((0,0,.05),(.9,.55,.1),'linen',.025)
    for i,m in enumerate(('pink','sky','yellow','sage')):
        shape((-.28+i*.19,-.02,.14),[(-.12,0),(0,.13),(.14,0),(0,-.12)],.025,m)
    box((.32,.02,.21),(.18,.18,.3),'red',.02)
    for a in (-.3,0,.3): rod((.32+a*.12,-.12,.25),(.32+a*.12,-.12,.63),.009,'silver',n=5)
    finish('origami_station','折纸彩纸堆与剪纸花边剪','crafts','tabletop',price=350)


def patchwork_scrapbook_kit():
    box((0,0,.12),(.72,.52,.2),'blue',.04)
    box((0,-.27,.18),(.62,.03,.3),'pink',.01)
    for x,m in zip((-.2,0,.2),('yellow','red','sage')): box((x,-.3,.2),(.12,.02,.18),m,.006)
    cyl((-.28,.03,.27),.08,.04,'gold',12,FRONT)
    box((.2,.03,.28),(.2,.18,.05),'linen',.01)
    button((0,.28,.24),.03,'teal')
    finish('scrapbook_kit','蜡印封漆与手账贴纸收纳盒','crafts','tabletop',price=410)


def patchwork_handpainted_vase():
    lathe((0,0,.05),[(.22,0),(.28,.08),(.26,.25),(.18,.43),(.14,.62)],'clay',20)
    ring((0,0,.65),.14,.025,'gold',n=20,k=5)
    for a,m in enumerate(('teal','yellow','pink','blue')):
        t=a*tau/4; leaf((.02*cos(t),-.16,.32),(.22*cos(t),-.19,.5+.12*sin(t)),.06,m)
    finish('handpainted_vase','手绘彩陶双耳素胚小花瓶','crafts','tabletop',price=480)


def patchwork_fabric_lamp():
    cyl((0,0,.04),.26,.08,'oak',16)
    rod((0,0,.08),(0,0,.43),.025,'gold')
    lathe((0,0,.57),[(.08,0),(.22,.1),(.3,.3)],'linen',18,pleats=.15)
    for i,m in enumerate(('pink','sky','yellow','sage','red')):
        box((.18*cos(i*tau/5),-.22,.55+.08*sin(i*tau/5)),(.12,.03,.13),m,.008)
    finish('fabric_lamp','复古彩色布罩小蘑菇台灯','crafts','tabletop',price=460,interact='toggle_light')


def patchwork_bead_box():
    box((0,0,.12),(.7,.46,.22),'oak',.035)
    box((0,-.25,.2),(.62,.035,.3),'linen',.012)
    for i,x in enumerate((-.24,-.08,.08,.24)):
        cyl((x,0,.27),.065,.11,('red','yellow','blue','pink')[i],12)
        ball((x,.02,.36),(.08,.08,.08),('pink','sky','sage','yellow')[i],n=10,k=6)
    rod((-.29,-.29,.3),(.29,-.29,.3),.014,'gold',n=5)
    finish('bead_box','串珠彩虹手链DIY分隔珠盒','crafts','tabletop',price=390)


def patchwork_crochet_mug():
    lathe((0,0,.08),[(.18,0),(.2,.05),(.19,.3)],'cream',18)
    torus = ring((0,0,.2),.21,.025,'pink',n=20,k=5)
    ring((0,0,.38),.15,.02,'teal',n=20,k=5)
    for a in range(6): leaf((.08*cos(a*tau/6),-.19,.2+.05*sin(a*tau/6)),(.16*cos(a*tau/6),-.22,.26+.11*sin(a*tau/6)),.035,('pink','yellow','sage')[a%3])
    cyl((.31,0,.22),.1,.05,'honey',12,FRONT)
    finish('crochet_mug','钩针小花杯垫与手作陶杯','crafts','tabletop',price=410)


def patchwork_whittling_set():
    box((0,0,.06),(.88,.44,.12),'oak',.025)
    ball((.17,0,.2),(.3,.2,.22),'honey',n=12,k=7)
    ball((.2,-.18,.23),(.08,.03,.08),'dark',n=10,k=6)
    for x in (-.32,-.18,-.04): rod((x,-.04,.12),(x+.08,-.04,.52),.015,'walnut',n=5)
    cyl((-.32,-.04,.1),.04,.1,'silver',10,FRONT)
    finish('whittling_set','迷你木雕雕刻刀与小木猪胚','crafts','tabletop',price=450)


def patchwork_sachet_basket():
    lathe((0,0,.06),[(.24,0),(.32,.08),(.3,.28),(.22,.38)],'cane',18,aspect=.8)
    for z in (.14,.3): ring((0,0,z),.28,.018,'honey',n=20,k=5)
    ball((-.1,-.02,.25),(.2,.15,.17),'pink',n=10,k=6)
    ball((.12,-.03,.24),(.17,.14,.16),'sage',n=10,k=6)
    for x,m in zip((-.2,-.07,.07,.2),('red','yellow','blue','pink')): leaf((x,-.2,.28),(x+.04,-.24,.44),.04,m)
    finish('sachet_basket','手作布艺干花香包小礼篮','crafts','tabletop',price=430)


def patchwork_embroidery_hoops():
    for x,m in zip((-.46,0,.46),('pink','sky','sage')):
        ring((x,0,.46),.34,.045,'oak',FRONT,n=24,k=6)
        box((x,-.03,.46),(.55,.025,.55),'linen',.01)
        for a,c in enumerate(('red','yellow','teal','blue')):
            leaf((x+.03*cos(a*tau/4),-.08,.46+.03*sin(a*tau/4)),(x+.2*cos(a*tau/4),-.1,.46+.2*sin(a*tau/4)),.05,c)
        rod((x-.34,-.02,.84),(x+.34,-.02,.84),.018,m,n=5)
    finish('embroidery_hoops','五彩绣绷花卉刺绣三连墙饰','wall','wall',price=620)


def patchwork_star_quilt_wall():
    box((0,0,.48),(1.35,.05,.95),'linen',.012)
    for i,m in enumerate(('pink','sky','yellow','sage','red')):
        star((-.42+(i%3)*.42,-.06,.2+(i//3)*.42),.2,.03,m,FRONT)
    rod((-.74,-.01,.98),(.74,-.01,.98),.026,'oak',n=6)
    for x in (-.62,-.31,0,.31,.62): rod((x,-.035,-.04),(x,-.05,.08),.01,'red',n=5)
    finish('star_quilt_wall','彩色拼布星星大挂毯','wall','wall',price=680)


def patchwork_wall_spool_board():
    box((0,0,.5),(1.25,.06,1.0),'oak',.02)
    for i,x in enumerate((-.42,-.14,.14,.42)):
        rod((x,-.07,.2),(x,-.07,.84),.018,'honey',n=5)
        for z,m in ((.32,'pink'),(.62,'sky')): spool((x,-.13,z),.1,.18,m)
    for x,m in zip((-.5,-.25,0,.25,.5),('red','yellow','sage','blue','pink')): button((x,-.1,.1),.035,m)
    finish('wall_spool_board','实木钉板彩色线轴墙面收纳架','wall','wall',price=590)


def patchwork_felt_rainbow_wall():
    box((0,0,.38),(1.2,.05,.72),'sky',.03)
    for i,m in enumerate(('red','yellow','sage','blue','pink')):
        ring((0,-.07,.4),.48-i*.075,.035,m,FRONT,n=24,k=6)
    for x,m in zip((-.42,-.2,0,.2,.42),('pink','yellow','blue','sage','red')):
        ball((x,-.12,.0),(.16,.12,.16),m,n=10,k=6)
    finish('felt_rainbow_wall','手工羊毛毡彩虹云朵毛球挂饰','wall','wall',price=540)


def patchwork_button_clock():
    ring((0,0,.52),.43,.06,'yellow',FRONT,n=28,k=7)
    cyl((0,-.03,.52),.36,.06,'pink',24,FRONT)
    for i,m in enumerate(('red','blue','sage','teal')): button((.25*cos(i*pi/2),-.1,.52+.25*sin(i*pi/2)),.045,m)
    rod((0,-.12,.52),(.0,-.12,.73),.014,'cocoa',n=5)
    rod((0,-.12,.52),(.18,-.12,.52),.012,'cocoa',n=5)
    finish('button_clock','拼布大纽扣造型彩色挂钟','wall','wall',price=620)


def patchwork_pocket_organizer():
    box((0,0,.52),(1.2,.04,1.2),'linen',.015)
    for j,m in enumerate(('pink','sky','sage')):
        for i in range(3):
            x=-.38+i*.38; z=.2+j*.34
            box((x,-.1,z),(.3,.08,.28),m,.03)
            box((x,-.16,z+.05),(.23,.03,.18),('yellow','red','blue')[i],.015)
    rod((-.67,-.03,1.15),(.67,-.03,1.15),.028,'oak',n=6)
    for x in (-.45,0,.45): button((x,-.18,.92),.03,'gold')
    finish('pocket_organizer','布艺口袋多层壁挂工具收纳袋','wall','wall',price=630)


def patchwork_bunting_garland():
    rod((-.78,0,.82),(.78,0,.82),.018,'honey',n=6)
    for i,m in enumerate(('pink','yellow','sky','red','sage','blue','teal')):
        x=-.67+i*.22; z=.79-.28*sin(i*pi/6)
        shape((x,-.05,z),[(-.095,.08),(.095,.08),(0,-.17)],.035,m,FRONT)
        button((x,-.09,z+.01),.022,'gold')
    finish('bunting_garland','彩色彩旗三角形布艺壁挂串','wall','wall',price=480)


def patchwork_pompom_mobile():
    ring((0,0,-.02),.48,.035,'gold',n=28,k=6)
    rod((0,0,0),(0,0,-.7),.018,'linen',n=5)
    for i,m in enumerate(('pink','sky','yellow','sage','red','blue')):
        t=i*tau/6; x=.4*cos(t); y=.4*sin(t)
        rod((0,0,-.08),(x,y,-.45),.011,'linen',n=5)
        ball((x,y,-.6),(.18,.18,.18),m,n=10,k=6)
        for a in range(3): rod((x,y,-.68),(x+.08*cos(a*tau/3),y+.08*sin(a*tau/3),-.82),.009,m,n=5)
    cyl((0,0,-.78),.08,.08,'honey',12)
    finish('pompom_mobile','彩色毛线球流苏梦幻圆环吊饰','ceiling','ceiling',price=720)


def patchwork_quilt_pendant():
    rod((0,0,0),(0,0,-.28),.025,'honey')
    cyl((0,0,-.34),.12,.08,'oak',14)
    lathe((0,0,-.45),[(.14,0),(.34,-.08),(.53,-.3),(.58,-.42)],'linen',24,pleats=.12)
    for i,m in enumerate(('pink','sky','yellow','sage','red','blue')):
        box((.32*cos(i*tau/6),-.3,-.58+.12*sin(i*tau/6)),(.2,.04,.16),m,.012,rot=(0,i*tau/6,0))
    cyl((0,0,-.88),.08,.04,'glow',12)
    finish('quilt_pendant','撞色拼接布艺波浪伞形吊灯','ceiling','ceiling',price=980,interact='toggle_light')


def patchwork_paper_crane_mobile():
    rod((0,0,0),(0,0,-.25),.02,'oak',n=6)
    ring((0,0,-.3),.42,.018,'gold',n=20,k=5)
    for i,m in enumerate(('pink','sky','yellow','sage','red')):
        t=i*tau/5; x=.32*cos(t); y=.32*sin(t)
        rod((x,y,-.3),(x,y,-.65),.009,'linen',n=5)
        shape((x,y,-.74),[(-.11,0),(0,.1),(.14,.02),(.02,-.06)],.06,m,FRONT)
        star((x,y,-.93),.08,.035,('yellow','pink','sky')[i%3],FRONT)
    finish('paper_crane_mobile','手工折纸彩鹤与纸星星吊串','ceiling','ceiling',price=640)


def build():
    patchwork_sofa(); patchwork_armchair(); patchwork_quilt_bed(); patchwork_low_table(); patchwork_dining_chair()
    patchwork_cutting_table(); patchwork_dress_form(); patchwork_yarn_shelf(); patchwork_treadle_sewing(); patchwork_weaving_loom()
    patchwork_button_stool(); patchwork_fabric_roll_rack(); patchwork_pottery_wheel(); patchwork_artist_easel(); patchwork_craft_cart()
    patchwork_quilt_rug(); patchwork_fabric_floor_lamp(); patchwork_cubby_cabinet(); patchwork_knitting_basket(); patchwork_quilt_ladder()
    patchwork_dressing_screen(); patchwork_drying_rack()
    patchwork_mini_sewing_machine(); patchwork_pincushion(); patchwork_spool_rack(); patchwork_button_tin(); patchwork_yarn_bowl(); patchwork_tailor_tools()
    patchwork_embroidery_kit(); patchwork_paint_palette(); patchwork_clay_sculpt_set(); patchwork_rag_bear(); patchwork_origami_station(); patchwork_scrapbook_kit()
    patchwork_handpainted_vase(); patchwork_fabric_lamp(); patchwork_bead_box(); patchwork_crochet_mug(); patchwork_whittling_set(); patchwork_sachet_basket()
    patchwork_embroidery_hoops(); patchwork_star_quilt_wall(); patchwork_wall_spool_board(); patchwork_felt_rainbow_wall(); patchwork_button_clock(); patchwork_pocket_organizer(); patchwork_bunting_garland()
    patchwork_pompom_mobile(); patchwork_quilt_pendant(); patchwork_paper_crane_mobile()
