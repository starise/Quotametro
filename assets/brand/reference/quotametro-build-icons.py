"""OpenQuota geometric Q / second vector study. Python 3 standard library only.
Generate mark and tray geometry from shared parameters. No repository changes.
"""
from math import sin, cos, asin, tan, radians, degrees, ceil
from pathlib import Path
import sys

R, r = 100.0, 60.0
PROFILES = {"master": (9.0, (-66.0, -37.0, -8.0)),
            "compact": (10.5, (-66.0, -37.0, -8.0)),
            "micro": (13.0, (-67.0, -37.0, -7.0))}
GAP, CUTS = PROFILES["master"]
TAIL_ANGLE, TAIL_WIDTH, TAIL_TOP, TAIL_BOTTOM = 50.0, 35.0, 29.0, 100.0
TAIL_X = 2.0
S, CX, CY = 1.10, 117.0, 120.0
A = radians(TAIL_ANGLE)
DL = TAIL_X*sin(A)-TAIL_TOP*cos(A)
DR = DL+TAIL_WIDTH

def fmt(x): return f'{x:.4f}'.rstrip('0').rstrip('.') or '0'
def xy(p): return f'{fmt(CX+S*p[0])} {fmt(CY+S*p[1])}'
def point(radius,angle):
    t=radians(angle); return (radius*cos(t),radius*sin(t))
def M(p): return 'M'+xy(p)
def L(p): return 'L'+xy(p)
def arc(radius,a,b):
    # Cubic Bezier arcs, <= 90 degrees each, no SVG arc commands.
    n=ceil(abs(b-a)/90); step=(b-a)/n; result=[]
    for i in range(n):
        u=radians(a+i*step); v=radians(a+(i+1)*step); k=4/3*tan((v-u)/4)
        p=(radius*cos(u),radius*sin(u)); q=(radius*cos(v),radius*sin(v))
        c1=(p[0]-k*p[1],p[1]+k*p[0]); c2=(q[0]+k*q[1],q[1]-k*q[0]);
        result.append('C'+xy(c1)+' '+xy(c2)+' '+xy(q))
    return ' '.join(result)
def edge(rad,d): return TAIL_ANGLE-degrees(asin(d/rad))
def cut(rad,center,side): return center+side*degrees(asin(GAP/(2*rad)))
def tail_at(y,d):return ((d+y*cos(A))/sin(A),y)
TL,TR,BR,BL=[tail_at(y,d) for y,d in [(TAIL_TOP,DL),(TAIL_TOP,DR),(TAIL_BOTTOM,DR),(TAIL_BOTTOM,DL)]]

def main_ring(d):
    a,b=edge(R,d),cut(R,CUTS[0],-1)+360
    c,e=cut(r,CUTS[0],-1)+360,edge(r,d)
    return ' '.join([M(point(R,a)),arc(R,a,b),L(point(r,c)),arc(r,c,e),'Z'])
def main_union():
    a,b=edge(R,DL),cut(R,CUTS[0],-1)+360
    c,e=cut(r,CUTS[0],-1)+360,edge(r,DL)
    return ' '.join([M(point(R,a)),arc(R,a,b),L(point(r,c)),arc(r,c,e),L(TL),L(TR),L(BR),L(BL),'Z'])
def tick(i):
    a,c=cut(R,CUTS[i],1),cut(r,CUTS[i],1)
    if i+1<len(CUTS):b,e=cut(R,CUTS[i+1],-1),cut(r,CUTS[i+1],-1)
    else:b,e=edge(R,DR+GAP),edge(r,DR+GAP)
    return ' '.join([M(point(R,a)),arc(R,a,b),L(point(r,e)),arc(r,e,c),'Z'])
TAIL=' '.join([M(TL),L(TR),L(BR),L(BL),'Z'])
# Extend ring under the tail to prevent a background seam in compositing.
def configure(profile):
    global GAP, CUTS, TICKS, TRACK, MARK
    GAP, CUTS = PROFILES[profile]
    TICKS = [tick(i) for i in range(3)]
    TRACK = [main_ring(DR-1), *TICKS]
    MARK = [main_union(), *TICKS]
configure("master")

def path(d,id=None,fill=None):return f'<path'+(f' id="{id}"' if id else '')+(f' fill="{fill}"' if fill else '')+f' d="{d}"/>'
def doc(body):return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240" width="240" height="240">\n'+body+'\n</svg>\n'
def mark(color):return doc(f'  <g id="openquota-mark" fill="{color}">\n'+ '\n'.join('    '+path(d,f'mark-{i}') for i,d in enumerate(MARK))+'\n  </g>')
def tray():return doc('  <g id="openquota-tray">\n    <g id="track" fill="#8E8E93" fill-opacity="0.588235">\n'+'\n'.join('      '+path(d,f'track-segment-{i}') for i,d in enumerate(TRACK))+'\n    </g>\n    <g id="fill" fill="#1689EF">\n'+'\n'.join('      '+path(d,f'fill-segment-{i}') for i,d in enumerate(TRACK))+'\n    </g>\n    '+path(TAIL,'q-tail','#1689EF')+'\n  </g>')
if __name__=='__main__':
    out=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).parent
    out.mkdir(exist_ok=True,parents=True)
    for profile in PROFILES:
        configure(profile)
        suffix='' if profile=='master' else '-'+profile
        for name,color in [('openquota-mark','#17191E'),('openquota-mark-light','#F5F6F8'),('openquota-mark-azure','#1689EF')]:
            (out/(name+suffix+'.svg')).write_text(mark(color))
        (out/('openquota-tray-'+profile+'.svg')).write_text(tray())
