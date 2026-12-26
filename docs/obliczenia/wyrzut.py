from math import *
G=9.81;RO=1025;PA=101325
def eject(m,D,L,h,dp=None,a=None,wet=False,u=1.0,H=2.0,T=7.0,t_ign=0.4,TW=2.2,Cd=0.15,eta=0.04,gim=6,dt=1e-3,mode='zimny',cap=0,trace=False):
    """h: glebokosc pokrywy. dp: nadcisnienie gazu ponad wode przy pokrywie [Pa]"""
    A=pi*D*D/4;V=A*L*0.92
    ph=PA+RO*G*h
    if a is not None: dp=m*(a+G)/A
    acc=dp*A/m-G
    s=0;v=0
    vexit=sqrt(max(0,2*acc*L)); tt=2*L/vexit if vexit>0 else 0
    # w wodzie: z = glebokosc srodka
    I=m*L*L/12; ma=1.05*m
    k=(2*pi/T)**2/G
    # wyjscie: ogon przy pokrywie, dziob L wyzej
    x=0;z=h-L/2;v=vexit;t=0;th=0.0;om=0.0
    # w czasie wychodzenia z rury: obrot od bocznego pradu
    # przyspieszenie katowe: I*om' = eta*RO*V*u*v (moment pary na smuklym ciele)
    vs=None;log=[]
    while z-(-L/2)>0 and v>0 and t<30:   # az ogon wyjdzie
        wetfrac=min(1,max(0,(z+L/2)/L))
        uz=u+pi*H/T*exp(-k*max(z,0))
        F=-0.5*RO*Cd*A*v*v*(1 if wetfrac>0.5 else wetfrac*2)-m*G+RO*G*V*wetfrac
        v+=F/ma*dt; om+=eta*RO*V*uz*v*wetfrac/I*dt; th+=om*dt; z-=v*dt; t+=dt
        if vs is None and z<=L/2: vs=v
    ok=v>0
    if not ok: return dict(vexit=vexit,p=(ph+dp)/1e5,ok=False,acc=acc/G,t=t)
    # w powietrzu do zaplonu
    th+=om*t_ign; hv=v*t_ign-G*t_ign**2/2; v2=v-G*t_ign
    al=6*TW*G*sin(radians(gim))/L
    tmax=th+om*om/(2*al)
    return dict(vexit=vexit,p=(ph+dp)/1e5,acc=acc/G,vs=vs,vt=v,twoda=t,th=degrees(th),om=degrees(om),h_ign=hv,v_ign=v2,thmax=degrees(tmax),hmax=v*v/2/G,Wgaz=(ph+dp)*A*L/1e6,ok=ok)
if __name__=='__main__':
    f=lambda r:{k:(round(x,2) if isinstance(x,float) else x) for k,x in r.items()}
    print('Polaris 30 m, 0.9 MPa',f(eject(13100,1.37,8.7,30,dp=.9e6)))
    for h in (12,15,20,25,30,40,50,60):
        for dp in (.4e6,.6e6,.9e6): print(h,dp/1e6,f(eject(13100,1.37,8.7,h,dp=dp)))
    print('u=2');
    for u in (0,1,2,3,4): print(u,f(eject(13100,1.37,8.7,30,dp=.9e6,u=u))['thmax'])
    for H,T in ((1,5),(2,7),(4,9),(6,11)):
        print(H,[round(eject(13100,1.37,8.7,h,dp=.6e6,H=H,T=T).get('thmax',999),1) for h in (12,15,20,25,30,40,50)])
    print('Trident',f(eject(59000,2.11,13.6,40,dp=1.6e6)))
