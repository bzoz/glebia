from math import *
G=9.81
def sgn(x):return (x>0)-(x<0)
def run(order,xs,dW,p,M=6118.,L=106.,D=10.,BG=.30,dt=.05,gap=30,comp=.3,trimrate=0.0,u=1.5,Spl=30,hover=True,tail=180,trace=None):
    """dW t na odpalenie (+ ciezszy); p ped rakiety t*m/s; comp t/s; trimrate t*m/s; u m/s; Spl m2 sterow"""
    Mz=2*M; I=2*M*L*L/16; w=z=th=om=0; W=Mo=B=mc=0; t=0;nx=0;mz=mth=0;up=0
    kth=M*G*BG; c=2*.25*sqrt(I*kth); n=len(order)
    Fpl=.5*1.025*Spl*.6*u*u   # kN
    while t<n*gap+tail:
        if nx<n and t>=nx*gap:
            x=xs[order[nx]];W+=dW;Mo+=dW*x; w+=p/Mz; om+=p*x/I; nx+=1
        # stery: P-D na glebokosc
        F=max(-Fpl,min(Fpl,-(.02*z+.6*w)*M*.05*G))
        # zbiornik kompensacyjny: znana zmiana + poprawka od glebokosci
        cmd=W+((.3*z+15*w)*(1 if hover else 0)); cmd=max(W-40,min(W+40,cmd))
        B+=max(-comp*dt,min(comp*dt,cmd-B))
        mc+=max(-trimrate*dt,min(trimrate*dt,Mo+M*BG*(sin(th)+20*om)*1.0-mc)) if trimrate else 0
        net=(W-B)*G+F; dr=.5*1.025*.85*L*D*w*abs(w)
        w+=(net-dr)/Mz*dt; z+=w*dt
        om+=((Mo-mc)*G-kth*sin(th)-c*om)/I*dt; th+=om*dt; t+=dt
        if z>mz:mz=z
        if z<up:up=z
        mth=max(mth,abs(degrees(th)))
        if trace is not None and int(t/dt)%200==0:trace.append((round(t),round(z,1),round(degrees(th),2)))
    return round(mz,2),round(up,2),round(mth,2)
if __name__=='__main__':
    xs=[5+(3.5-i)*3.5 for i in range(8)]
    seqs=[('od dziobu',list(range(8))),('od srodka',[3,4,2,5,1,6,0,7]),('od koncow',[0,7,1,6,2,5,3,4])]
    p=13.1*36
    for gap in (15,30,60):
     for nm,dW in (('sucha',8.6),('zalana',-.8)):
      for s,sq in seqs:
        print(gap,nm,s,'(w dol m, w gore m, stopnie)  bez trymu',run(sq,xs,dW,p,gap=gap),' trym 3',run(sq,xs,dW,p,gap=gap,trimrate=3))
    print('bez automatu',run(seqs[1][1],xs,8.6,p,hover=False,trimrate=3), 'u=0.5',run(seqs[1][1],xs,8.6,p,u=.5,trimrate=3),'komp .1',run(seqs[1][1],xs,8.6,p,comp=.1,trimrate=3),'komp 1',run(seqs[1][1],xs,8.6,p,comp=1,trimrate=3))
    a=[];run([0],[17.25],8.6,p,comp=0,trimrate=0,hover=False,u=0,trace=a,tail=600);print(a[::3])
    print(degrees(atan(8.6*17.25/(6118*.3))))
