"""Nordic rattan · curved ash, woven panels and linen upholstery."""
from kit import *

SERIES_LABEL = '北欧藤编暖居'

FRONT = (pi/2,0,0)
SIDES = (-1,1)


def legs(w,d,h,r=.037,spread=.07,m='honey'):
    for i in SIDES:
        for j in SIDES:
            rod((i*(w/2+spread),j*(d/2+spread),0),(i*w/2,j*d/2,h),r*.66,m,r)


def bead(p,r,m='gold',n=8):
    ball(p,(2*r,)*3,m,n=n,k=5)


def coffee_table():
    legs(1.14,.53,.42)
    for z,m in [(.15,'honey'),(.425,'oak')]:
        box((0,0,z),(1.36,.73,.07),m,.034,seg=3)
    for i in range(-10,11):
        rod((.056*i,-.31,.19),(.056*i,.31,.19),.015,'cane',n=6)
    for j in range(-4,5):
        rod((-.59,.064*j,.194),(.59,.064*j,.194),.01,'linen',n=5)
    finish('coffee_table','藤格双层茶几','living',support_top_y=.46)


def pillow(p,size,m,rot=ZERO):
    box(p,size,m,.14,rot,4)


def plate(p,r,m='cream'):
    lathe(p,[(r*.63,0),(r,.024),(r,.035),(r*.68,.021)],m)


def weave(x,y,z,w,h):
    box((x,y,z),(w,.026,h),'oak',.01)
    for i in range(-5,6):
        rod((x+i*w/12,y-.018,z-h/2),(x+i*w/12,y-.018,z+h/2),.009,'cane',n=5)
    for i in range(-3,4):
        box((x,y-.024,z+i*h/8),(w,.012,.019),'linen',0)


def drawer(x,y,z,w,h):
    box((x,y,z),(w,.06,h),'oak',.016)
    bead((x,y-.05,z),.034)


def floor():
    legs(.48,.43,.38,.05)
    cyl((0,0,.39),.416,.09,'honey',28)
    ring((0,0,.433),.402,.023,'cane')
    ball((0,0,.49),(.78,.76,.18),'linen',n=20,k=10)
    for i in range(-8,9):
        t = i*pi/17
        rod((.28*sin(t),.265,.46),(.54*sin(t),.32+.09*cos(t),.68+.68*cos(t)),
            .013,'cane',n=6)
    for r in (.4,.54):
        tube([(r*sin(t),.32+.09*cos(t),.68+(r+.14)*cos(t))
              for t in (i*pi/28 for i in range(-14,15))],.027,'honey')
    for j in SIDES:
        curve([(.34*j,-.2,.41),(.39*j,-.2,.68),(.43*j,.12,.74),(.53*j,.32,.68)],.04,'oak')
    finish('peacock','孔雀扇藤编椅','living',price=1680,interact='sit')

    legs(1.5,.59,.24,.055)
    box((0,0,.25),(1.96,.87,.25),'oak',.085)
    for j in SIDES:
        pillow((j*.887,0,.54),(.25,.9,.53),'linen')
        pillow((j*.377,-.064,.45),(.77,.74,.25),'cream')
        pillow((j*.387,.30,.73),(.79,.28,.71),'linen',(-.15,0,0))
        pillow((j*.59,.025,.74),(.39,.22,.38),'sage' if j==1 else 'pastry',(-.32,j*.28,j*.28))
    finish('sofa','奶油双人沙发','living',price=3200,interact='sit')

    legs(1.52,.58,.32)
    box((0,0,.317),(1.89,.8,.125),'walnut',.055)
    pillow((.15,0,.458),(1.63,.77,.22),'sage')
    pillow((-.73,0,.68),(.29,.8,.84),'sage',(0,-.54,0))
    for j in SIDES:
        curve([(-.98,j*.37,1),(-.72,j*.37,.514),(-.41,j*.37,.37),(.78,j*.37,.36)],.035,'honey')
    cyl((-.66,0,.82),.128,.78,'cream',24,FRONT)
    for j in SIDES:
        bead((-.66,j*.389,.82),.045,'honey')
    finish('chaise','鼠尾草午睡榻','living',price=2280,interact='lie')
    coffee_table()

    for j in SIDES:
        lathe((j*.45,0,0),[(.27,0),(.26,.05),(.11,.122),(.06,.36),(.09,.63),(.21,.715)],'honey')
    rod((-.45,0,.22),(.45,0,.22),.04,'oak')
    lathe(ZERO,[(.93,.69),(.971,.717),(.97,.75),(.949,.77)],'oak',36,aspect=.56)
    finish('oval_table','橡木椭圆餐桌','kitchen',price=2180,support_top_y=.77)

    legs(.34,.32,.45)
    lathe(ZERO,[(.261,.411),(.29,.43),(.29,.472),(.26,.49)],'oak',24,aspect=.88)
    for i in range(-3,4):
        rod((i*.068,.215-.011*i*i,.48),(i*.085,.288-.014*i*i,.99-.012*i*i),.016,'honey')
    curve([(.085*i,.288-.014*i*i,.99-.012*i*i) for i in range(-4,5)],.038,'honey',8)
    finish('windsor','温莎梳背餐椅','kitchen',interact='sit')

    for j in SIDES:
        box((j*.37,0,.155),(.09,.36,.31),'oak',.043,(0,-j*.11,0))
    box((0,0,.278),(.99,.47,.1),'honey',.045)
    pillow((0,0,.365),(1,.48,.184),'sage')
    for i in range(-2,3):
        for j in SIDES:
            bead((i*.163,.087*j,.455),.013,'oak')
    finish('bench','苔绿软包换鞋凳','living',interact='sit')

    arch((0,.169,.052),1.17,1.91,.055,'honey')
    arch((0,0,.05),1.19,1.93,.41,'oak',.072)
    for z in (.09,.49,.91,1.32):
        box((0,0,z),(1.1,.409,.06),'oak')
    for i,m in enumerate(('sage','linen','red','walnut','honey','cream','teal')):
        h = .23+.038*(i%3)
        box((-.45+.075*i,0,.52+h/2),(.073,.235,h),m,.009)
    for j in SIDES:
        drawer(j*.26,-.188,.294,.514,.334)
    lathe((0,0,1.35),[(.108,0),(.15,.14),(.068,.24),(.08,.32)],'cream')
    finish('arch','晨光拱门书柜','study',price=3680)

    legs(1.36,.32,.245)
    box((0,0,.48),(1.62,.48,.643),'walnut',.042)
    for j in SIDES:
        weave(.38*j,-.245,.48,.712,.52)
        bead((j*.082,-.296,.49),.035)
    box((0,0,.818),(1.69,.54,.076),'oak',.036)
    finish('credenza','双扉藤编边柜','living',price=2700,support_top_y=.856)

    for i in range(3):
        x = (i-1)*.449
        h = .46*(i+1)
        for j in SIDES:
            box((x+j*.208,0,h/2),(.034,.382,h),'honey',.015)
        for j in range(i+2):
            box((x,0,j*.46+.032),(.45,.4,.063),'oak')
    finish('steps','拾级开放格架','study',price=1240)

    legs(1.34,1.78,.31,.06)
    box((0,0,.29),(1.65,2.11,.21),'oak',.055)
    box((0,.98,.62),(1.69,.116,.93),'honey',.055)
    pillow((0,0,.486),(1.6,1.97,.295),'white')
    pillow((0,-.32,.645),(1.7,1.473,.235),'sage')
    pillow((0,.274,.747),(1.687,.33,.151),'linen')
    for j in SIDES:
        pillow((j*.377,.652,.77),(.711,.44,.265),'cream',(-.16,.015,j*.08))
    finish('bed','林间双枕木床','bedroom',price=4120,interact='lie')

    legs(.37,.29,.2,.03,.036)
    box((0,0,.345),(.58,.48,.419),'honey',.068,seg=4)
    drawer(0,-.233,.416,.49,.176)
    box((0,-.24,.245),(.456,.016,.104),'walnut')
    finish('nightstand','圆角抽屉床头柜','bedroom',support_top_y=.5545)

    legs(1.17,.496,.753,.052,.14)
    box((0,0,.754),(1.61,.748,.086),'oak',.042)
    box((0,.246,.555),(1.19,.052,.294),'honey')
    box((.46,0,.61),(.552,.596,.217),'walnut')
    drawer(.461,-.308,.61,.508,.178)
    finish('desk','斜脚原木写字桌','study',price=1980,support_top_y=.797)

    legs(.39,.357,.452,.031)
    pillow((0,0,.466),(.532,.51,.133),'linen')
    for j in SIDES:
        rod((j*.19,.176,.391),(j*.23,.222,.809),.026,'walnut')
    for z in (.733,.791,.845):
        curve([(-.304,.131,z),(-.189,.226,z),(0,.26,z),(.189,.226,z),(.304,.131,z)],.044,'honey',8)
    finish('study_chair','曲木阅读椅','study',interact='sit')

    arch((0,0,.045),.765,1.789,.094,'walnut')
    arch((0,-.052,.105),.647,1.676,.025,'silver')
    box((0,0,.05),(.826,.393,.1),'oak')
    for j in SIDES:
        rod((j*.273,.028,1.1),(j*.273,.4,.007),.032,'oak')
    finish('mirror','拱顶落地试衣镜','bedroom',price=1350)

    for i in range(3):
        t = i*tau/3
        rod((.415*sin(t),.415*cos(t),0),(-.06*sin(t),-.06*cos(t),1.38),.032,'oak',.049)
    cyl((0,0,1.23),.098,.099,'gold')
    shade(1.3,.41,.43)
    finish('tripod','三脚百褶落地灯','living',price=1900,interact='toggle_light')

    for j in (-1,0,1):
        a = -j*.493
        x,y = j*.539,-abs(j)*.136
        box((x,y,.935),(.553,.045,1.55),'cane',.022,(0,0,a))
        for k in range(-4,5):
            u = k*.052
            rod((x+u*cos(a),y+u*sin(a)-.024,.176),(x+u*cos(a),y+u*sin(a)-.024,1.7),.013,'oak',n=5)
        for k in SIDES:
            rod((x+k*.28*cos(a),y+k*.28*sin(a),0),(x+k*.28*cos(a),y+k*.28*sin(a),1.77),.035,'walnut')
        for z in (.151,.394,1.479,1.719):
            box((x,y,z),(.57,.072,.048),'honey',.017,(0,0,a),1)
    finish('screen','藤影三折屏风','living',price=1750)

    lathe(ZERO,[(.306,0),(.316,.039),(.226,.096),(.058,.122),(.038,1.72)],'walnut')
    for i in range(7):
        a,z = i*2.4,.735+i*.131
        p = (.302*sin(a),.302*cos(a),z+.26)
        rod((0,0,z),p,.036,'oak',.022)
        bead(p,.044,'oak')
    finish('coat_tree','枝桠衣帽架','bedroom')
    plant(False)
    plant(True)

    cyl((0,0,.012),1.064,.024,'cane',64)
    for r,m in ((.92,'honey'),(.875,'cream'),(.623,'cream'),(.08,'linen')):
        ring((0,0,.023),r,.012,m,n=32,k=5)
    for i in range(40):
        t = i*tau/40
        rod((1.04*sin(t),1.04*cos(t),.014),(1.164*sin(t),1.164*cos(t),.014),.022,'linen',.014,n=5)
    finish('rug','麦穗流苏圆毯','soft',price=830)

    for j in SIDES:
        for k in SIDES:
            cyl((j*.406,k*.23,.081),.081,.05,'walnut',16,FRONT)
            cyl((j*.406,k*.23,.081),.036,.063,'gold',12,FRONT)
            rod((j*.406,k*.21,.096),(j*.406,k*.21,.778),.023,'gold')
        curve([(.392,j*.21,.71),(.498,j*.21,.911),(.594,j*.21,.921)],.026,'gold')
    rod((.594,-.21,.921),(.594,.21,.921),.029,'walnut')
    for z in (.191,.718):
        box((0,0,z),(.927,.528,.06),'oak')
        for j in SIDES:
            box((0,j*.25,z+.046),(.91,.022,.084),'honey',.01)
    finish('cart','黄铜双层茶水车','kitchen',price=1250,support_top_y=.748)


def shade(z,r,h):
    lathe((0,0,z),[(r*.96,0),(r,.023),(r*.643,h),(r*.598,h+.018)],'cream',64,pleats=.086)
    ring((0,0,z),r*.953,.014,'gold',n=32)
    ball((0,0,z),(.28,.28,.185),'glow')


def plant(bird):
    lathe(ZERO,[(.23,0),(.31,.301),(.299,.451),(.26,.47)],'clay' if bird else 'oak')
    cyl((0,0,.468),.25,.02,'espresso')
    if not bird:
        for i in range(7):
            ring((0,0,.067*i+.036),.244+min(i,4)*.015,.026,'cane',n=18,k=4)
        rod((0,0,.379),(.04,0,1.779),.036,'walnut',.014)
    for i in range(13):
        t = 2.4*i
        z = .684+i*.082
        r = (.384 if bird else .195)*(1-i*.036)
        a = (r*sin(t),r*cos(t),z)
        rod((0,0,.377 if bird else z-.117),a,.014,'forest',n=6)
        reach = r+(.46 if bird else .29)*(1-i*.04)
        leaf(a,(reach*sin(t),reach*cos(t),z+(.12+i*.04 if bird else .024+i*.012)),
             .278 if bird else .346,['forest','green','moss'][i%3])
    finish('bird' if bird else 'fig','陶盆天堂鸟' if bird else '草篮琴叶榕','plants',price=940)


def build():
    floor()
    small()
    wall_ceiling()


def pot(x,y,z,r,h,m):
    lathe((x,y,z),[(.65*r,0),(r,h*.6),(.89*r,h*.93),(r,h)],m,16)
    cyl((x,y,z+h),r*.84,.008,'espresso',16)


def handle(x,z,r,m):
    curve([(x,0,z+r),(x+r*1.15,0,z+r),(x+r*1.36,0,z),(x,0,z-r)],.012,m)


def croissant(x,y,z,r):
    for i in range(-3,4):
        a = i*.398
        ball((x+r*sin(a),y+r*(cos(a)-.72),z),(.59*r,(1.24-.251*abs(i))*r,
             (1.06-.22*abs(i))*r),'pastry' if i%2 else 'caramel',(0,0,-a),8,5)


def picture(x,y,z,w,h):
    box((x,y,z),(w,.044,h),'walnut',.018)
    box((x,y-.023,z),(w-.036,.012,h-.036),'cream',0)
    box((x,y-.031,z),(w*.77,.009,h*.73),'sky',0)
    cyl((x+.166*w,y-.038,z+.164*h),.084*w,.006,'yellow',16,FRONT)
    shape((x,y-.045,z),[(a*w,b*h) for a,b in [(-.38,-.36),(-.38,-.05),(-.12,.204),
          (.08,-.063),(.264,.03),(.38,-.07),(.38,-.36)]],.006,'teal')
    shape((x,y-.049,z),[(a*w,b*h) for a,b in [(-.38,-.36),(-.38,-.18),(-.2,-.097),
          (.09,-.21),(.38,-.07),(.38,-.36)]],.006,'sage')


def small():
    lathe(ZERO,[(.125,0),(.132,.016),(.08,.046),(.04,.052),(.023,.099)],'gold')
    curve([(0,0,.05),(0,.06,.345),(0,.032,.447),(0,-.082,.446),(0,-.11,.407)],.014,'gold',8)
    lathe((0,-.11,.306),[(.18,0),(.181,.027),(.145,.097),(.082,.12)],
          'bottle',24,aspect=.56)
    ball((0,-.11,.306),(.29,.17,.064),'glow')
    rod((.115,-.117,.32),(.115,-.117,.196),.004,'gold')
    bead((.115,-.117,.195),.012)
    finish('banker','绿玻璃阅读灯','study','tabletop',820,'toggle_light')

    lathe(ZERO,[(.124,0),(.128,.023),(.076,.072),(.046,.199),(.103,.254)],'honey')
    lathe(ZERO,[(.201,.23),(.197,.266),(.164,.34),(.104,.386),(.052,.405)],'glow',24)
    for i in range(16):
        t = i*pi/8
        tube([(r*cos(t),r*sin(t),z) for r,z in [(.2,.229),(.189,.297),(.115,.386),(.025,.417)]],
             .009,'cane')
    for r,z in ((.204,.235),(.184,.3),(.11,.391)):
        ring((0,0,z),r,.011,'honey')
    finish('mushroom','藤编蘑菇夜灯','bedroom','tabletop',760,'toggle_light')

    box((0,0,.018),(.582,.291,.036),'walnut')
    lathe((-.128,0,.033),[(.116,0),(.108,.052),(.081,.178),(.085,.194)],'silver')
    cyl((-.128,0,.235),.076,.021,'walnut')
    bead((-.128,0,.26),.023,'espresso')
    curve([(-.04,0,.083),(.024,0,.128),(.086,0,.326),(.131,0,.342),(.16,0,.312)],.013,'silver')
    handle(-.20,.148,-.076,'walnut')
    rod((.25,.04,.032),(.25,.04,.21),.013,'gold')
    rod((.25,.04,.21),(.131,0,.21),.015,'gold')
    lathe((.131,0,.208),[(.036,0),(.094,.1),(.082,.105),(.045,.019)],'white',18)
    lathe((.131,0,.035),[(.084,0),(.085,.039),(.064,.118),(.074,.143)],'glass',16)
    cyl((.131,0,.069),.08,.064,'espresso')
    finish('pour_over','鹅颈壶手冲咖啡组','cafe','tabletop',1200)

    box((0,0,.123),(.239,.239,.23),'honey',.018)
    for z in (.025,.234):
        box((0,0,z),(.261,.261,.043),'walnut')
    drawer(0,-.108,.124,.172,.115)
    lathe((0,0,.253),[(.08,0),(.109,.042),(.112,.068),(.087,.109),(.026,.129)],'gold')
    rod((0,0,.361),(0,0,.428),.018,'dark')
    rod((0,0,.422),(.166,0,.422),.012,'gold')
    ball((.166,0,.451),(.056,.057,.089),'walnut')
    finish('grinder','手摇胡桃木磨豆机','cafe','tabletop',740)

    rod((0,0,.026),(0,0,.451),.013,'gold')
    ring((0,0,.487),.043,.01,'gold',FRONT)
    cyl((0,0,.028),.095,.056,'gold')
    for z,r in ((.047,.213),(.255,.157)):
        plate((0,0,z),r,'white')
        ring((0,0,z+.032),r,.005,'gold',n=24,k=5)
    for x in SIDES:
        croissant(.098*x,0,.128,.075)
    for i,m in enumerate(('rose','sage','yellow','lilac')):
        p = (.087*sin(i*pi/2),.087*cos(i*pi/2),.314)
        lathe(p,[(.041,-.031),(.054,-.019),(.052,.017),(.043,.033)],m,12)
        cyl(p,.055,.012,'cream',12)
    finish('tea_stand','可颂马卡龙下午茶','cafe','tabletop',1350)

    lathe(ZERO,[(.283,0),(.318,.036),(.312,.052),(.298,.031)],'oak',28,aspect=.736)
    ball((-.103,0,.143),(.268,.26,.227),'white',n=16,k=10)
    cyl((-.103,0,.248),.085,.021,'cream')
    bead((-.103,0,.272),.026)
    curve([(-.021,0,.106),(.046,0,.169),(.086,0,.237)],.028,'white')
    handle(-.192,.156,-.068,'cream')
    for j in SIDES:
        plate((.144,.082*j,.033),.084)
        lathe((.144,.082*j,.055),[(.038,0),(.06,.067),(.054,.072)],'white',16)
        cyl((.144,.082*j,.124),.049,.004,'caramel')
        ring((.205,.082*j,.093),.025,.007,'cream',FRONT,n=12)
    finish('tea_set','白瓷双人茶盘','kitchen','tabletop',620)

    lathe(ZERO,[(.065,0),(.129,.107),(.122,.185),(.056,.268),(.047,.353),(.062,.367)],'linen')
    for i in range(-3,4):
        end = (.068*i,.039*(i%3),.761-.045*abs(i))
        rod((0,0,.277),end,.004,'honey',n=5)
        ball(end,(.047,.048,.18),'cane' if i%2 else 'cream',(0,i*.168,0))
    finish('bunny_grass','兔尾草素烧花瓶','decor','tabletop',520)

    lathe(ZERO,[(.089,0),(.131,.084),(.08,.154),(.107,.239),(.083,.259)],'teal',36,pleats=.19)
    for i in range(-1,2):
        p = (.115*i,0,.537-.049*abs(i))
        rod((0,0,.201),p,.007,'green')
        leaf((.031*i,0,.26),(.212*i,-.071,.423),.079,'moss')
        for j in range(3):
            ball((p[0]+.023*sin(j*tau/3),.024*cos(j*tau/3),p[2]),(.072,.065,.128),
                 ('rose','peach','yellow')[i],(.2*cos(j*tau/3),-.2*sin(j*tau/3),0))
    finish('tulip','郁金香波纹花器','decor','tabletop',590)

    cyl((0,0,.033),.182,.066,'walnut')
    lathe(ZERO,[(.172,.045),(.205,.131),(.183,.246),(.093,.351),(.093,.408)],'glass',24)
    cyl((0,0,.408),.097,.061,'oak')
    for i in range(8):
        t = i*tau/8
        ball((.096*sin(t),.096*cos(t),.078),(.126,.124,.092),'moss' if i%2 else 'sage')
        leaf((0,0,.103),(.14*sin(t),.14*cos(t),.185+.052*(i%3)),.091,'green')
    rod((0,0,.081),(0,0,.216),.019,'cream')
    ball((0,0,.218),(.137,.139,.099),'red')
    finish('garden_jar','森林微景观瓶','plants','tabletop',910)

    pot(0,0,0,.201,.207,'honey')
    for i in range(6):
        ring((0,0,.035+i*.031),.151+min(3,i)*.016,.019,'cane' if i%2 else 'oak',n=20,k=5)
    lathe(ZERO,[(.211,.199),(.218,.23),(.14,.263),(.038,.273)],'cane',24)
    ring((0,0,.297),.037,.014,'walnut',FRONT)
    finish('basket','圆盖藤编收纳筐','decor','tabletop',380)

    cyl((0,0,.021),.166,.042,'walnut')
    curve([(0,.131,.025),(0,.131,.423),(0,.071,.477),(0,0,.445)],.014,'gold')
    lathe(ZERO,[(.115,.277),(.117,.294),(.052,.398),(.028,.439)],'sage')
    ball((0,0,.279),(.169,.169,.076),'glow')
    cyl((0,0,.125),.093,.174,'glass')
    cyl((0,0,.104),.082,.131,'linen')
    rod((0,0,.168),(0,0,.191),.004,'walnut')
    finish('wax','香草融蜡灯','decor','tabletop',660,'toggle_light')

    arch((0,0,0),.398,.341,.124,'oak')
    box((0,-.058,.146),(.353,.062,.175),'walnut')
    for i,digits in enumerate(('10','28')):
        x = (i-.5)*.16
        box((x,-.087,.146),(.152,.016,.143),'dark',.008)
        for j,digit in enumerate(digits):
            for k in {'1':[1,2],'0':[0,1,2,3,4,5],'2':[0,1,6,4,3],'8':range(7)}[digit]:
                u,v = [(0,2),(1,1),(1,-1),(0,-2),(-1,-1),(-1,1),(0,0)][k]
                box((x+(j-.5)*.066+u*.022,-.098,.146+v*.024),
                    (.009 if u else .046,.006,.045 if u else .009),'cream',0)
        box((x,-.104,.146),(.152,.008,.004),'walnut',0)
    finish('flip_clock','拱门翻页小钟','study','tabletop',790)

    box((0,0,.141),(.466,.204,.282),'walnut',.042,seg=4)
    box((0,-.095,.141),(.407,.039,.209),'oak')
    for i in range(12):
        box((-.167+.018*i,-.118,.14),(.011,.009,.16),'espresso',.004,seg=1)
    for z in (.098,.182):
        cyl((.122,-.121,z),.034,.035,'gold',18,FRONT)
    curve([(-.134,0,.263),(-.113,0,.343),(.113,0,.343),(.134,0,.263)],.015,'cane')
    finish('speaker','复古木箱小音响','music','tabletop',880,'play')

    for i,m in enumerate(('teal','red','sage')):
        a = (i%2)*.23
        box((0,0,.034+.068*i),(.401,.302,.067),m,.011,(0,0,a))
        box((.011,-.012,.034+.068*i),(.389,.301,.046),'white',.009,(0,0,a))
    for j in SIDES:
        box((j*.236,0,.136),(.031,.226,.272),'oak')
        box((j*.262,0,.023),(.096,.225,.046),'honey')
    finish('books','山林精装画册','study','tabletop',480)

    lathe(ZERO,[(.104,0),(.139,.023),(.231,.113),(.232,.139),(.215,.137),(.126,.056)],'teal')
    for i in range(7):
        a = i*tau/6
        x,y,z = (.118*sin(a),.118*cos(a),.139) if i<6 else (0,0,.207)
        ball((x,y,z),(.136,.136,.142),'red' if i%3 else 'orange')
        rod((x,y,z+.052),(x+.011,y,z+.101),.006,'walnut',n=5)
        leaf((x,y,z+.079),(x-.057,y,z+.103),.038,'green')
    finish('fruit','苹果与蜜橘果盘','kitchen','tabletop',350)

    lathe(ZERO,[(.175,0),(.25,.115),(.218,.127),(.154,.05)],'oak',24,aspect=.72)
    for i in range(22):
        a = i*pi/11
        rod((.17*cos(a),.126*sin(a),.014),(.252*cos(a),.181*sin(a),.123),.012,'cane',n=6)
    for j in SIDES:
        ball((j*.069,.043,.216),(.117,.124,.452),'pastry',(.302,j*.431,0))
        for i in range(3):
            ball((j*(.091+.024*i),-.016+.015*i,.25+.048*i),(.092,.023,.021),'caramel',(0,-.204,0),8,4)
    croissant(0,-.071,.184,.103)
    finish('bread','小麦香颂面包篮','cafe','tabletop',480)

    for j in SIDES:
        rod((j*.218,-.06,0),(0,0,.585),.017,'oak')
    rod((0,.221,0),(0,0,.557),.017,'honey')
    box((0,-.066,.119),(.485,.117,.037),'oak')
    picture(0,-.061,.312,.41,.348)
    finish('easel','远山水彩小画架','study','tabletop',450)

    pot(0,0,0,.14,.223,'clay')
    for i in range(9):
        a = i*tau/9
        for j in range(6):
            r = min(.164,j*.044+.041)
            bead((r*sin(a),r*cos(a),.25+.044*sin(j*.873)-.054*max(0,j-3)),
                 .033,'sage' if (i+j)%3 else 'green',5)
    finish('pearls','垂珠多肉陶盆','plants','tabletop',370)


def wall_ceiling():
    # Wall pieces use the XZ plane with the finished face toward -Y.
    ring((0,0,0),.42,.035,'cane',FRONT,n=32)
    for i in range(16):
        t=i*tau/16
        rod((.42*cos(t),-.045,.42*sin(t)),(0,-.045,0),.012,'honey')
    cyl((0,-.055,0),.278,.03,'glass',24,FRONT)
    finish('sun_mirror','太阳花辐射挂镜','wall','wall',980)
    ring((0,0,0),.39,.035,'walnut',FRONT,n=32)
    cyl((0,-.055,0),.328,.036,'cream',28,FRONT)
    for a in range(12):
        rod((0,-.085,0),(.27*sin(a*tau/12),-.085,.27*cos(a*tau/12)),.008,'honey')
    rod((0,-.103,0),(.18,-.103,.08),.017,'walnut')
    rod((0,-.106,0),(-.055,-.106,-.14),.012,'gold')
    bead((0,-.11,0),.026,'gold')
    finish('clock','静音原木挂钟','wall','wall',620)
    # Thick double shelf, leather drop straps, wooden pegs and restrained accents.
    for j in SIDES:
        rod((j*.31,-.01,-.18),(j*.31,-.01,.38),.025,'walnut')
        rod((j*.31,-.02,.38),(j*.31,-.02,.55),.013,'walnut')
        ball((j*.31,-.03,.56),(.09,.09,.09),'honey',n=10,k=6)
    for z in (-.16,.24):
        box((0,-.12,z),(.72,.24,.075),'oak',.022)
    for j in SIDES:
        for x in (-.25,.25):
            rod((x,-.025,.53),(x+j*.035,-.055,-.17),.012,'cocoa')
    cyl((-.16,-.235,.29),.055,.12,'clay',16,FRONT)
    cyl((.16,-.235,.29),.045,.11,'sage',16,FRONT)
    finish('wall_shelf','双层悬吊壁架','wall','wall',540)
    # Vertical knitted tapestry with dowel, geometric motifs and an even fringe.
    box((0,-.025,.02),(.78,.045,.75),'linen',.012)
    rod((-.49,-.02,.42),(.49,-.02,.42),.026,'oak')
    for i in range(5):
        x = -.32+i*.16
        shape((x,-.058,.10),[(0,.18),(.105,0),(0,-.18),(-.105,0)],.012,
              ('teal','sage','honey','cane','teal')[i])
    for x in (-.24,0,.24):
        shape((x,-.06,-.18),[(0,.12),(.11,-.08),(-.11,-.08)],.012,'cane')
    for i in range(11):
        x = -.45+i*.09
        rod((x,-.02,-.355),(x,-.02,-.53-.04*(i%2)),.011,'linen',n=6)
    finish('tapestry','流苏波西米亚挂毯','wall','wall',790)
    ring((0,0,0),.36,.05,'honey',FRONT,n=32)
    for a in range(12):
        t = a*tau/12
        p = (.35*cos(t),-.06,.35*sin(t))
        q = (.35*cos(t)+.12*cos(t+.55),-.075,.35*sin(t)+.12*sin(t+.55))
        leaf(p,q,.07,('sage','green','moss')[a%3])
    for a in range(0,12,2):
        t = a*tau/12
        rod((.34*cos(t),-.055,.34*sin(t)),(.51*cos(t),-.055,.51*sin(t)),.012,'gold')
        bead((.52*cos(t),-.055,.52*sin(t)),.018,'gold',n=8)
    finish('wreath','麦穗尤加利花环','wall','wall',480)
    box((0,.02,0),(.8,.05,.57),'walnut',.018)
    for i in range(4):
        box((-.28+.19*(i%2),-.02,-.17+.34*(i//2)),(.31,.034,.25),'cream',.008)
        picture(-.28+.19*(i%2),-.05,-.17+.34*(i//2),.25,.19)
    finish('postcard','明信片画框组','wall','wall',740)
    box((0,0,.1),(.26,.25,.2),'gold',.03)
    lathe((0,-.14,.17),[(.18,0),(.12,.2),(.18,.4)],'cream',24,pleats=.1)
    ball((0,-.13,.24),(.16,.16,.1),'glow')
    finish('wall_lamp','陶瓷壁灯','wall','wall',650,'toggle_light')
    shade(.1,.44,.53)
    curve([(0,0,.61),(0,0,.75),(0,0,.86)],.023,'cane')
    finish('pendant','百褶吊灯','ceiling','ceiling',1150,'toggle_light')
    # Interlaced rattan globe, warm core and hanging line base.
    for z,r in ((.10,.18),(.20,.34),(.36,.44),(.54,.40),(.70,.27)):
        ring((0,0,z),r,.016,'cane',n=16,k=4)
    for phase in (0,pi/3,2*pi/3):
        pts = [(r*cos(t+phase),r*sin(t+phase),.40+r*sin(t))
               for t in (i*tau/20 for i in range(21))]
        tube(pts,.014,'honey',n=4,closed=True)
    for phase in (0,pi/2):
        pts = [(r*cos(t+phase),0,.40+r*sin(t))
               for t in (i*tau/20 for i in range(21))]
        tube(pts,.012,'cane',n=4,closed=True)
    ball((0,0,.40),(.43,.43,.43),'glow',n=12,k=7)
    cyl((0,0,.79),.08,.07,'oak',16)
    rod((0,0,.82),(0,0,1.31),.018,'cane')
    cyl((0,0,1.34),.11,.055,'oak',16)
    finish('rattan_lantern','藤球吊灯','ceiling','ceiling',1340,'toggle_light')
    # Three hemp ropes, a round woven basket and heart-shaped trailing leaves.
    for x,y in ((-.20,-.12),(.20,-.12),(0,.18)):
        curve([(0,0,1.15),(x*.55,y*.55,.86),(x,y,.57)],.014,'linen',n=6)
    pot(0,0,.22,.25,.30,'cane')
    for z,r in ((.24,.245),(.31,.255),(.39,.24),(.47,.20)):
        ring((0,0,z),r,.016,'honey',n=24,k=5)
    for i,(x,y) in enumerate(((-.17,-.02),(.12,-.04),(.28,-.02),(-.25,.02),(.24,.02))):
        end = (x*1.5,y-.03,.15-.07*(i%3))
        curve([(x*.25,y,.45),(x,y-.02,.32),end],.011,'forest',n=6)
        heart(end,.18+.03*(i%2),.28+.04*(i%3),.022,('forest','green','moss')[i%3])
    finish('ivy_hanging','常春藤吊篮','ceiling','ceiling',720)
