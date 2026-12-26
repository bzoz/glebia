from math import *
G=9.81;RO=1.025
STAL={'A':(340,7.85,.03),'B':(550,7.85,.05),'C':(690,7.85,.08),'Ti':(800,4.5,.25)}  # MPa, t/m3, mln/t
BILGE=.168
def seg(R,z): # pole ponizej z (od osi), z<0
    return R*R*acos(-z/R)+z*sqrt(R*R-z*z)
def boat(D,Lc,t,steel='B',gap=0,Pth=78,eta=.15,crewk=1.0,nr=8,rows=2,Dr=1.37,Lr=8.7,mr=13.1,lead=None,air=20,batt=100,sonar=100,sail=True,npart=6,extra=0,C=.0033,etap=.75,dtube=.3,rt='zwykly',mt='zwykla',aux=.2,wet=False,rprice=3):
    s,rs,ps=STAL[steel]; R=D/2;A=pi*R*R;Do=D+2*gap;Ao=pi*Do*Do/4
    Vp=A*Lc+pi*D**3/12
    Sp=pi*D*Lc+2*1.38*A*1.0
    m={}
    m['poszycie']=1.4*rs*Sp*t
    m['grodzie']=npart*2*rs*A*.02*(D/10)
    Lout=Lc+3.5*Do; S=pi*Do*(Lc+2.53*Do)
    m['kadlub lekki']=.088*S
    pc=2*s*t/D; hc=pc*1e6/(1025*G)
    V={}
    if Pth: a,b=dict(lekki=(200,6),zwykly=(300,11),cichy=(400,13))[rt];m['reaktor']=a+b*Pth;V['reaktor']=m['reaktor']/1.2
    Psh=Pth*eta
    a,b=dict(lekka=(100,18),zwykla=(250,25),cicha=(400,40))[mt];m['maszynownia']=a+b*Psh;V['maszynownia']=m['maszynownia']/.6
    Nt=nr*rows
    crew=round((40+2.5*Nt+.4*Pth)*crewk)
    m['zaloga']=5*crew;V['zaloga']=12*crew
    m['centrala']=120;V['centrala']=300
    Dt=Dr+dtube;Lt=Lr+1.0;pitch=1.6*Dt+.8
    m['wyrzutnie']=Nt*1.0*(pi*Dt*Lt)*.30;  m['rakiety']=Nt*mr
    hg=max(0,Lt-.95*D); Lm=nr*pitch
    V['wyrzutnie']=Lm*A*(1-BILGE)
    m['bateria']=batt;m['sprezone powietrze']=1.3*air;m['sonar']=sonar
    m['osprzet']=aux*Vp+extra
    full=(V.get('reaktor',0)+V['maszynownia'])/A; part=(V['zaloga']+V['centrala'])/(A*(1-BILGE))+Lm
    need=full+part
    Vext=m['kadlub lekki']/7.85+Nt*pi*Dt*Dt/4*hg+air
    W=RO*(Vp+Vext); tot=sum(m.values()); 
    Vends=(2/3*1.3+.5*2.2)*Ao*Do-pi*D**3/12; Vmbt=.6*Vends+.75*(Ao-A)*Lc
    CS=C*S+ (C*2*hg*Lm+.05*hg*.7*D if hg else 0)
    v=(2*etap*Psh*1e6/(1025*CS))**(1/3) if Psh else 0
    price=ps*1.5*m['poszycie']+.03*(m['kadlub lekki']+m['grodzie'])+35+.25*sonar+.15*batt+.2*air+.02*m['osprzet']+.05*crew
    price+=dict(lekki=1.0,zwykly=1.3,cichy=1.8)[rt]*Pth+dict(lekka=.8,zwykla=1,cicha=1.6)[mt]*(20+3*Psh)
    price+=Nt*(2+.2*Lt*Dt+rprice)
    return dict(Vp=Vp,W=W,m=tot,ol=W-tot,olp=(W-tot)/W*100,Lneed=need,Lc=Lc,L=Lout,S=S,reserve=Vmbt/(Vp+Vext)*100,hc=hc,htest=hc/1.5,v=v/.5144,crew=crew,hg=hg,Vmbt=Vmbt,price=price,Lm=Lm,parts={k:round(x) for k,x in m.items()})
def show(n,r):print(n);print('  ',{k:(round(x,2) if isinstance(x,float) else x) for k,x in r.items()})
if __name__=='__main__':
    show('GW: 6055/6817, 116 m, 22 w, 210 m',boat(10.06,71,.029))
    show('Hotel ~4080/5345 114 m 26 w',boat(7.5,83,.027,gap=.85,Pth=140,eta=.186,nr=3,rows=1,rt='lekki',mt='lekka',Dr=1.3,Lr=11.8,mr=13.7,crewk=1,C=.0036))
    show('Yankee 7700/9600 128-132 m 27 w 400 m',boat(9.4,103,.045,steel='B',gap=1.0,Pth=180,eta=.213,rt='lekki',mt='lekka',nr=8,Dr=1.5,Lr=8.9,mr=14.2,crewk=.8))
    show('Ohio 16764/18750 170 m 20-25 w 240+',boat(12.8,122,.043,steel='B',Pth=220,eta=.12,nr=12,Dr=2.11,Lr=13.6,mr=59,crewk=.8))
    for D,t,s in ((4.7,.0185,340),(4.7,.021,340)):print('VIIC',2*s*t/D*1e6/(1025*G))
