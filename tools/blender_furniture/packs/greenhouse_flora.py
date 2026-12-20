"""Greenhouse Flora · hand-sculpted conservatory plants and garden furniture."""
from kit import *

SERIES_LABEL = '温室花房与热带绿植馆'
FRONT = (pi/2, 0, 0)
# Local semantic aliases preserve the shared core contract without editing core.py.
core.PALETTE.update({
    'foliage_green': core.PALETTE['green'], 'foliage_light': core.PALETTE['sage'],
    'soil_dark': core.PALETTE['espresso'], 'ceramic_white': core.PALETTE['white'],
    'glass_clear': core.PALETTE['glass'], 'wood_warm': core.PALETTE['oak'],
    'iron_black': core.PALETTE['dark'], 'terracotta_warm': core.PALETTE['clay'],
    'moss_glow': core.PALETTE['moss'], 'copper': core.PALETTE['caramel'],
    'strawberry': core.PALETTE['berry'], 'water_clear': core.PALETTE['glass'],
})
SIDES = (-1, 1)

# Small hand-built motifs keep every asset readable at thumbnail scale.
def clay_pot(r=.22, h=.28, mat='terracotta_warm', rim='ceramic_white'):
    lathe((0,0,0),[(r*.72,0),(r*.98,.035),(r,h*.72),(r*.86,h)],mat,20)
    ring((0,0,h),r*.88,.018,rim,n=20,k=6)
    cyl((0,0,h+.012),r*.77,.018,'espresso',20)

def porcelain_pot(r=.18,h=.22):
    lathe((0,0,0),[(r*.68,0),(r,.035),(r*.91,h*.84),(r*.76,h)],'ceramic_white',20)
    ring((0,0,h),r*.78,.014,'blue',n=20)
    cyl((0,0,h+.01),r*.68,.016,'espresso',20)

def foliage_stem(base, tip, leaf_count=6, width=.09, mats=('foliage_green','foliage_light')):
    curve([base,((base[0]+tip[0])*.45,(base[1]+tip[1])*.45,base[2]+(tip[2]-base[2])*.35),tip],.014,'bamboo_green',6)
    for i in range(leaf_count):
        t=(i+1)/(leaf_count+1)
        p=(base[0]+(tip[0]-base[0])*t,base[1]+(tip[1]-base[1])*t,base[2]+(tip[2]-base[2])*t)
        side=-1 if i%2 else 1
        q=(p[0]+side*width*(.55+.06*i),p[1]+.025*sin(i),p[2]+.07+(.025 if i%3 else .0))
        leaf(p,q,width*(.75 if i%3 else 1),mats[i%len(mats)])

def flower(center, petal='sakura_pink', core='butter_yellow', scale=.11, count=5):
    x,y,z=center
    for i in range(count):
        a=i*tau/count
        p=(x+cos(a)*scale*.55,y+sin(a)*scale*.55,z)
        ball(p,(scale*.72,scale*.48,scale*.22),petal,(0,0,-a),n=8,k=5)
    ball((x,y,z+.025),(scale*.42,scale*.42,scale*.28),core,n=8,k=5)

def vine(points, mat='foliage_green'):
    curve(points,.012,mat,6)
    for i,p in enumerate(points[1:-1]):
        leaf(p,(p[0]+.09*(-1 if i%2 else 1),p[1]-.02,p[2]+.06),.06,'foliage_light' if i%2 else 'foliage_green')

def frame_box(w,d,h,wood='wood_warm',glass='glass_clear'):
    box((0,0,h*.5),(w,d,.08),wood,.02)
    for x in (-w*.5+.04,w*.5-.04):
        for y in (-d*.5+.04,d*.5-.04): rod((x,y,.04),(x,y,h),.026,wood)
    for z in (h*.78,):
        box((0,-d*.5+.02,z),(w-.08,.035,.035),wood,.008)
    box((0,0,h*.83),(w,d,.035),glass,.008)

def flora_greenhouse_box():
    box((0,0,.12),(1.65,.9,.24),'wood_warm',.045)
    for x in (-.57,0,.57): clay_pot(.18,.24,'terracotta_warm','ceramic_white');
    # distinct three beds
    for x in (-.55,.55):
        box((x,0,.27),(.43,.55,.10),'soil_dark',.02)
        for i in range(2): foliage_stem((x-.1+i*.11,0,.32),(x-.12+i*.11,.02,.72),2,.07)
    frame_box(1.65,.9,1.28)
    finish('greenhouse_box','动森经典玻璃顶大型温室花箱','plants')

def flora_potting_bench():
    for x in (-.62,.62):
        for y in (-.25,.25): rod((x,y,0),(x*.92,y*.92,.7),.045,'wood_warm')
    box((0,0,.72),(1.5,.62,.12),'wood_warm',.035)
    box((0,.16,.47),(1.38,.08,.4),'wood_warm',.018)
    for x in (-.48,0,.48):
        clay_pot(.13,.18,'terracotta_warm','ceramic_white');
        foliage_stem((x,0,.19),(x+.06,.02,.52),4,.055)
    box((0,-.34,.17),(1.48,.08,.28),'iron_black',.02)
    finish('potting_bench','原木园艺换盆育苗大操作台','plants',support_top_y=.78)

def flora_tiered_plant_stand():
    for x in (-.55,.55): rod((x,0,0),(x*.92,0,1.2),.032,'iron_black')
    for z,w in ((.26,.75),(.62,1.03),(.98,1.3)):
        box((0,0,z),(w,.42,.06),'iron_black',.018)
        clay_pot(w*.11,.17,'ceramic_white','blue'); foliage_stem((0,0,.18),(w*.08,.02,z+.3),4,.06)
    finish('tiered_plant_stand','白色铁艺三层阶梯盆栽架','plants')

def flora_giant_monstera():
    clay_pot(.42,.48)
    cyl((0,0,.5),.31,.04,'soil_dark',20)
    for i in range(9):
        a=i*tau/9; base=(0,0,.52); tip=(.35*cos(a),.22*sin(a),1.05+.12*(i%3))
        rod(base,tip,.024,'bamboo_green',.014)
        leaf(base,tip,.21,'foliage_green')
        for s in (-1,1): leaf((tip[0]*.6,tip[1]*.6,.83),(tip[0]+s*.13,tip[1]+s*.09,tip[2]-.04),.095,'foliage_light')
    finish('giant_monstera','巨型龟背竹裂叶大陶盆','plants')

def flora_areca_palm():
    clay_pot(.35,.42,'terracotta_warm','straw')
    for j in range(5):
        ang=j*tau/5; base=(0,0,.45); top=(.2*cos(ang),.14*sin(ang),1.75-.08*j)
        curve([base,(top[0]*.25,top[1]*.25,.95),top],.023,'bamboo_green',6)
        for i in range(7):
            t=(i+1)/8; p=(top[0]*t,top[1]*t,.45+(top[2]-.45)*t)
            q=(p[0]+(.27 if i%2 else -.27)*cos(ang),p[1]+(.27 if i%2 else -.27)*sin(ang),p[2]+.04)
            leaf(p,q,.075,'foliage_light' if i%2 else 'foliage_green')
    finish('areca_palm','高大散尾葵热带棕榈盆栽','plants')

def flora_saguaro_cactus():
    clay_pot(.33,.35,'terracotta_warm','terracotta_warm')
    cyl((0,0,.4),.24,.04,'soil_dark',18)
    cyl((0,0,1.0),.12,1.2,'moss_glow',16)
    cyl((-.23,0,.92),.08,.48,'moss_glow',14); rod((-.23,0,.96),(-.05,0,1.1),.08,'moss_glow')
    cyl((.23,0,1.2),.075,.42,'moss_glow',14); rod((.23,0,1.3),(.08,0,1.41),.07,'moss_glow')
    for z in (.7,.92,1.14,1.36): ring((0,0,z),.12,.008,'butter_yellow',n=16)
    flower((-.05,-.01,1.61),'sakura_pink','butter_yellow',.09)
    finish('saguaro_cactus','沙漠三叉大仙人掌陶土盆','plants')

def flora_lemon_tree():
    box((0,0,.24),(.62,.62,.48),'wood_warm',.09); ring((0,0,.5),.3,.022,'copper')
    rod((0,0,.48),(0,0,1.35),.08,'wood_warm')
    for i in range(8):
        a=i*tau/8; p=(.12*cos(a),.08*sin(a),1.05+.07*(i%3)); q=(.48*cos(a),.34*sin(a),1.55+.12*(i%2))
        rod(p,q,.025,'wood_warm'); leaf(p,q,.15,'foliage_green')
        ball((q[0]*.9,q[1]*.9,q[2]-.04),(.13,.13,.13),'butter_yellow',n=8,k=5)
        leaf(q,(q[0]+.12,q[1],q[2]+.08),.07,'foliage_light')
    finish('lemon_tree','硕果累累柠檬树大木桶盆栽','plants')

def flora_weeping_fig():
    clay_pot(.39,.4)
    rod((0,0,.42),(0,0,1.42),.09,'wood_warm')
    for i in range(7):
        a=i*tau/7; p=(.12*cos(a),.1*sin(a),1.15); q=(.58*cos(a),.42*sin(a),.95-.05*(i%3))
        curve([p,(q[0]*.6,q[1]*.6,1.05),q],.024,'wood_warm',6)
        for j in range(3):
            t=(j+1)/4; s=(q[0]*t,q[1]*t,1.15*(1-t)+q[2]*t)
            leaf(s,(s[0]+.14*cos(a+.4*j),s[1]+.12*sin(a+.4*j),s[2]+.04),.095,'foliage_green' if j%2 else 'foliage_light')
    finish('weeping_fig','垂柳枝叶茂盛榕树落地盆','plants')

def flora_garden_bench():
    for x in (-.6,.6):
        for y in (-.22,.22): rod((x,y,0),(x,y,.42),.045,'iron_black')
    box((0,0,.48),(1.55,.55,.12),'ceramic_white',.03)
    arch((0,.22,.52),1.48,.76,.055,'iron_black',.06)
    for x in (-.5,-.25,0,.25,.5): rod((x,.19,.57),(x,.19,1.08),.014,'iron_black')
    flower((-.5,-.02,1.04),'sakura_pink','butter_yellow',.09); flower((.45,-.02,1.0),'sakura_pink','butter_yellow',.08)
    finish('garden_bench','复古白色铁艺花园双人长椅','plants')

def flora_conservatory_table():
    for a in range(4):
        t=a*tau/4; rod((.42*cos(t),.32*sin(t),0),(0,0,.62),.04,'iron_black')
    cyl((0,0,.65),.66,.08,'glass_clear',32); ring((0,0,.69),.64,.025,'bamboo_green',n=32)
    for a in range(2):
        t=a*tau/2; clay_pot(.09,.12); foliage_stem((.28*cos(t),.18*sin(t),.74),(.28*cos(t),.18*sin(t),1.0),2,.04)
    finish('conservatory_table','玻璃面藤编温室下午茶圆桌','plants',support_top_y=.73)

def flora_bistro_garden_chair():
    for x in (-.28,.28):
        rod((x,-.16,0),(x*.88,-.16,.5),.035,'iron_black'); rod((x,.16,0),(x*.88,.16,.5),.035,'iron_black')
    cyl((0,0,.52),.4,.08,'iron_black',24)
    ring((0,.17,.9),.32,.025,'iron_black',FRONT,n=24); heart((0,.15,.9),.22,.28,.03,'sakura_pink',FRONT)
    finish('bistro_garden_chair','铁艺蝴蝶结靠背花园圆椅','plants')

def flora_rose_archway():
    arch((0,0,0),1.25,1.9,.08,'wood_warm')
    arch((0,-.05,.05),1.1,1.75,.035,'iron_black')
    for side in SIDES:
        vine([(side*.55,0,.35),(side*.64,0,.75),(side*.52,0,1.2),(side*.38,0,1.62)],'foliage_green')
        for z in (.62,1.1,1.52): flower((side*.5,-.06,z),'sakura_pink','butter_yellow',.1)
    finish('rose_archway','玫瑰攀援白色木拱门花架','plants')

def flora_flower_wagon():
    box((0,0,.35),(1.25,.58,.1),'wood_warm',.03); box((0,.12,.72),(1.18,.08,.65),'wood_warm',.02)
    for x in (-.42,.42):
        cyl((x,-.34,.2),.16,.07,'iron_black',18,FRONT); cyl((x,.34,.2),.16,.07,'iron_black',18,FRONT)
    for x in (-.4,0,.4): porcelain_pot(.11,.18); foliage_stem((x,0,.19),(x+.08,.03,.58),4,.055)
    box((0,0,.78),(1.3,.65,.06),'wood_warm',.025)
    finish('flower_wagon','双层带轮木质花店花束推车','plants',support_top_y=.82)

def flora_hydrangea_planter():
    ball((0,0,.28),(1.35,.82,.55),'stone_moss',n=16,k=8)
    for i in range(3):
        a=i*tau/3; p=(.35*cos(a),.2*sin(a),.53); rod(p,(p[0],p[1],.92),.018,'foliage_green');
        for j in range(2): flower((p[0]+.1*cos(j*tau/2),p[1]+.1*sin(j*tau/2),.98+.03*(j%2)),'lilac','butter_yellow',.08,3)
    finish('hydrangea_planter','彩色绣球花簇大石头花坛','plants')

def flora_terrarium_cabinet():
    box((0,0,.6),(1.15,.5,1.2),'wood_warm',.03)
    for x in (-.53,.53): rod((x,-.22,0),(x,-.22,1.2),.025,'iron_black')
    box((0,-.02,1.18),(1.15,.5,.04),'glass_clear',.01)
    for x in (-.35,0,.35): porcelain_pot(.12,.18); foliage_stem((x,0,.19),(x+.05,.02,.48),4,.05)
    finish('terrarium_cabinet','玻璃顶维多利亚多肉展示柜','plants')

def flora_lotus_pond_pot():
    lathe((0,0,0),[(.45,0),(.57,.12),(.54,.42),(.46,.55)],'ceramic_white',28)
    cyl((0,0,.56),.43,.025,'water_clear',28)
    for i in range(5):
        a=i*tau/5; p=(.2*cos(a),.16*sin(a),.59); leaf((0,0,.58),p,.16,'foliage_light')
    for a in (0,2.1,4.2): flower((.18*cos(a),.14*sin(a),.66),'sakura_pink','butter_yellow',.12,6)
    finish('lotus_pond_pot','荷花睡莲陶瓷大水缸荷塘','plants')

def flora_ladder_plant_rack():
    for side in SIDES: rod((side*.46,.1,0),(side*.46,.1,1.55),.04,'wood_warm')
    for z in (.3,.9):
        box((0,0,z),(.92,.46,.06),'wood_warm',.015)
        for x in (-.28,.28): clay_pot(.09,.14); foliage_stem((x,0,z+.11),(x+.07,.03,z+.35),2,.04)
    finish('ladder_plant_rack','木质A字梯四层多肉瀑布架','plants')

def flora_clover_meadow_rug():
    cyl((0,0,.02),.83,.04,'moss_glow',32)
    for i in range(5):
        a=i*tau/5; p=(.58*cos(a),.42*sin(a),.05)
        for j in range(2): leaf(p,(p[0]+.08*cos(j*tau/2),p[1]+.08*sin(j*tau/2),.11),.06,'foliage_green')
        flower((p[0]*.9,p[1]*.9,.13),'white','butter_yellow',.055,3)
    finish('clover_meadow_rug','四叶草与雏菊编织绿意地毯','plants')

def flora_garden_pump():
    box((0,0,.35),(.52,.48,.7),'brick_warm',.05); cyl((0,0,.72),.18,.9,'iron_black',16)
    rod((0,0,1.15),(.35,0,1.25),.035,'iron_black'); cyl((.36,0,1.25),.08,.16,'iron_black',12,FRONT)
    for x in (-.18,.18): flower((x,-.25,.72),'sakura_pink','butter_yellow',.08)
    finish('garden_pump','复古红砖苔藓花园小水泵','plants')

def flora_sunflower_bed():
    box((0,0,.32),(1.5,.52,.64),'wood_warm',.045)
    for x in (-.5,0,.5):
        rod((x,0,.58),(x+.04*sin(x*5),0,1.18),.018,'foliage_green')
        flower((x,0,1.2),'butter_yellow','copper',.16,10)
    for x in (-.72,-.36,0,.36,.72): rod((x,-.29,.33),(x,-.29,.68),.018,'wood_warm')
    finish('sunflower_bed','原木篱笆墙与向日葵花圃箱','plants')

def flora_fern_pedestal():
    cyl((0,0,.36),.3,.72,'copper',24); ring((0,0,.72),.3,.03,'gold',n=24)
    porcelain_pot(.27,.24)
    for i in range(12):
        a=i*tau/12; p=(0,0,.98); q=(.52*cos(a),.36*sin(a),1.16-.12*(i%4)); vine([p,q,(q[0]*1.12,q[1]*1.12,.9)],'foliage_green')
    finish('fern_pedestal','高脚黄铜花架与垂瀑波士顿蕨','plants')

def flora_stone_birdbath():
    cyl((0,0,.35),.26,.7,'stone_moss',20); lathe((0,0,.72),[(.38,0),(.48,.08),(.44,.15)],'stone',24)
    cyl((0,0,.84),.4,.03,'water_clear',24)
    for a in (0,2.1,4.2): flower((.2*cos(a),.2*sin(a),.9),'sakura_pink','butter_yellow',.09)
    finish('stone_birdbath','玻璃花房拱形落地鸟浴盆','plants')

# tabletop 18
def flora_copper_watering_can():
    lathe((-.06,0,.14),[(.24,0),(.28,.08),(.25,.3),(.17,.4)],'copper',24)
    curve([(.13,0,.35),(.38,0,.5),(.46,0,.31),(.3,0,.15)],.025,'copper',8)
    rod((.18,0,.24),(.58,0,.42),.055,'copper',.025); lathe((.57,0,.42),[(.1,0),(.07,.18),(.04,.3)],'copper',16)
    finish('copper_watering_can','复古铜质长嘴园艺浇水壶','plants','tabletop',620)

def flora_geometric_terrarium():
    box((0,0,.05),(.5,.5,.1),'wood_warm',.02)
    for a in range(6):
        t=a*tau/6; rod((.2*cos(t),.2*sin(t),.1),(.2*cos(t),.2*sin(t),.48),.012,'gold')
    lathe((0,0,.1),[(.28,0),(.34,.18),(.25,.42),(.08,.52)],'glass_clear',6)
    foliage_stem((0,0,.18),(.12,.05,.42),4,.05); flower((-.1,0,.36),'sakura_pink','butter_yellow',.07)
    finish('geometric_terrarium','多面体几何金边玻璃微景观','plants','tabletop',680)

def flora_orchid_pot():
    porcelain_pot(.22,.25)
    rod((0,0,.26),(.02,0,.65),.015,'bamboo_green')
    for x,z in ((-.11,.54),(.1,.62),(-.08,.7),(.12,.77)):
        flower((x,0,z),'sakura_pink','butter_yellow',.1,5)
        leaf((0,0,z-.08),(x*.9,.02,z),.07,'foliage_light')
    finish('orchid_pot','粉色蝴蝶兰白瓷雅致盆栽','plants','tabletop',740)

def flora_mini_hydrangea():
    porcelain_pot(.23,.22); ring((0,0,.21),.19,.014,'blue',n=20)
    for i in range(5):
        a=i*tau/5; p=(.12*cos(a),.1*sin(a),.24); rod(p,(p[0],p[1],.46),.012,'foliage_green'); flower((p[0],p[1],.52),'lilac','butter_yellow',.07,4)
    finish('mini_hydrangea','蓝白瓷盆爆盆蓝紫绣球花','plants','tabletop',520)

def flora_cactus_trio():
    for x,r in ((-.2,.1),(0,.13),(.2,.085)):
        clay_pot(r*1.4,.14); cyl((x,0,.19),r,.32,'moss_glow',14)
        if x: cyl((x+.06*(1 if x<0 else -1),0,.3),.04,.15,'moss_glow',12)
        flower((x,0,.37),'sakura_pink','butter_yellow',.045,5)
    finish('cactus_trio','三联小陶盆迷你仙人掌家族','plants','tabletop',480)

def flora_hyacinth_bulb_jar():
    lathe((0,0,.04),[(.2,0),(.2,.08),(.11,.14),(.09,.34),(.15,.42)],'glass_clear',20)
    ball((0,0,.17),(.17,.17,.15),'cocoa',n=12,k=6); rod((0,0,.25),(0,0,.58),.014,'foliage_green')
    for i in range(6): flower((.06*cos(i*tau/6),.06*sin(i*tau/6),.62),'violet','butter_yellow',.06,5)
    finish('hyacinth_bulb_jar','透明玻璃水培风信子球根瓶','plants','tabletop',560)

def flora_gardening_tool_caddy():
    box((0,0,.18),(.62,.34,.36),'wood_warm',.03); box((0,.18,.38),(.58,.05,.38),'wood_warm',.02)
    for x in (-.2,0,.2):
        rod((x,0,.3),(x,.02,.72),.018,'iron_black'); shape((x,.02,.73),[(-.07,0),(0,.13),(.07,0)],.018,'iron_black')
    for x in (-.22,.22): heart((x,-.19,.22),.18,.16,.03,'sakura_pink',FRONT)
    finish('gardening_tool_caddy','园艺小铲子铁耙与手套木盒','plants','tabletop',590)

def flora_seed_packet_tray():
    box((0,0,.08),(.7,.46,.16),'wood_warm',.03); box((0,0,.2),(.64,.4,.05),'straw',.01)
    for x,m in ((-.22,'rose'),(0,'yellow'),(.22,'teal')):
        box((x,0,.28),(.17,.035,.22),m,.008); shape((x,-.025,.28),[(-.06,-.04),(-.06,.05),(0,.1),(.06,.05),(.06,-.04)],.006,'cream')
        rod((x,.1,.34),(x,.1,.62),.012,'wood_warm'); box((x,.1,.65),(.17,.03,.09),'straw',.008)
    finish('seed_packet_tray','牛皮纸种子袋与木插牌花盆','plants','tabletop',540)

def flora_mister_shears():
    lathe((-.2,0,.22),[(.13,0),(.16,.08),(.13,.32),(.09,.4)],'glass_clear',20)
    rod((-.2,0,.42),(-.1,0,.54),.016,'iron_black'); cyl((-.06,0,.54),.04,.12,'iron_black',12,FRONT)
    for side in SIDES: curve([(.15*side,0,.12),(.28*side,0,.2),(.2*side,0,.4)],.018,'iron_black',8)
    rod((.2,0,.4),(.36,0,.62),.014,'iron_black'); rod((.2,0,.4),(.05,0,.62),.014,'iron_black')
    finish('mister_shears','玻璃喷雾水壶与修枝大剪刀','plants','tabletop',600)

def flora_pressed_flower_frame():
    box((0,0,.2),(.65,.08,.78),'wood_warm',.02); box((0,-.05,.2),(.56,.018,.68),'glass_clear',.005)
    for x,z,m in ((-.18,.37,'rose'),(0,.15,'sakura_pink'),(.18,.25,'yellow')):
        rod((x,-.07,.08),(x,-.07,z),.008,'bamboo_green'); flower((x,-.08,z),m,'butter_yellow',.09,5)
    finish('pressed_flower_frame','压花标本玻璃双面透明画框','plants','tabletop',610)

def flora_venus_flytrap():
    clay_pot(.2,.2,'terracotta_warm','moss_glow')
    rod((0,0,.22),(0,0,.42),.012,'foliage_green')
    for a in (0,pi/2,pi,3*pi/2):
        p=(.1*cos(a),.1*sin(a),.4); leaf((0,0,.25),p,.09,'foliage_green'); heart((p[0],p[1],.43),.13,.16,.02,'red')
    finish('venus_flytrap','红白斑点食虫捕蝇草趣味盆','plants','tabletop',520)

def flora_kokedama_moss_ball():
    ball((0,0,.25),(.36,.36,.36),'moss_glow',n=16,k=10); curve([(0,0,.6),(0,.02,.78),(0,.02,.95)],.012,'straw')
    porcelain_pot(.26,.08); forx=[(-.12,.02,.42),(.12,-.02,.39),(0,.08,.48)]
    for x,y,z in forx: leaf((x,y,z),(x+.1,y-.03,z+.1),.07,'foliage_light')
    finish('kokedama_moss_ball','迷你日式苔玉悬挂球与瓷盘','plants','tabletop',510)

def flora_tulip_bouquet():
    lathe((0,0,0),[(.2,0),(.22,.12),(.17,.3),(.13,.38)],'ceramic_white',20)
    for i in range(5):
        a=i*tau/5; rod((0,0,.36),(.12*cos(a),.1*sin(a),.78+.05*(i%2)),.01,'foliage_green'); flower((.12*cos(a),.1*sin(a),.81+.05*(i%2)),'butter_yellow','rose',.09,6)
    for a in (0,2,4): leaf((0,0,.4),(.2*cos(a),.2*sin(a),.55),.08,'foliage_light')
    finish('tulip_bouquet','黄色郁金香与洋甘菊满瓶花束','plants','tabletop',580)

def flora_piggy_succulent_pot():
    ball((0,0,.16),(.42,.32,.28),'ceramic_white',n=16,k=8); ball((-.15,-.16,.18),(.08,.04,.07),'ceramic_white'); ball((.15,-.16,.18),(.08,.04,.07),'ceramic_white')
    ball((-.08,-.19,.12),(.03,.015,.03),'rose'); ball((.08,-.19,.12),(.03,.015,.03),'rose')
    for i in range(8):
        a=i*tau/8; leaf((0,0,.28),(.15*cos(a),.12*sin(a),.4),.07,'foliage_green' if i%2 else 'foliage_light')
    finish('piggy_succulent_pot','小猪造型白瓷多肉桌面花盆','plants','tabletop',600)

def flora_herb_window_box():
    box((0,0,.14),(.72,.34,.28),'wood_warm',.025)
    for x,m in ((-.22,'foliage_green'),(0,'foliage_light'),(.22,'moss_glow')):
        rod((x,0,.28),(x,.02,.5),.012,'bamboo_green');
        for j in range(4): leaf((x,.02,.32+j*.05),(x+.08*(-1 if j%2 else 1),.02,.4+j*.05),.055,m)
    finish('herb_window_box','迷迭香薄荷与罗勒厨房香草箱','plants','tabletop',520)

def flora_rose_bell_jar():
    cyl((0,0,.025),.27,.05,'wood_warm'); lathe((0,0,.06),[(.25,0),(.28,.15),(.24,.46),(.12,.62)],'glass_clear',24)
    rod((0,0,.09),(0,0,.54),.012,'wood_warm'); flower((0,0,.61),'rose','butter_yellow',.11,7); leaf((0,0,.34),(.14,0,.42),.08,'foliage_green')
    finish('rose_bell_jar','玫瑰干花倒挂迷你桌面玻璃罩','plants','tabletop',560)

def flora_strawberry_pot():
    clay_pot(.22,.22,'terracotta_warm','ceramic_white')
    for i in range(4):
        a=i*tau/4; p=(.1*cos(a),.1*sin(a),.27); leaf((0,0,.25),(.18*cos(a),.16*sin(a),.42),.07,'foliage_green'); ball((p[0],p[1],.43),(.1,.1,.12),'strawberry',n=10,k=6)
        flower((p[0]*.7,p[1]*.7,.45),'white','butter_yellow',.05,5)
    finish('strawberry_pot','迷你草莓开花结果红果陶盆','plants','tabletop',520)

def flora_garden_snail_duo():
    ball((-.18,0,.1),(.25,.18,.12),'stone_moss'); ring((-.18,-.1,.14),.08,.025,'yellow',FRONT,n=16); ball((.2,0,.1),(.16,.12,.18),'moss_glow'); ball((.16,-.1,.2),(.025,.02,.025),'dark'); ball((.25,-.1,.2),(.025,.02,.025),'dark')
    finish('garden_snail_duo','彩绘蜗牛与瓢虫花园陶偶','plants','tabletop',480)

# wall 7
def flora_botanical_wreath():
    ring((0,0,0),.43,.055,'wood_warm',FRONT,n=32)
    for i in range(14):
        a=i*tau/14; p=(.43*cos(a),-.03,.43*sin(a)); q=(.58*cos(a+.25),-.05,.58*sin(a+.25)); leaf(p,q,.1,'foliage_green' if i%2 else 'foliage_light')
        if i%3==0: flower((q[0],-.07,q[2]),'white','butter_yellow',.08,5)
    finish('botanical_wreath','茂密绿叶与白花四季门环','plants','wall',540)

def flora_living_moss_wall():
    box((0,0,.42),(.92,.08,.92),'wood_warm',.02)
    for x in (-.3,0,.3):
        for z in (.15,.45,.75):
            rod((x,-.07,z),(x+.16*sin(z*8),-.1,z+.18),.012,'bamboo_green'); leaf((x,-.1,z),(x+.16,-.12,z+.1),.09,'moss_glow')
    finish('living_moss_wall','原木格子爬藤绿萝墙面绿植墙','plants','wall',560)

def flora_wall_propagation_bar():
    rod((-.45,0,0),(.45,0,0),.035,'wood_warm')
    for x in (-.32,0,.32):
        cyl((x,-.04,-.02),.1,.24,'glass_clear',16,FRONT); rod((x,-.04,.08),(x+.05,-.02,.48),.012,'foliage_green'); leaf((x+.05,-.02,.38),(x+.16,-.04,.45),.06,'foliage_light')
    finish('wall_propagation_bar','透明试管壁挂水培绿枝架','plants','wall',520)

def flora_botanical_print():
    box((0,0,.4),(.8,.06,.98),'wood_warm',.02); box((0,-.04,.4),(.7,.012,.88),'ceramic_white')
    for x in (-.2,0,.2):
        rod((x,-.06,.05),(x,-.06,.8),.009,'bamboo_green'); leaf((x,-.06,.4),(x+.18,-.08,.62),.08,'foliage_green'); leaf((x,-.06,.6),(x-.16,-.08,.74),.07,'foliage_light')
    finish('botanical_print','复古植物学图鉴蕨类挂画','plants','wall',500)

def flora_wall_pocket_planter():
    lathe((0,0,0),[(.26,0),(.31,.08),(.28,.34),(.18,.48)],'terracotta_warm',20,rot=FRONT)
    for i in range(6):
        a=i*tau/6; leaf((0,-.22,.3),(.24*cos(a),-.24,.48+.12*sin(a)),.09,'foliage_green' if i%2 else 'foliage_light')
    finish('wall_pocket_planter','半圆陶土壁挂多肉花兜','plants','wall',520)

def flora_leaf_garden_clock():
    ring((0,0,0),.38,.045,'iron_black',FRONT,n=28); cyl((0,-.04,0),.31,.03,'ceramic_white',24,FRONT)
    for i in range(8):
        a=i*tau/8; leaf((0,-.07,0),(.26*cos(a),-.08,.26*sin(a)),.08,'foliage_green')
    rod((0,-.09,0),(0,-.09,.18),.012,'iron_black'); rod((0,-.09,0),(.13,-.09,-.05),.009,'iron_black'); ball((0,-.1,0),(.05,.03,.05),'copper')
    finish('leaf_garden_clock','铁艺叶子造型复古花园挂钟','plants','wall',560)

def flora_vine_wall_sconce():
    box((0,0,.08),(.22,.16,.26),'iron_black',.02); lathe((0,-.12,.2),[(.15,0),(.18,.1),(.12,.3)],'ceramic_white',20,rot=FRONT); ball((0,-.2,.34),(.16,.06,.16),'glow')
    vine([(-.22,-.08,.02),(-.3,-.1,.25),(-.2,-.11,.48),(0,-.1,.62),(.24,-.09,.54)],'foliage_green'); flower((.2,-.14,.55),'sakura_pink','butter_yellow',.08)
    finish('vine_wall_sconce','花苞绿叶藤蔓缠绕田园壁灯','plants','wall',590)

# ceiling 3
def flora_string_of_pearls():
    for x,y in ((-.18,-.12),(.18,-.12),(0,.18)): curve([(0,0,1.1),(x*.5,y*.5,.75),(x,y,.48)],.014,'straw')
    clay_pot(.28,.22,'straw','bamboo_tan')
    for i in range(6):
        a=i*tau/6; end=(.5*cos(a),.42*sin(a),.2-.08*(i%3)); vine([(0,0,.45),(.25*cos(a),.2*sin(a),.35),end],'foliage_green');
        for j in range(2): ball((end[0]*(.5+j*.3),end[1]*(.5+j*.3),end[2]-.03*j),(.1,.1,.1),'foliage_light',n=8,k=5)
    finish('string_of_pearls','满盆垂瀑布珍珠吊兰麻绳吊篮','plants','ceiling',620)

def flora_hanging_glass_orbs():
    for i,x in enumerate((-.38,0,.38)):
        rod((x,0,1.0),(x,0,.64),.012,'copper'); lathe((x,0,.45),[(.18,0),(.23,.15),(.16,.32),(.05,.4)],'glass_clear',20)
        foliage_stem((x,0,.4),(x+.08,.02,.72),4,.05)
    finish('hanging_glass_orbs','玻璃球水培蕨类三连吊挂组','plants','ceiling',650)

def flora_foliage_ring_chandelier():
    ring((0,0,.35),.52,.06,'copper',n=32); ring((0,0,.35),.35,.025,'iron_black',n=24)
    for i in range(10):
        a=i*tau/10; leaf((.52*cos(a),.52*sin(a),.35),(.68*cos(a),.68*sin(a),.45),.11,'foliage_green'); ball((.65*cos(a),.65*sin(a),.3),(.06,.06,.06),'glow',n=8,k=5)
    for x,y in ((-.35,-.2),(.35,-.2),(0,.32)): curve([(0,0,1.1),(x*.4,y*.4,.72),(x,y,.4)],.014,'copper')
    finish('foliage_ring_chandelier','绿叶与小灯串缠绕花房圆吊灯','plants','ceiling',680)

def build():
    flora_greenhouse_box(); flora_potting_bench(); flora_tiered_plant_stand(); flora_giant_monstera(); flora_areca_palm(); flora_saguaro_cactus(); flora_lemon_tree(); flora_weeping_fig(); flora_garden_bench(); flora_conservatory_table(); flora_bistro_garden_chair(); flora_rose_archway(); flora_flower_wagon(); flora_hydrangea_planter(); flora_terrarium_cabinet(); flora_lotus_pond_pot(); flora_ladder_plant_rack(); flora_clover_meadow_rug(); flora_garden_pump(); flora_sunflower_bed(); flora_fern_pedestal(); flora_stone_birdbath()
    flora_copper_watering_can(); flora_geometric_terrarium(); flora_orchid_pot(); flora_mini_hydrangea(); flora_cactus_trio(); flora_hyacinth_bulb_jar(); flora_gardening_tool_caddy(); flora_seed_packet_tray(); flora_mister_shears(); flora_pressed_flower_frame(); flora_venus_flytrap(); flora_kokedama_moss_ball(); flora_tulip_bouquet(); flora_piggy_succulent_pot(); flora_herb_window_box(); flora_rose_bell_jar(); flora_strawberry_pot(); flora_garden_snail_duo()
    flora_botanical_wreath(); flora_living_moss_wall(); flora_wall_propagation_bar(); flora_botanical_print(); flora_wall_pocket_planter(); flora_leaf_garden_clock(); flora_vine_wall_sconce()
    flora_string_of_pearls(); flora_hanging_glass_orbs(); flora_foliage_ring_chandelier()
