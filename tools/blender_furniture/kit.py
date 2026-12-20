"""Low-poly furniture primitives. Dimensions are full spans in metres, front is -Y."""
from math import sin, cos, pi, tau, sqrt, radians
import bmesh
from mathutils import Vector, Euler, Matrix
import core
from core import finish

ZERO = (0, 0, 0)


def mesh(p, verts, faces, m, rot=ZERO):
    matrix = rot if isinstance(rot, Matrix) else Euler(rot).to_matrix()
    core.geometry.add([matrix @ Vector(v) + Vector(p) for v in verts], faces, m)


def box(p, size, m, r=.025, rot=ZERO, seg=2):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    bmesh.ops.scale(bm, vec=size, verts=list(bm.verts))
    if r:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=min(r, min(size)*.49),
                        segments=seg, affect='EDGES', profile=.5)
    bm.verts.index_update()
    mesh(p, list(v.co for v in bm.verts), [[v.index for v in f.verts] for f in bm.faces], m, rot)
    bm.free()


def _strip(rows, wrap=False, cap=True):
    n = len(rows[0])
    faces = [(j*n+i, j*n+(i+1)%n, ((j+1)%len(rows))*n+(i+1)%n,
              ((j+1)%len(rows))*n+i)
             for j in range(len(rows)-1+int(wrap)) for i in range(n)]
    if not wrap and cap:
        faces.extend([tuple(reversed(range(n))), tuple(range((len(rows)-1)*n,len(rows)*n))])
    return sum(rows, []), faces


def lathe(p, profile, m, n=20, rot=ZERO, *, aspect=1, pleats=0):
    rows = [[(max(.0001,r)*(1-pleats*(i%2))*cos(i*tau/n),
              max(.0001,r)*aspect*(1-pleats*(i%2))*sin(i*tau/n), z)
             for i in range(n)] for r,z in profile]
    mesh(p, *_strip(rows), m, rot)


def cyl(p, r, h, m, n=20, rot=ZERO):
    lathe(p, [(r,-h/2),(r,h/2)], m, n, rot)


def rod(a, b, r, m, r2=None, n=10):
    v = Vector(b)-Vector(a)
    lathe(a, [(r,0),(r if r2 is None else r2,v.length)], m,n,
          v.to_track_quat('Z','Y').to_matrix())


def ball(p, size, m, rot=ZERO, n=12, k=7):
    x,y,z = (v/2 for v in size)
    rows = [[(x*cos(i*tau/n)*sin(j*pi/k),y*sin(i*tau/n)*sin(j*pi/k),-z*cos(j*pi/k))
             for i in range(n)] for j in range(1,k)]
    verts, faces = _strip(rows,cap=False)
    end = len(verts)
    verts += [(0,0,-z),(0,0,z)]
    for i in range(n):
        faces.extend([(end,(i+1)%n,i),(end+1,end-n+i,end-n+(i+1)%n)])
    mesh(p,verts,faces,m,rot)


def tube(points, r, m, n=6, closed=False):
    pts = list(map(Vector,points))
    rows = []
    u = None
    for i,p in enumerate(pts):
        a = pts[i-1] if i or closed else p
        b = pts[(i+1)%len(pts)] if i+1<len(pts) or closed else p
        t = (b-a).normalized()
        if u is None or abs(u.dot(t))>.98:
            u = t.orthogonal()
        u = (u-t.dot(u)*t).normalized()
        v = t.cross(u)
        rows.append([p+r*(u*cos(j*tau/n)+v*sin(j*tau/n)) for j in range(n)])
    mesh(ZERO,*_strip(rows,closed),m)


def curve(points, r, m, n=6, steps=3):
    pts = list(map(Vector,points))
    pts = [pts[0],*pts,pts[-1]]
    path = []
    for a,b,c,d in zip(pts,pts[1:],pts[2:],pts[3:]):
        for j in range(steps):
            t = j/steps
            path.append(b+.5*((c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3))
    tube(path+[pts[-1]],r,m,n)


def ring(p, R, r, m, rot=ZERO, n=24, k=6):
    rows = [[((R+r*cos(j*tau/k))*cos(i*tau/n),(R+r*cos(j*tau/k))*sin(i*tau/n),
              r*sin(j*tau/k)) for j in range(k)] for i in range(n)]
    mesh(p,*_strip(rows,True),m,rot)


def shape(p, points, d, m, rot=ZERO):
    # Blender tessellates the concave end caps on export.
    area = sum(x*b-z*a for (x,z),(a,b) in zip(points,points[1:]+points[:1]))
    pts = points[::-1] if area>0 else points
    mesh(p,*_strip([[(x,y,z) for x,z in pts] for y in (-d/2,d/2)]),m,rot)


def star(p, r, d, m, rot=ZERO):
    shape(p,[(sin(i*pi/5)*s,cos(i*pi/5)*s) for i in range(10)
             for s in [r*(.48 if i%2 else 1)]],d,m,rot)


def heart(p, w, h, d, m, rot=ZERO):
    shape(p,[(w*.5*sin(t)**3,h*(13*cos(t)-5*cos(2*t)-2*cos(3*t)-cos(4*t)+2.5)/29)
             for t in (i*tau/24 for i in range(24))],d,m,rot)


def leaf(a,b,w,m):
    # Folded midrib, arched tip and a thin underside.
    v = Vector(b)-Vector(a)
    u = Vector((-v.y,v.x,0)).normalized() if abs(v.x)+abs(v.y) else Vector((1,0,0))
    normal = v.normalized().cross(u)
    rows = []
    for i,k in enumerate((.04,.64,.94,1,.67,.015)):
        c = Vector(a)+v*(i/5)+normal*w*.42*sin(i*pi/5)
        rows.append([c+u*x*w*k+normal*w*z*k for x,z in ((-.5,.12),(0,0),(.5,.12),(0,-.07))])
    verts,faces = _strip(rows)
    mesh(ZERO,verts,[f[::-1] for f in faces],m)


def arch(p, w, h, d, m, rim=None):
    """Rounded crown, optionally a through opening with concentric inner arch."""
    r = w/2
    def edge(rad):
        return [(-rad,0)]+[(-rad*cos(i*pi/16),h-r+rad*sin(i*pi/16)) for i in range(17)]+[(rad,0)]
    shape(p,edge(r)+(edge(r-rim)[::-1] if rim else []),d,m)

