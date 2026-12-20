"""Industrial ironwood loft furniture, fifty individually sculpted props."""
from math import sin, cos, pi, tau
from kit import box, ball, cyl, lathe, ring, rod, tube, curve, shape, arch, star, leaf, finish

SERIES_LABEL = '工业铁木现代阁楼'
FRONT = (pi/2, 0, 0)

# Each item below is intentionally authored as a separate model function.  Small
# construction helpers only keep repeated joinery legible, while silhouettes and
# details stay unique to the named prop.
def ironwood_kitchenette():
    box((0,0,.48),(1.85,.62,.12),'walnut',.04); box((0,.12,.23),(1.72,.48,.42),'iron_black',.035)
    box((-.53,-.21,.48),(.42,.05,.27),'oak',.018); box((.54,-.21,.48),(.42,.05,.27),'oak',.018)
    cyl((-.45,-.03,.58),.27,.12,'enamel_white',24); ring((-.45,-.03,.646),.24,.018,'iron_black',n=24)
    cyl((.53,-.03,.58),.27,.12,'enamel_white',24); ring((.53,-.03,.646),.24,.018,'iron_black',n=24)
    rod((.38,.1,.67),(.38,.1,1.06),.025,'copper'); curve([(.38,.1,1.06),(.55,.1,1.06),(.55,-.02,.92)],.025,'copper')
    finish('ironwood_kitchenette','动森经典铁木厨房料理水槽台','kitchen','floor',support_top_y=.54)

def ironwood_cupboard():
    box((0,0,.92),(1.35,.56,1.84),'walnut',.045); box((0,-.30,.82),(1.20,.035,.95),'oak',.025)
    box((0,-.31,1.49),(1.20,.035,.07),'iron_black',.012); box((-.42,-.34,.84),(.045,.035,.045),'copper'); box((.42,-.34,.84),(.045,.035,.045),'copper')
    box((0,-.31,.31),(1.20,.035,.50),'oak',.02); rod((-.42,-.35,.30),(.42,-.35,.30),.018,'iron_black')
    box((0,0,1.87),(1.45,.66,.08),'iron_black',.025); finish('ironwood_cupboard','铁木双门带抽屉高碗柜','storage','floor',support_top_y=1.84)

def ironwood_cart():
    for x in (-.62,.62):
        for y in (-.22,.22): rod((x,y,.08),(x,y,1.12),.035,'iron_black')
    for z in (.28,.67,1.06):
        box((0,0,z),(1.48,.62,.08),'oak',.025); box((0,-.31,z+.02),(1.28,.035,.18),'iron_black',.012)
    for x in (-.58,.58):
        cyl((x,.22,.10),.10,.08,'iron_black',16); ring((x,.22,.10),.057,.012,'copper',n=16)
    rod((-.62,-.22,1.12),(-.82,-.22,1.12),.03,'iron_black'); finish('ironwood_cart','铁木三层带滚轮移动餐车','storage','floor',support_top_y=1.1)

def ironwood_dresser():
    box((0,0,.48),(1.42,.58,.96),'walnut',.05); box((0,-.31,.79),(1.20,.04,.28),'oak',.022); box((0,-.31,.39),(1.20,.04,.28),'oak',.022)
    for z in (.79,.39): rod((-.23,-.35,z),(.23,-.35,z),.018,'iron_black'); ball((-.27,-.35,z),(.06,.04,.06),'copper'); ball((.27,-.35,z),(.06,.04,.06),'copper')
    box((0,0,.99),(1.52,.68,.08),'iron_black',.02); finish('ironwood_dresser','铁木实木抽屉矮斗柜','storage','floor',support_top_y=.96)

def ironwood_low_table():
    for x in (-.58,.58):
        for y in (-.28,.28): rod((x,y,.05),(x*.88,y*.88,.38),.045,'iron_black')
    box((0,0,.43),(1.62,.76,.12),'oak',.045); box((0,0,.34),(1.38,.56,.06),'walnut',.022)
    for x in (-.48,0,.48): rod((x,-.39,.46),(x,-.39,.55),.012,'copper')
    finish('ironwood_low_table','铁木极简长方形低茶几','table','floor',support_top_y=.49)

def ironwood_dining_table():
    box((0,0,.78),(2.25,.92,.13),'oak',.055); box((0,0,.68),(1.98,.66,.07),'walnut',.02)
    for x in (-.92,.92):
        for y in (-.33,.33): rod((x,y,.07),(x*.88,y*.82,.70),.055,'iron_black')
    for x in (-.55,0,.55): rod((x,-.47,.83),(x,.47,.83),.012,'copper',n=6)
    finish('ironwood_dining_table','铁木工业风大餐桌','table','floor',support_top_y=.84)

def ironwood_chair():
    for x in (-.25,.25): rod((x,-.22,.05),(x,-.22,.72),.035,'iron_black'); rod((x,.22,.05),(x,.22,.72),.035,'iron_black')
    box((0,0,.48),(.62,.60,.10),'oak',.03); box((0,.24,.92),(.62,.10,.70),'walnut',.035)
    for x in (-.21,0,.21): rod((x,.17,.76),(x,.17,1.05),.014,'iron_black')
    finish('ironwood_chair','铁木镂空靠背工业餐椅','seating','floor',interact='sit')

def ironwood_bed():
    box((0,0,.23),(1.62,2.08,.18),'walnut',.07); box((0,-.02,.38),(1.48,1.92,.20),'oak',.06)
    box((0,.96,.86),(1.60,.12,.92),'iron_black',.04); box((0,.87,.92),(1.34,.09,.22),'oak',.03)
    for x in (-.69,.69): rod((x,-.82,.08),(x,-.82,.40),.045,'iron_black'); rod((x,.82,.08),(x,.82,.40),.045,'iron_black')
    box((-.42,-.30,.56),(.68,.40,.16),'leather_brown',.07); box((.40,-.30,.56),(.68,.40,.16),'leather_brown',.07)
    finish('ironwood_bed','铁木极简双人铁艺床','bedroom','floor',interact='lie')

def ironwood_workbench():
    box((0,0,.88),(1.75,.70,.13),'oak',.04); box((0,0,.48),(1.55,.56,.62),'walnut',.035)
    for x in (-.66,.66): rod((x,-.27,.06),(x,-.27,.80),.04,'iron_black'); rod((x,.27,.06),(x,.27,.80),.04,'iron_black')
    box((-.48,-.38,.58),(.44,.06,.23),'iron_black',.02); box((.48,-.38,.58),(.44,.06,.23),'iron_black',.02)
    rod((-.58,-.43,1.0),(.58,-.43,1.0),.02,'copper'); cyl((-.20,-.44,1.05),.10,.05,'enamel_white',16,FRONT)
    finish('ironwood_workbench','铁木手工 DIY 极客工作台','workshop','floor',support_top_y=.95)

def ironwood_leather_sofa():
    box((0,0,.22),(2.05,.88,.25),'iron_black',.06); box((0,.12,.53),(1.90,.62,.35),'leather_brown',.13); box((0,.34,.98),(1.90,.18,.82),'leather_brown',.08)
    for x in (-.72,0,.72): box((x,-.27,.68),(.52,.56,.26),'leather_brown',.12)
    for x in (-.82,.82): rod((x,-.33,.10),(x,-.33,.38),.035,'iron_black'); rod((x,.33,.10),(x,.33,.38),.035,'iron_black')
    box((0,-.39,.31),(1.88,.08,.08),'copper',.02); finish('ironwood_leather_sofa','棕皮工业黑铁框三人沙发','living','floor',interact='sit')

def ironwood_pipe_bookshelf():
    for x in (-.67,.67):
        rod((x,0,.06),(x,0,1.98),.035,'iron_black'); rod((x,-.25,.06),(x,-.25,1.98),.035,'iron_black')
    for z in (.30,.72,1.14,1.56,1.94):
        box((0,0,z),(1.48,.58,.08),'oak',.02); rod((-.74,-.31,z),(.74,-.31,z),.018,'copper')
    box((0,0,2.05),(1.58,.66,.07),'iron_black',.02); finish('ironwood_pipe_bookshelf','工业水管造型五层高书架','storage','floor',support_top_y=2.02)

def ironwood_standing_desk():
    box((0,0,1.02),(1.80,.72,.12),'oak',.04)
    for x in (-.68,.68): rod((x,-.25,.06),(x,-.25,1.0),.04,'iron_black'); rod((x,.25,.06),(x,.25,1.0),.04,'iron_black')
    box((-.48,0,.52),(.48,.48,.06),'walnut',.02); box((.48,0,.52),(.48,.48,.06),'walnut',.02)
    for x in (-.42,.42): rod((x,-.33,1.11),(x,-.33,1.45),.018,'iron_black'); box((x,-.34,1.49),(.48,.05,.30),'glass',.025)
    finish('ironwood_standing_desk','极客双屏实木升降电竞书桌','office','floor',support_top_y=1.08)

def ironwood_ergo_chair():
    cyl((0,0,.07),.34,.08,'iron_black',24); rod((0,0,.10),(0,0,.48),.045,'iron_black'); ring((0,0,.20),.29,.018,'chrome',n=20)
    ball((0,0,.63),(.70,.63,.72),'iron_black',n=16,k=9); box((0,-.31,.60),(.56,.08,.28),'leather_brown',.05)
    for a in (0,tau/2): rod((.24*cos(a),.24*sin(a),.48),(.24*cos(a),.24*sin(a),.78),.025,'iron_black')
    finish('ironwood_ergo_chair','人体工学网面办公转椅','seating','floor',interact='sit')

def ironwood_bar_table():
    box((0,0,1.10),(1.64,.60,.12),'walnut',.04); box((0,0,1.04),(1.45,.44,.08),'oak',.02)
    for x in (-.57,.57): rod((x,-.20,.06),(x,-.20,1.05),.045,'iron_black'); rod((x,.20,.06),(x,.20,1.05),.045,'iron_black')
    rod((-.66,-.30,.51),(.66,-.30,.51),.022,'copper'); finish('ironwood_bar_table','工业风双层高脚吧台桌','table','floor',support_top_y=1.16)

def ironwood_drafting_stool():
    cyl((0,0,.08),.25,.08,'iron_black',20); rod((0,0,.10),(0,0,.54),.045,'iron_black'); ring((0,0,.31),.20,.022,'copper',n=20)
    lathe((0,0,.62),[(.25,0),(.28,.06),(.22,.16)],'oak',20)
    for a in (0,2*pi/3,4*pi/3): rod((0,0,.08),(.27*cos(a),.27*sin(a),.08),.028,'iron_black')
    finish('ironwood_drafting_stool','黑铁螺旋升降圆木面吧凳','seating','floor',interact='sit')

def ironwood_mesh_locker():
    box((0,0,.92),(1.12,.52,1.84),'iron_black',.04); box((0,-.29,.93),(.91,.04,1.55),'enamel_white',.02)
    for x in (-.35,-.18,0,.18,.35): rod((x,-.33,.22),(x,-.33,1.64),.009,'iron_black',n=6)
    for z in (.32,.58,.84,1.10,1.36,1.62): rod((-.45,-.34,z),(.45,-.34,z),.009,'iron_black',n=6)
    box((0,0,1.88),(1.22,.60,.08),'oak',.02); ball((0,-.35,.94),(.07,.05,.07),'copper')
    finish('ironwood_mesh_locker','黑铁网门工业储物铁皮柜','storage','floor',support_top_y=1.86)

def ironwood_vinyl_rack():
    box((0,0,.76),(1.10,.48,1.52),'walnut',.04); box((0,-.26,.72),(.86,.04,1.30),'iron_black',.02)
    for x in (-.30,-.10,.10,.30): rod((x,-.30,.14),(x,-.30,1.35),.012,'copper')
    for x in (-.38,.38): rod((x,0,.10),(x,0,1.38),.03,'iron_black')
    box((0,0,1.57),(1.20,.56,.08),'oak',.025); finish('ironwood_vinyl_rack','黑胶唱片铁艺斜插展示立柜','storage','floor',support_top_y=1.53)

def ironwood_grid_mirror():
    box((0,0,.92),(1.15,.12,1.86),'iron_black',.05); arch((0,-.08,.16),1.05,1.55,.035,'glass',rim=.04)
    for x in (-.35,0,.35): rod((x,-.11,.23),(x,-.11,1.66),.012,'iron_black')
    for z in (.52,.88,1.24): rod((-.48,-.11,z),(.48,-.11,z),.012,'iron_black')
    box((0,.05,.05),(1.25,.22,.10),'walnut',.02); finish('ironwood_grid_mirror','拱形黑铁格窗落地大穿衣镜','decor','floor')

def ironwood_garment_rack():
    rod((-.62,0,.06),(-.62,0,1.78),.035,'iron_black'); rod((.62,0,.06),(.62,0,1.78),.035,'iron_black'); rod((-.62,0,1.78),(.62,0,1.78),.035,'iron_black')
    rod((-.62,0,.08),(.62,0,.08),.035,'copper'); rod((-.62,0,.08),(.05,0,1.02),.025,'iron_black'); rod((.62,0,.08),(-.05,0,1.02),.025,'iron_black')
    box((0,0,1.86),(1.40,.25,.08),'oak',.025); ball((-.32,-.12,1.96),(.20,.10,.24),'leather_brown'); ball((.30,-.12,1.96),(.20,.10,.24),'leather_brown')
    finish('ironwood_garment_rack','铁管斜撑工业风挂衣落地架','storage','floor')

def ironwood_swing_floor_lamp():
    cyl((0,0,.05),.30,.10,'iron_black',24); rod((0,0,.10),(0,0,1.62),.035,'iron_black'); rod((0,0,1.36),(.48,0,1.64),.025,'copper'); rod((.48,0,1.64),(.75,0,1.36),.025,'iron_black')
    lathe((.75,0,1.21),[(.18,0),(.24,.08),(.20,.26),(.10,.34)],'enamel_white',20); cyl((.75,0,1.10),.09,.05,'washi_glow',16)
    finish('ironwood_swing_floor_lamp','复古双臂黑铁摇臂落地灯','lighting','floor',interact='toggle_light')

def ironwood_geo_loft_rug():
    box((0,0,.025),(2.20,1.40,.05),'stone',.03); box((0,0,.058),(2.04,1.24,.018),'iron_black',.01)
    for i in range(-4,5):
        shape((i*.22,0,.075),[(-.09,-.20),(.09,0),(-.09,.20),(-.18,0)],.012,'enamel_white')
    for x in (-.98,.98): rod((x,-.57,.08),(x,.57,.08),.012,'copper')
    finish('ironwood_geo_loft_rug','灰色几何纹理现代编织地毯','decor','floor')

def ironwood_snake_plant():
    lathe((0,0,0),[(.34,0),(.38,.10),(.30,.35),(.25,.48)],'stone',20); ring((0,0,.49),.26,.025,'iron_black',n=20)
    for x,y,h in ((-.12,0,.90),(0,.02,1.15),(.14,.01,.98),(.03,-.08,.80)):
        leaf((x,y,.48),(x+.06*sin(h),y,h),.15,'green')
    rod((-.13,0,.51),(-.08,0,.95),.018,'iron_black'); rod((.13,0,.51),(.18,0,1.00),.018,'iron_black'); finish('ironwood_snake_plant','水泥花盆配黑铁高脚虎皮兰','plants','floor')

def ironwood_ultrawide_monitor():
    box((0,0,.17),(.72,.25,.08),'iron_black',.025); rod((0,0,.20),(0,0,.45),.025,'iron_black'); box((0,0,.72),(1.62,.10,.68),'iron_black',.035); box((0,-.06,.72),(1.46,.025,.52),'glass',.02)
    ring((0,-.08,.72),.48,.012,'neon_cyan',FRONT,n=24); box((0,.12,.70),(1.20,.02,.04),'copper',.01)
    finish('ironwood_ultrawide_monitor','带鱼屏超宽弧面显示器与底座','electronics','tabletop')

def ironwood_mech_keyboard():
    box((0,0,.09),(1.25,.43,.10),'iron_black',.04); box((0,-.01,.15),(1.13,.34,.04),'enamel_white',.012)
    for row in range(3):
        for col in range(10): box((-.45+col*.10,.10-row*.10,.185),(.07,.055,.025),'copper' if (row+col)%4==0 else 'oak',0)
    cyl((.76,.03,.16),.07,.08,'iron_black',16); ball((.77,-.01,.24),(.10,.10,.10),'neon_cyan')
    finish('ironwood_mech_keyboard','复古撞色客制化机械键盘与鼠标','electronics','tabletop')

def ironwood_mini_pc_tower():
    box((0,0,.35),(.55,.45,.70),'iron_black',.04); box((-.01,-.24,.37),(.40,.02,.50),'glass',.015); ring((0,-.255,.36),.16,.015,'neon_cyan',FRONT,n=20)
    for z in (.12,.25,.48,.62): rod((-.20,-.27,z),(.20,-.27,z),.008,'copper',n=6)
    box((0,0,.72),(.59,.49,.06),'oak',.018); finish('ironwood_mini_pc_tower','透明侧透发光极客迷你主机','electronics','tabletop')

def ironwood_architect_lamp():
    box((0,0,.05),(.42,.30,.08),'iron_black',.025); rod((-.16,0,.10),(-.16,0,.54),.022,'iron_black'); rod((-.16,0,.54),(.26,0,.72),.022,'iron_black'); rod((.26,0,.72),(.38,0,.50),.022,'iron_black')
    lathe((.38,0,.43),[(.14,0),(.18,.08),(.14,.20),(.08,.24)],'enamel_white',18); cyl((.38,0,.34),.07,.04,'washi_glow',14)
    finish('ironwood_architect_lamp','工业风摇臂黑铁折叠台灯','lighting','tabletop',interact='toggle_light')

def ironwood_edison_lamp():
    cyl((0,0,.05),.26,.08,'oak',20); rod((0,0,.10),(0,0,.24),.022,'copper'); ball((0,0,.42),(.34,.34,.42),'glass',n=16,k=9); tube([(-.07,0,.28),(0,0,.50),(.07,0,.28)],.009,'copper',6); ring((0,0,.24),.15,.018,'iron_black',n=20)
    finish('ironwood_edison_lamp','爱迪生钨丝玻璃罩木座桌灯','lighting','tabletop',interact='toggle_light')

def ironwood_pour_over_stand():
    box((0,0,.04),(.72,.38,.08),'oak',.03); rod((-.24,0,.08),(-.24,0,.70),.025,'iron_black'); rod((.24,0,.08),(.24,0,.70),.025,'iron_black'); rod((-.24,0,.70),(.24,0,.70),.025,'iron_black')
    lathe((0,0,.55),[(.20,0),(.15,.08),(.10,.20)],'enamel_white',18); cyl((0,0,.33),.13,.05,'copper',16)
    finish('ironwood_pour_over_stand','黑铁木柄手冲滴滤咖啡架','kitchen','tabletop')

def ironwood_matte_kettle():
    lathe((0,0,.22),[(.18,0),(.28,.10),(.30,.25),(.22,.42)],'iron_black',20); cyl((0,0,.46),.20,.05,'copper',16); tube([(.24,0,.31),(.40,0,.41),(.45,0,.30)],.025,'iron_black',8); ring((-.02,0,.48),.10,.014,'copper',n=18)
    finish('ironwood_matte_kettle','极简磨砂黑电热水壶','kitchen','tabletop')

def ironwood_knife_block():
    box((0,0,.25),(.72,.40,.50),'walnut',.05)
    for x,h,a in ((-.24,.74,-.08),(-.12,.86,-.04),(0,.96,0),(.12,.83,.05),(.24,.68,.10)):
        rod((x,-.02,.46),(x+.10*sin(a),-.02,h),.025,'iron_black',n=8); box((x,-.23,.34),(.07,.03,.17),'copper',.008)
    finish('ironwood_knife_block','实木刀座与五把厨师刀组','kitchen','tabletop')

def ironwood_wire_fruit_basket():
    ring((0,0,.10),.40,.022,'iron_black',n=24); ring((0,0,.46),.30,.018,'iron_black',n=24)
    for i in range(10):
        a=i*tau/10; curve([(.40*cos(a),.40*sin(a),.10),(.30*cos(a),.30*sin(a),.46)],.012,'copper',5,2)
    ball((-.12,-.02,.27),(.23,.23,.23),'orange'); ball((.13,.03,.29),(.20,.20,.20),'berry'); ball((0,.12,.38),(.18,.18,.18),'moss')
    finish('ironwood_wire_fruit_basket','铁艺双层水果与面包篮','kitchen','tabletop')

def ironwood_gear_desk_clock():
    box((0,0,.18),(.62,.26,.10),'oak',.025); rod((0,0,.22),(0,0,.40),.022,'iron_black'); cyl((0,-.01,.64),.30,.10,'iron_black',24,FRONT); ring((0,-.07,.64),.25,.018,'copper',FRONT,n=24)
    for x,z,r in ((-.10,.64,.10),(.13,.70,.07),(.08,.54,.06)): ring((x,-.08,z),r,.015,'copper',FRONT,n=18)
    finish('ironwood_gear_desk_clock','工业风黑铁齿轮桌面摆钟','decor','tabletop')

def ironwood_studio_monitors():
    for x in (-.38,.38):
        box((x,0,.14),(.28,.25,.08),'iron_black',.025); rod((x,0,.18),(x,0,.36),.018,'copper'); box((x,0,.58),(.42,.20,.44),'walnut',.035); box((x,-.11,.59),(.27,.025,.26),'enamel_white',.02); ring((x,-.13,.52),.09,.012,'copper',FRONT,n=18)
    finish('ironwood_studio_monitors','复古双单元桌面监听小音箱对','electronics','tabletop')

def ironwood_headphone_stand():
    box((0,0,.04),(.42,.28,.08),'oak',.025); rod((0,0,.08),(0,0,.52),.025,'iron_black'); curve([(-.17,0,.52),(0,0,.66),(.17,0,.52)],.022,'copper',8,2)
    ring((0,0,.64),.20,.025,'iron_black',n=24); ball((0,-.02,.66),(.28,.10,.34),'leather_brown',n=12,k=7)
    finish('ironwood_headphone_stand','耳机铝制挂架与头戴监听耳机','electronics','tabletop')

def ironwood_desk_organizer():
    box((0,0,.20),(.82,.38,.40),'glass',.025); box((-.26,-.22,.26),(.18,.05,.50),'iron_black',.015); box((0,-.22,.26),(.18,.05,.50),'copper',.015); box((.26,-.22,.26),(.18,.05,.50),'oak',.015)
    for x in (-.24,0,.24): rod((x,.18,.40),(x,.18,.72),.012,'iron_black')
    finish('ironwood_desk_organizer','透明亚克力与铁艺文件夹架','office','tabletop')

def ironwood_concrete_cactus():
    lathe((0,0,0),[(.22,0),(.26,.10),(.22,.38)],'stone',18); ball((0,0,.62),(.22,.22,.52),'moss',n=12,k=8); ball((-.16,0,.55),(.12,.12,.25),'moss',n=10,k=7); ball((.16,0,.69),(.12,.12,.28),'moss',n=10,k=7); ring((0,0,.40),.20,.015,'iron_black',n=20)
    finish('ironwood_concrete_cactus','水泥几何小花盆栽仙人球','plants','tabletop')

def ironwood_levitating_globe():
    box((0,0,.06),(.62,.34,.10),'walnut',.03); rod((0,0,.12),(0,0,.48),.022,'copper'); ring((0,0,.56),.28,.018,'iron_black',n=24); ball((0,0,.56),(.36,.36,.36),'blue',n=16,k=10); ring((0,0,.56),.22,.012,'neon_cyan',n=20)
    finish('ironwood_levitating_globe','工业风磁吸悬浮地球仪摆件','decor','tabletop')

def ironwood_propagation_stand():
    box((0,0,.04),(1.00,.30,.08),'oak',.025); rod((-.40,0,.08),(-.40,0,.60),.022,'copper'); rod((0,0,.08),(0,0,.60),.022,'copper'); rod((.40,0,.08),(.40,0,.60),.022,'copper'); rod((-.40,0,.60),(.40,0,.60),.022,'iron_black')
    for x in (-.40,0,.40): cyl((x,0,.38),.11,.26,'glass',16); rod((x,0,.50),(x+.04,0,.76),.012,'green')
    finish('ironwood_propagation_stand','复古铜管玻璃试管水培瓶架','plants','tabletop')

def ironwood_capsule_tower():
    cyl((0,0,.04),.22,.08,'iron_black',20); rod((0,0,.08),(0,0,.72),.028,'copper'); ring((0,0,.22),.17,.012,'iron_black',n=20)
    for z,c in ((.18,'red'),(.30,'yellow'),(.42,'blue'),(.54,'neon_cyan'),(.66,'berry')): ball((0,0,z),(.20,.20,.10),c,n=12,k=7)
    finish('ironwood_capsule_tower','极简黑铁咖啡胶囊旋转架','kitchen','tabletop')

def ironwood_tablet_dock():
    box((0,0,.06),(.72,.34,.10),'iron_black',.025); box((0,.02,.42),(.58,.08,.72),'silver',.03); box((0,-.04,.42),(.48,.025,.57),'glass',.015); rod((-.25,-.20,.08),(.25,-.20,.08),.018,'copper')
    finish('ironwood_tablet_dock','现代便携平板电脑与铝支架','electronics','tabletop')

def ironwood_wall_clock():
    box((0,.05,0),(1.08,.10,1.08),'oak',.05); cyl((0,-.02,.55),.40,.08,'enamel_white',24,FRONT); ring((0,-.08,.55),.40,.025,'iron_black',FRONT,n=24); rod((0,-.13,.55),(0,-.13,.83),.014,'iron_black'); rod((0,-.13,.55),(.20,-.13,.55),.014,'copper'); finish('ironwood_wall_clock','动森铁木简约方框挂钟','decor','wall')

def ironwood_pegboard_wall():
    box((0,.06,.72),(1.55,.12,1.40),'walnut',.025); box((0,-.01,.72),(1.38,.035,1.24),'iron_black',.012)
    for x in (-.50,-.25,0,.25,.50):
        for z in (.28,.52,.76,1.0,1.24): cyl((x,-.05,z),.035,.04,'copper',12,FRONT)
    for x,z in ((-.50,.95),(-.25,.52),(0,1.18),(.25,.72),(.50,.38)): rod((x,-.10,z),(x,-.10,z+.18),.018,'iron_black')
    finish('ironwood_pegboard_wall','黑铁洞洞板收纳墙与工具挂钩','storage','wall')

def ironwood_pipe_wall_shelf():
    for z in (.30,.92):
        box((0,0,z),(1.50,.30,.10),'oak',.025); rod((-.62,0,z-.08),(-.62,0,z+.08),.025,'iron_black'); rod((.62,0,z-.08),(.62,0,z+.08),.025,'iron_black')
    rod((-.68,.02,.18),(-.68,.02,1.02),.028,'copper'); rod((.68,.02,.18),(.68,.02,1.02),.028,'copper'); box((0,.12,.62),(1.62,.08,.07),'iron_black',.018); finish('ironwood_pipe_wall_shelf','水管支架双层实木工业壁架','storage','wall')

def ironwood_wire_memo_grid():
    box((0,.05,.68),(1.42,.08,1.28),'iron_black',.03); box((0,.00,.68),(1.24,.03,1.10),'walnut',.015)
    for x in (-.48,-.24,0,.24,.48): rod((x,-.05,.18),(x,-.05,1.18),.009,'copper',n=6)
    for z in (.32,.56,.80,1.04): rod((-.58,-.05,z),(.58,-.05,z),.009,'copper',n=6)
    for x,z,c in ((-.35,.84,'red'),(.12,.56,'yellow'),(.38,.96,'sky')): box((x,-.10,z),(.22,.025,.26),c,.012); rod((x,-.13,z+.13),(x,-.13,z+.22),.008,'iron_black')
    finish('ironwood_wire_memo_grid','工业风铁网夹照片备忘板','decor','wall')

def ironwood_pulley_sconce():
    box((0,.04,.68),(.32,.12,.58),'iron_black',.03); ring((0,-.05,.92),.15,.022,'copper',FRONT,n=20); rod((0,-.08,.92),(.34,-.08,.66),.018,'iron_black'); ring((.34,-.08,.66),.12,.02,'copper',FRONT,n=20); ball((.34,-.12,.42),(.16,.16,.20),'washi_glow',n=12,k=7); rod((.34,-.12,.50),(.34,-.12,.70),.012,'copper'); finish('ironwood_pulley_sconce','黑铁滑轮工业风爱迪生壁灯','lighting','wall',interact='toggle_light')

def ironwood_blueprint_frame():
    box((0,.05,.68),(1.42,.10,1.20),'walnut',.04); box((0,-.02,.68),(1.20,.025,.98),'blue',.015); box((0,-.04,.68),(1.05,.015,.83),'enamel_white',.008)
    for x in (-.42,0,.42): rod((x,-.06,.30),(x,-.06,1.06),.008,'iron_black')
    for z in (.46,.68,.90): rod((-.50,-.06,z),(.50,-.06,z),.008,'iron_black')
    finish('ironwood_blueprint_frame','现代建筑蓝图装裱黑框挂画','decor','wall')

def ironwood_magnetic_knife_bar():
    box((0,.03,.72),(1.50,.12,.16),'oak',.03); box((0,-.04,.72),(1.32,.025,.07),'iron_black',.01)
    for x,h in ((-.48,.38),(-.24,.50),(0,.44),(.24,.54),(.48,.34)): rod((x,-.10,.76),(x+.10,-.10,.76+h),.018,'iron_black'); box((x+.10,-.10,.76+h),(.06,.025,.18),'copper',.008)
    rod((-.52,-.02,.58),(.52,-.02,.58),.012,'copper'); finish('ironwood_magnetic_knife_bar','磁吸实木壁挂厨刀与汤勺架','kitchen','wall')

def ironwood_linear_pendant():
    rod((0,0,-.05),(0,0,-.28),.022,'iron_black'); box((0,0,-.38),(1.55,.24,.10),'iron_black',.025)
    for x in (-.55,-.18,.18,.55): rod((x,0,-.42),(x,0,-.72),.014,'copper'); ball((x,0,-.82),(.22,.22,.30),'glass',n=14,k=8); ring((x,0,-.74),.10,.015,'washi_glow',n=18)
    finish('ironwood_linear_pendant','工业黑铁长条四头爱迪生吊灯','lighting','ceiling',interact='toggle_light')

def ironwood_cage_pendant():
    rod((0,0,-.05),(0,0,-.28),.022,'iron_black'); ring((0,0,-.45),.34,.02,'iron_black',n=24); ring((0,0,-.92),.24,.02,'copper',n=24)
    for i in range(8):
        a=i*tau/8; curve([(.34*cos(a),.34*sin(a),-.45),(.24*cos(a),.24*sin(a),-.92)],.012,'iron_black',6,2)
    ball((0,0,-.66),(.24,.24,.30),'glass',n=14,k=8); ring((0,0,-.66),.16,.014,'washi_glow',n=18); finish('ironwood_cage_pendant','铁丝几何菱形笼罩复古吊灯','lighting','ceiling',interact='toggle_light')

def ironwood_matte_ceiling_fan():
    rod((0,0,-.05),(0,0,-.32),.025,'iron_black'); cyl((0,0,-.40),.15,.18,'iron_black',20); ring((0,0,-.50),.14,.018,'copper',n=20)
    for a in (0,tau/3,2*tau/3):
        x,y=.42*cos(a),.42*sin(a); shape((x/2,y/2,-.53),[(0,0),(.52,.08),(.24,.18),(-.20,.10)],.035,'iron_black')
        rod((.10*cos(a),.10*sin(a),-.52),(x*.74,y*.74,-.52),.018,'iron_black')
    finish('ironwood_matte_ceiling_fan','极简哑光黑三叶工业吊扇','lighting','ceiling',interact='toggle_fan')

def build():
    ironwood_kitchenette(); ironwood_cupboard(); ironwood_cart(); ironwood_dresser(); ironwood_low_table(); ironwood_dining_table(); ironwood_chair(); ironwood_bed(); ironwood_workbench(); ironwood_leather_sofa(); ironwood_pipe_bookshelf(); ironwood_standing_desk(); ironwood_ergo_chair(); ironwood_bar_table(); ironwood_drafting_stool(); ironwood_mesh_locker(); ironwood_vinyl_rack(); ironwood_grid_mirror(); ironwood_garment_rack(); ironwood_swing_floor_lamp(); ironwood_geo_loft_rug(); ironwood_snake_plant()
    ironwood_ultrawide_monitor(); ironwood_mech_keyboard(); ironwood_mini_pc_tower(); ironwood_architect_lamp(); ironwood_edison_lamp(); ironwood_pour_over_stand(); ironwood_matte_kettle(); ironwood_knife_block(); ironwood_wire_fruit_basket(); ironwood_gear_desk_clock(); ironwood_studio_monitors(); ironwood_headphone_stand(); ironwood_desk_organizer(); ironwood_concrete_cactus(); ironwood_levitating_globe(); ironwood_propagation_stand(); ironwood_capsule_tower(); ironwood_tablet_dock()
    ironwood_wall_clock(); ironwood_pegboard_wall(); ironwood_pipe_wall_shelf(); ironwood_wire_memo_grid(); ironwood_pulley_sconce(); ironwood_blueprint_frame(); ironwood_magnetic_knife_bar()
    ironwood_linear_pendant(); ironwood_cage_pendant(); ironwood_matte_ceiling_fan()
