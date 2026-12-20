"""Small-scale ornaments shared by the cloud nursery and its keepsakes."""
from math import pi, sin, cos, tau

from kit import ball, box, cyl, heart, ring, rod, shape, star, tube

PAIR = (-1, 1)
FLAT = (-pi / 2, 0, 0)
FACE = (pi / 2, 0, 0)
SPECTRUM = ("rose", "peach", "yellow", "mint", "sky", "lilac")


def orbit(count, offset=0):
    for i in range(count):
        a = i * tau / count + offset
        yield i, cos(a), sin(a), a


def bead(p, size, mat, rot=(0, 0, 0)):
    ball(p, size, mat, rot, n=8, k=5)


def bead_feet(x, y, h, mat="gold"):
    for i in PAIR:
        for j in PAIR:
            rod((i*x, j*y, 0), (i*x*.9, j*y*.9, h), .028, mat, .046)
            bead((i*x, j*y, .035), (.074, .074, .068), mat)


def bow(p, w, ribbon="rose", knot="gold", tails=False):
    x, y, z = p
    for i in PAIR:
        bead((x+i*w*.222, y, z+w*.034), (w*.51, w*.27, w*.39),
             ribbon, (0, -i*.37, 0))
        if tails:
            pieces = [(.05, .07), (.35, -.48), (.21, -.44), (.16, -.56), (-.055, -.06)]
            shape((x, y+.047*w, z), [(i*w*u, w*v) for u, v in pieces], .085*w, ribbon)
    bead((x, y-.082*w, z), (.275*w, .268*w, .305*w), knot)


def crescent(p, r, d, mat, rot=(0, 0, 0)):
    # Two concentric-angle arcs sharing tips with a gently scooped inner edge.
    a = 1.14
    pts = [(r*cos(a+(tau-2*a)*i/19), r*sin(a+(tau-2*a)*i/19)) for i in range(20)]
    pts.extend((r*(cos(a)-.78*cos(t)), r*sin(a)*sin(t))
               for t in [(i/14-.5)*pi for i in range(1, 14)])
    shape(p, pts, d, mat, rot)


def scallop(p, w, h, d, count, mat, rot=(0, 0, 0), amplitude=.085):
    coords = []
    for i, u, v, a in orbit(8*count):
        extent = (1-amplitude + amplitude*cos(count*a))
        coords.append((w*.5*u*extent, h*.5*v*extent))
    shape(p, coords, d, mat, rot)


def cloud(p, w, d, mat, rot=(0, 0, 0)):
    # Tangent lobes, with the bottom left flat for a tabletop or lampshade.
    outline = [(-.33, -.19), (.33, -.19)]
    for x, y, r, a, b in ((.33, -.02, .17, -.5, .4),
                          (.105, .066, .214, .10, .835),
                          (-.185, .027, .17, .177, .818),
                          (-.345, -.035, .155, .495, 1.5)):
        for i in range(1, 10):
            t = pi*(a+(b-a)*i/10)
            outline.append((x+r*cos(t), y+r*sin(t)))
    shape(p, [(w*x, w*y) for x, y in outline], d, mat, rot)


def rainbow(p, r, line, palette=SPECTRUM, n=16):
    x, y, z = p
    for i, mat in enumerate(palette):
        ri = r-i*1.91*line
        tube([(x+ri*cos(k*pi/n), y, z+ri*sin(k*pi/n)) for k in range(n+1)],
             line, mat, n=7)
    for side in PAIR:
        cloud((x+side*r*.75, y-.7*line, z), .80*r, line*2.2, "white")


def dial(p, r, rim="gold"):
    x, y, z = p
    cyl(p, r, r*.12, "cream", 24, FACE)
    ring((x, y-.054*r, z), r*.98, .06*r, rim, FACE, 24, 5)
    for i, u, v, a in orbit(12):
        box((x+u*r*.79, y-.067*r, z+v*r*.79),
            (.15*r, .07*r, .053*r), "cocoa", 0, (0, -a, 0))
    for ex, ez in ((-.47, .26), (.35, .64)):
        rod((x, y-.105*r, z), (x+ex*r, y-.105*r, z+ez*r), .047*r, "dark", n=7)
    bead((x, y-.14*r, z), (r*.22,)*3, "rose")


def muzzle(p, w):
    x, y, z = p
    bead((x, y-.024*w, z-.118*w), (w*.406, w*.157, w*.262), "cream")
    bead((x, y-.104*w, z-.074*w), (.128*w, .081*w, .081*w), "cocoa")
    for side in PAIR:
        bead((x+side*w*.186, y, z), (.072*w, .066*w, .093*w), "dark")
        bead((x+side*w*.188, y-w*.027, z+w*.014), (.028*w,)*3, "white")
        bead((x+side*w*.26, y+w*.04, z-w*.074), (.116*w, .033*w, .058*w), "blush")


def pony(p, s, mane="pink", horn=True):
    """A little prancing horse in profile. Coordinates run from hoof to horn."""
    x, y, z = p

    def at(a, b, c):
        return x+a*s, y+b*s, z+c*s

    def part(a, b, c, u, v, w, mat, angle=0):
        bead(at(a, b, c), (s*u, s*v, s*w), mat, (0, angle, 0))

    part(0, 0, .4, .687, .316, .37, "cream", -.084)
    part(.191, 0, .574, .28, .248, .462, "cream", .398)
    part(.324, 0, .725, .424, .304, .305, "white", .31)
    part(.478, 0, .654, .161, .22, .173, "blush")
    for i in PAIR:
        part(.349, .138*i, .74, .05, .045, .064, "dark")
        part(.194, .086*i, .858, .089, .088, .155, "white", -.42)
        for j in PAIR:
            rod(at(j*.2, i*.079, .37), at(j*.264, i*.107, .054+.104*(i==j)),
                .067*s, "cream", .044*s, 7)
            part(j*.264, i*.107, .055+.104*(i==j), .117, .11, .11, "gold")
    if horn:
        rod(at(.338, 0, .839), at(.405, 0, 1.055), .06*s, "gold", .004*s, 9)
    for i, mat in enumerate((mane, "lilac", "sky", "mint")):
        part(.12-.052*i, 0, .797-.084*i, .236, .269, .16, mat, .35)
        part(-.34-.059*i, 0, .441-.06*i, .23, .132, .128, mat, .46)
    part(-.04, .0, .46, .24, .34, .286, mane)
    star(at(-.04, -.176, .46), .079*s, .025*s, "gold")

