"""Music studio floor furniture, hand-built silhouettes."""
from kit import *
SERIES_LABEL = '音乐工作室与黑胶影音'
FRONT = (pi/2,0,0)


def music_upright_piano():
    box((0,0,.72),(1.52,.52,1.42),'walnut',.055,seg=2); box((0,-.285,.75),(1.28,.035,.54),'dark',.015)
    box((0,-.31,1.34),(1.32,.04,.05),'gold',.01)
    # Flat, individually separated keys keep the readable keyboard silhouette within the triangle budget.
    for i in range(12): box((-.52+i*.095,-.34,.96),(.078,.11,.025),'white',0); box((-.48+i*.095,-.35,1.03),(.045,.08,.16),'dark',0)
    for x in (-.56,.56): box((x,.03,.15),(.12,.4,.3),'walnut',.025)
    finish('music_upright_piano','经典亮黑立式原声木钢琴','music',price=6200)


def music_piano_bench():
    cyl((0,0,.48),.34,.14,'leather_brown',24); ring((0,0,.55),.31,.025,'gold',n=20)
    for x in (-.23,.23):
        rod((x,-.1,.05),(x*.82,-.1,.42),.035,'iron_black'); rod((x,.1,.05),(x*.82,.1,.42),.035,'iron_black')
    cyl((0,0,.12),.08,.18,'iron_black',16); ring((0,0,.20),.11,.02,'chrome')
    finish('music_piano_bench','软皮拉扣可调高度钢琴长凳','music',interact='sit')


def music_cello_stand():
    rod((-.23,0,0),(-.23,0,.92),.035,'mahogany'); rod((.23,0,0),(.23,0,.92),.035,'mahogany'); box((0,0,.08),(.62,.34,.08),'walnut',.025)
    lathe((0,-.02,.83),[(.22,0),(.28,.08),(.18,.18),(.12,.46),(.20,.62),(.12,.88)],'mahogany',24,aspect=.72)
    curve([(-.08,-.16,.47),(-.11,-.19,.75),(-.08,-.19,1.15),(0,-.19,1.32),(.08,-.19,1.15),(.11,-.19,.75),(.08,-.16,.47)],.018,'gold')
    finish('music_cello_stand','复古木纹大提琴与实木落地琴架','music',price=3100)


def music_drum_kit():
    cyl((0,0,.48),.36,.34,'diner_red',24); cyl((-.55,-.02,.38),.27,.28,'diner_red',20); cyl((.54,.02,.42),.25,.3,'teal',20)
    for x,y in ((-.3,-.25),(.3,-.25),(-.52,.18),(.52,.2)):
        rod((x,y,0),(x*.82,y*.78,.35),.024,'iron_black'); cyl((x,y,.72),.2,.035,'gold',24)
    for x in (-.22,.22): rod((x,0,.55),(x*1.2,0,1.18),.012,'chrome'); cyl((x*1.2,0,1.2),.22,.025,'gold',24)
    finish('music_drum_kit','五件套摇滚金属光泽爵士架子鼓','music',price=4400)


def music_synth_stand():
    for x in (-.55,.55):
        rod((x,-.12,0),(x*.78,-.12,.72),.035,'iron_black'); rod((x,.12,0),(x*.78,.12,.72),.035,'iron_black')
    rod((-.7,0,.42),(.7,0,.42),.045,'chrome'); box((0,0,.78),(1.45,.46,.16),'dark',.04)
    for i in range(14): box((-.56+i*.086,-.25,.89),(.064,.17,.025),'white',.006)
    for i in range(7): cyl((-.45+i*.15,.11,.91),.035,.025,'neon_cyan',12)
    finish('music_synth_stand','双层 X 支架电子合成器键盘台','music',price=2600,support_top_y=.86)


def music_dj_booth():
    box((0,0,.52),(1.8,.72,1.04),'iron_black',.08); box((0,-.39,.88),(1.55,.04,.08),'mahogany',.018)
    for x in (-.48,.48):
        cyl((x,-.18,1.08),.28,.06,'chrome',24); cyl((x,-.18,1.12),.20,.025,'neon_cyan',24)
        ring((x,-.18,1.15),.22,.018,'neon_pink',n=24)
    for i in range(8): cyl((-.55+i*.16,.12,1.09),.035,.08,'gold',12)
    finish('music_dj_booth','霓虹双转盘专业 DJ 打碟台','music',price=5200,support_top_y=1.08)


def music_guitar_amp_stack():
    box((0,0,.48),(.82,.52,.82),'diner_red',.055); box((0,0,1.22),(1.0,.6,.62),'dark',.05)
    for z in (.35,.62,1.09,1.37): ring((0,-.32,z),.21,.025,'gold',n=24); cyl((0,-.33,z),.18,.025,'iron_black',24,FRONT)
    for x in (-.28,0,.28): cyl((x,.05,1.53),.045,.12,'glow',12)
    finish('music_guitar_amp_stack','落地大功率复古吉他音箱箱头','music',price=2800)


def music_hifi_tower_speaker():
    box((0,0,.72),(.58,.48,1.45),'walnut',.05); box((0,-.265,.86),(.44,.025,.7),'dark',.01)
    for z,r in ((.55,.16),(1.0,.12),(1.36,.06)):
        cyl((0,-.29,z),r,.03,'iron_black',24,FRONT); ring((0,-.31,z),r+.018,.018,'gold',FRONT,n=24)
    box((0,0,.05),(.68,.56,.08),'mahogany',.02)
    finish('music_hifi_tower_speaker','核桃木双单元复古落地 Hi-Fi 音箱','music',price=2400)


def music_vintage_mic_stand():
    cyl((0,0,.035),.28,.07,'iron_black',24); rod((0,0,.06),(0,0,1.18),.028,'chrome'); curve([(0,0,1.18),(.04,-.05,1.34),(.02,-.12,1.5)],.024,'chrome')
    cyl((.02,-.14,1.56),.09,.24,'chrome',20,FRONT); ring((.02,-.14,1.56),.10,.016,'gold',FRONT,n=20)
    for i in range(6): rod((-.06+i*.024,-.2,1.48),(-.06+i*.024,-.2,1.64),.006,'iron_black',n=5)
    finish('music_vintage_mic_stand','复古镀铬立式爵士麦架与防喷罩','music',price=1800)


def music_triple_guitar_rack():
    box((0,0,.06),(1.28,.42,.12),'mahogany',.03)
    for x in (-.42,0,.42):
        rod((x,0,.1),(x*.9,0,.85),.025,'walnut'); rod((x-.08,-.12,.1),(x-.08,-.12,.65),.02,'gold')
        lathe((x,0,.93),[(.09,0),(.15,.08),(.12,.18),(.055,.42)],('red','teal','gold')[int((x+.42)*2.4)],18,aspect=.75)
        curve([(x-.05,-.09,1.02),(x-.08,-.1,1.38),(x+.04,-.1,1.48)],.012,'chrome')
    finish('music_triple_guitar_rack','三把吉他斜插实木落地吉他架','music',price=2200)


def music_alto_sax_stand():
    box((0,0,.05),(.5,.36,.1),'walnut',.025); rod((0,0,.09),(0,0,.82),.026,'iron_black'); curve([(0,0,.72),(.16,0,.86),(.2,0,1.08),(.12,0,1.35),(-.02,0,1.47)],.042,'gold')
    for z in (.48,.72,1.0): ring((.12,-.08,z),.12,.018,'gold',n=18); ball((.12,-.08,z),(.05,.05,.05),'copper',n=8,k=5)
    finish('music_alto_sax_stand','金色次中音萨克斯风落地支架','music',price=1900)


def music_mixing_desk():
    box((0,0,.55),(1.8,.72,1.1),'mahogany',.07); box((0,-.4,1.1),(1.56,.05,.08),'walnut',.012)
    box((0,.02,1.12),(1.48,.54,.045),'dark',.01)
    for i in range(10):
        x=-.62+i*.138; rod((x,-.12,1.15),(x,-.12,1.28-.04*(i%3)),.012,'chrome'); cyl((x,.15,1.16),.028,.035,('neon_cyan','neon_pink','gold')[i%3],12)
    for i in range(16): box((-.65+i*.086,-.29,1.15),(.055,.08,.018),'diner_red' if i%4==0 else 'teal',.004)
    finish('music_mixing_desk','录音棚双层专业混音工作台','music',price=5800,support_top_y=1.18)


def music_vinyl_library():
    box((0,0,.9),(1.7,.45,1.8),'mahogany',.045); box((0,-.25,.18),(1.58,.05,.12),'gold',.01)
    for z in (.43,.88,1.33,1.7): box((0,-.25,z),(1.55,.05,.045),'walnut',.01)
    for j,z in enumerate((.42,.87,1.32)):
        for i in range(7): box((-.59+i*.19,-.29,z+.18),(.13,.03,.34),('red','teal','gold','violet')[i%4],.006)
    finish('music_vinyl_library','复古红木黑胶唱片大陈列书柜','music',price=3800,support_top_y=1.84)


def music_sheet_music_stand():
    cyl((0,0,.035),.3,.06,'iron_black',20); rod((0,0,.06),(0,0,1.25),.022,'chrome'); box((0,-.06,1.18),(.72,.08,.5),'iron_black',.025)
    shape((0,-.12,1.2),[(-.28,-.17),(.28,-.17),(.28,.17),(-.28,.17)],.018,'cream')
    for z in (1.08,1.22,1.35): rod((-.22,-.14,z),(.22,-.14,z),.008,'gold')
    finish('music_sheet_music_stand','金属折叠交响乐团高脚谱架','music',price=1100)


def music_acoustic_screen():
    for x in (-.56,0,.56):
        box((x,0,.75),(.5,.12,1.5),('teal','violet','red')[int((x+.56)*2)],.035)
        for z in (.28,.52,.76,1.0,1.24):
            curve([(x-.2,-.08,z),(x,-.12,z+.11),(x+.2,-.08,z)],.026,'foam' if False else 'sage',n=6)
        rod((x,0,.03),(x,0,1.48),.018,'iron_black')
    finish('music_acoustic_screen','声学波浪海绵立式录音吸音屏风','music',price=2600)


def music_conga_drums():
    box((0,0,.04),(.9,.42,.08),'walnut',.025)
    for x,h,r,m in ((-.25,.82,.22,'mahogany'),(.25,.68,.19,'honey')):
        lathe((x,0,.08),[(r,0),(r*.9,.08),(r*.65,h*.72),(r*.72,h)],m,20,aspect=.82); ring((x,0,h+.02),r*.72,.025,'leather_brown',n=20)
        rod((x-.16,0,.08),(x-.16,0,h),.012,'gold'); rod((x+.16,0,.08),(x+.16,0,h),.012,'gold')
    finish('music_conga_drums','拉丁双联木质康加打击手鼓架','music',price=2100)


def music_marimba_stand():
    for x in (-.68,.68): rod((x,0,0),(x,0,.72),.04,'mahogany'); box((x,0,.04),(.18,.52,.08),'iron_black',.02)
    for i in range(11):
        x=-.58+i*.116; h=.68-.02*abs(i-5); box((x,0,h),( .105,.66,.08),('walnut','honey')[i%2],.018)
        rod((x,-.34,h-.04),(x,-.34,.2),.009,'gold')
    finish('music_marimba_stand','实木高脚专业木琴马林巴琴','music',price=3400)


def music_listening_sofa():
    box((0,0,.28),(1.75,.72,.35),'walnut',.08); box((0,.25,.78),(1.72,.18,.92),'leather_brown',.07); box((0,-.08,.52),(1.62,.62,.32),'caramel',.12)
    for x in (-.72,.72): box((x,0,.48),(.18,.7,.55),'walnut',.05)
    for x in (-.54,.54): box((x,-.32,.72),(.38,.18,.3),'velvet_burgundy',.06,(.15,0,0))
    finish('music_listening_sofa','监听室焦糖皮质双人试听沙发','music',price=4200,interact='sit')


def music_reel_to_reel_console():
    box((0,0,.6),(1.35,.58,1.2),'walnut',.06); box((0,-.32,.95),(1.12,.04,.46),'dark',.02)
    for x in (-.34,.34): cyl((x,-.37,1.2),.22,.05,'silver',28,FRONT); ring((x,-.4,1.2),.17,.02,'gold',FRONT,n=24); cyl((x,-.42,1.2),.06,.02,'dark',20,FRONT)
    for i in range(5): cyl((-.38+i*.19,-.37,.94),.025,.035,'neon_cyan',12,FRONT)
    finish('music_reel_to_reel_console','复古开盘式大号磁带录音机立柜','music',price=3900)


def music_vinyl_record_rug():
    cyl((0,0,.015),.92,.03,'dark',48); ring((0,0,.034),.78,.018,'silver',n=40); ring((0,0,.037),.52,.014,'neon_pink',n=36); ring((0,0,.040),.13,.025,'gold',n=24); cyl((0,0,.045),.075,.018,'red',24)
    for i in range(16): rod((.2*cos(i*tau/16),.2*sin(i*tau/16),.05),(.72*cos(i*tau/16),.72*sin(i*tau/16),.05),.006,'silver',n=5)
    finish('music_vinyl_record_rug','黑胶大圆盘造型复古音乐地毯','music',price=900)


def music_musician_stool():
    cyl((0,0,.58),.3,.12,'leather_brown',24); ring((0,0,.64),.25,.022,'gold',n=20); rod((0,0,.06),(0,0,.52),.045,'iron_black'); cyl((0,0,.09),.23,.07,'iron_black',20)
    for i in range(4):
        t=i*tau/4; rod((0,0,.1),(.33*cos(t),.33*sin(t),.04),.022,'chrome')
    finish('music_musician_stool','乐手排练圆软垫脚踏高脚圆凳','music',interact='sit')


def music_award_showcase():
    box((0,0,.9),(1.15,.5,1.8),'gold',.045); box((0,-.28,.9),(1.0,.025,1.56),'glass',.008)
    box((0,.02,.16),(.96,.4,.08),'walnut',.015); box((0,.02,1.68),(.96,.4,.06),'walnut',.015)
    for x,z in ((-.3,.62),(0,1.02),(.3,.62)):
        cyl((x,-.05,z),.10,.05,'gold',24); rod((x,-.05,z+.03),(x,-.05,z+.3),.015,'gold'); star((x,-.05,z+.38),.10,.035,'gold',FRONT)
    finish('music_award_showcase','透明玻璃门黄金唱片奖项展示柜','music',price=3600)
