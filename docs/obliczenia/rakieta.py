from math import *
G=9.81; RZ=6371e3
# paliwa: gestosc (z wypelnieniem), Isp, sucha frakcja czlonu (masa sucha/masa paliwa)
P={'ciekle1':(1250,.90,230,.16),'ciekle2':(1200,.90,280,.075),'stale1':(1700,.80,240,.15),'stale2':(1750,.88,265,.11),'stale3':(1800,.94,285,.07)}
def rocket(D,stages,payload,inst=200,nose=1.0,skirt=0.5):
    """stages: list (paliwo, dlugosc ziarna m, czas palenia s)"""
    A=pi*D*D/4; L=nose*D; ms=[];
    for f,l,tb in stages:
        rho,fill,isp,e=P[f]; mp=rho*fill*A*l; ms.append((mp,e*mp,isp,tb)); L+=l+skirt*D
    m=payload+inst+30*D*D; dv=0;top=m
    TW=None
    for mp,md,isp,tb in reversed(ms):
        m0=m+mp+md; dv+=isp*G*log(m0/(m0-mp)); m=m0; TW=mp*isp/tb/m0
    T=sum(s[3] for s in ms)
    loss=0.5*G*T+150
    v=dv-loss
    return dict(m=m,L=L,D=D,dv=dv,loss=loss,v=v,R=rng(v)/1e3,TW=TW,top=top,parts=[(round(a),round(b)) for a,b,_,_ in ms])
def rng(v):
    if v<=0:return 0
    nu=v*v/(G*RZ)
    if nu>=1:return pi*RZ
    s=nu/(2-nu); return 2*RZ*asin(s)
if __name__=='__main__':
    ref=[('R-13',13.7,11.8,600,rocket(1.3,[('ciekle1',7.0,90)],1600)),
    ('Polaris A-1',13.1,8.7,2200,rocket(1.37,[('stale1',4.1,55),('stale1',1.8,60)],500)),
    ('Polaris A-3',16.2,9.86,4600,rocket(1.37,[('stale2',4.9,60),('stale2',2.2,65)],500)),
    ('R-27',14.2,8.89,2400,rocket(1.5,[('ciekle2',6.5,125)],650)),
    ('R-29',32.8,13.2,7700,rocket(1.8,[('ciekle2',7.6,120),('ciekle2',2.2,90)],1100)),
    ('Trident II',59,13.58,7600,rocket(2.11,[('stale3',6.0,65),('stale3',1.9,65),('stale3',.5,40)],2800)),
    ('Trident II lzej',59,13.58,11500,rocket(2.11,[('stale3',6.0,65),('stale3',1.9,65),('stale3',.5,40)],1500)),
    ('R-39',84,16.1,8300,rocket(2.4,[('stale3',6.6,65),('stale3',2.4,65),('stale3',.8,45)],2550))]
    for n,m,L,R,r in ref: print(f"{n:16} m {r['m']/1e3:.1f}/{m} L {r['L']:.2f}/{L} dv {r['dv']:.0f} loss {r['loss']:.0f} R {r['R']:.0f}/{R} TW {r['TW']:.2f} {r['parts']}")
    for v in (1500,2000,3000,4000,5000,6000,7000,7500): print(v, round(rng(v)/1e3))
