from math import *
from okret import boat
from rakieta import rocket
from salwa import run
def layout(name,B,R,order,comp=60,pumpz=-.78):
    r=rocket(*R); b=boat(Dr=r['D'],Lr=r['L'],mr=r['m']/1e3,**B); D=B['D'];Rr=D/2;A=pi*Rr*Rr;Lc=B['Lc']
    P=b['parts']; ft=.832; zb=-.68*0 
    # srodek ciezkosci przekroju nad zeza
    n=4000; num=den=0
    for i in range(n):
        z=-.55*Rr+(1.55*Rr)*(i+.5)/n; w=sqrt(max(0,Rr*Rr-z*z)); num+=w*z; den+=w
    zt=num/den
    V={'reaktor':(P['reaktor']/1.2/A,P['reaktor'],-.05*Rr),'maszynownia':(P['maszynownia']/.6/A,P['maszynownia'],-.1*Rr),
       'zaloga':(P['zaloga']/5*12/(A*ft),P['zaloga'],zt),'centrala':(300/(A*ft),P['centrala'],zt),
       'wyrzutnie':(b['Lm'],P['wyrzutnie']+P['rakiety'],(-.55*Rr if 0 else 0)+b['hg']/2)}
    free=Lc-sum(v[0] for v in V.values()); x=Lc/2; it=[]
    print(name,'luz',round(free,2),'zt',round(zt,2))
    for k in order:
        l,m,z=V[k]; it.append((k,m,x-l/2,z)); print('   ',k,'dl',round(l,1),'m',round(m),'x',round(x-l/2,1),'z',round(z,2)); x-=l
        if k=='wyrzutnie': xm=it[-1][2]
    it+= [('sonar',P['sonar'],Lc/2+.25*D+1.5,-.2*Rr),('poszycie+grodzie+osprzet',P['poszycie']+P['grodzie']+P['osprzet'],0,-.0*Rr),('kadlub lekki',P['kadlub lekki'],-.02*Lc,0.1*Rr),('bateria',P['bateria'],Lc*.2,-.78*Rr),('butle',P['sprezone powietrze'],0,-.78*Rr)]
    m=sum(i[1] for i in it); mx=sum(i[1]*i[2] for i in it); mz=sum(i[1]*i[3] for i in it)
    W=b['W']; lead=W-m-comp; lx=-mx/lead
    zG=(mz+lead*-.85*Rr+comp*-.78*Rr)/W
    print('   W',round(W),'suma',round(m),'olow',round(lead),'olow w x=',round(lx,1),'BG',round(-zG,2),'moment bez olowiu t*m',round(mx),'zanurzenie trymu bez niego',round(degrees(atan(mx/(W*-zG))),1))
    return b,-zG,xm,r
if __name__=='__main__':
    from zlecenia import S
    c1='ciekle1';s1='stale1'
    layout('1',dict(S,Lc=50,nr=1,rows=1),(1.0,[(c1,3.0,50)],500),['zaloga','centrala','wyrzutnie','reaktor','maszynownia'],comp=15)
    layout('4',dict(S,D=8,Lc=57,t=.026,nr=2,rows=1,Pth=70),(1.37,[(s1,5.6,55)],700),['zaloga','centrala','wyrzutnie','reaktor','maszynownia'],comp=20)
    b,BG,xm,r=layout('8',dict(D=10,Lc=77,t=.030,steel='B',nr=8,rows=2,Pth=78),(1.4,[(s1,4.1,55),(s1,1.8,60)],500),['zaloga','centrala','wyrzutnie','reaktor','maszynownia'],comp=80)
    p=r['m']/1e3*38; pitch=3.47
    xs=[xm+(3.5-(i//2))*pitch for i in range(16)]
    dzi=list(range(16)); sr=[6,8,7,9,4,10,5,11,2,12,3,13,0,14,1,15]
    print(xm,BG)
    for comp in (.3,.8):
     for gap in (15,30,45):
      for nm,dW in (('sucha',7.6),('zalana',-2.3)):
       for sn,sq in (('od dziobu',dzi),('od srodka',sr)):
        print('komp',comp,'co',gap,nm,sn,run(sq,xs,dW,p,M=6532,L=112,BG=BG,gap=gap,comp=comp,trimrate=6))
