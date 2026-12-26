from math import *
from okret import boat
from rakieta import rocket
from wyrzut import eject
KN=.5144
def noise(vkn,S,CS,etaT,Pth,rt='zwykly',mt='zwykla',h=100,blades='zwykla',garb=False):
    v=vkn*KN; P=.5*1025*CS*v**3/.75/1e6
    parts={}
    parts['pompy']={'lekki':128,'zwykly':120,'cichy':108}[rt]+10*log10(max(.2,(P/etaT)/Pth))
    if rt=='cichy' and P/etaT/Pth>.3: parts['pompy']+=12
    parts['turbina']={'lekka':141,'zwykla':135,'cicha':123}[mt]+10*log10(max(P,.5)/10)
    parts['oplyw']=120+60*log10(max(v,.5)/5)+10*log10(S/3000)+(4 if garb else 0)
    vk=sqrt((101325+1025*9.81*h)/(512.5*{'zwykla':31,'skosna':14}[blades]))
    if v>vk: parts['kawitacja']=145+60*log10(v/vk)
    L=10*log10(sum(10**(x/10) for x in parts.values()))
    return L,10**((L-70)/20),vk/KN,{k:round(x) for k,x in parts.items()}
def go(n,B,R,N,h,dp=None,u=1,H=2,vq=8,wet=False):
    r=rocket(*R); mn=dict(ciekle1=.8,ciekle2=1.2,stale1=1,stale2=1.4,stale3=2)[R[1][0][0]];rp=1+.15*r['m']/1e3*mn;b=boat(rprice=rp,Dr=r['D'],Lr=r['L'],mr=r['m']/1e3,**B)
    CS=.0033*b['S']; et=B.get('eta',.15)
    nz=noise(vq,b['S'],CS,et,B['Pth'],B.get('rt','zwykly'),B.get('mt','zwykla'),blades=B_bl.get(n.split()[0],'zwykla'),garb=b['hg']>1)
    Vt=pi*(r['D']+.3)**2/4*(r['L']+1); dWs=1.025*Vt-r['m']/1e3; dWm=1.025*pi*r['D']**2/4*r['L']*.92-r['m']/1e3
    print(f"{n}: D {B['D']} Lc {B['Lc']} L {b['L']:.0f} W {b['W']:.0f} olow {b['olp']:.1f}% miejsce {b['Lneed']:.1f}/{B['Lc']} zapas {b['reserve']:.0f}% test {b['htest']:.0f} m v {b['v']:.1f} w zal {b['crew']} garb {b['hg']:.1f} cena {b['price']:.0f} halas@{vq} {nz[0]:.0f} dB {nz[1]:.0f} m kaw {nz[2]:.0f} {nz[3]}")
    print(f"    rakieta m {r['m']/1e3:.1f} L {r['L']:.2f} R {r['R']:.0f} km TW {r['TW']:.2f} dv {r['dv']:.0f}  dW sucha {dWs:+.1f} zalana {dWm:+.1f}")
    print('    CENA',round(b['price']),'rakieta',round(rp,1))
    if 0: e=eject(r['m'],r['D'],r['L'],h,dp=dp,u=u,H=H,TW=r['TW']);print('    wyrzut',{k:round(x,1) for k,x in e.items()})
B_bl={'11':'skosna','5':'skosna','12':'skosna'}
c1='ciekle1';c2='ciekle2';s1='stale1';s2='stale2';s3='stale3'
S=dict(D=7.5,t=.018,steel='A',Pth=50,rt='lekki',mt='lekka',sonar=30,batt=60,air=15,npart=5)
if __name__=='__main__':
    K=dict
    go('1',dict(S,Lc=50,nr=1,rows=1),(1.0,[(c1,3.0,50)],500),1,0,vq=8)
    go('1 zla (startowa)',dict(S,Lc=43,nr=1,rows=1),(1.0,[(c1,3.0,50)],500),1,0,vq=8)
    go('2',dict(S,D=8,Lc=59,t=.026,nr=3,rows=1,Pth=70),(1.3,[(c1,6.6,90)],1000),3,0)
    go('2 grubsza',dict(S,D=8.8,Lc=52,t=.028,nr=3,rows=1,Pth=70),(1.3,[(c1,6.6,90)],1000),3,0)
    go('3',dict(S,Lc=50,nr=1,rows=1),(1.3,[(s1,5.6,55)],700),1,15,dp=.6e6)
    go('4',dict(S,D=8,Lc=57,t=.026,nr=2,rows=1,Pth=70),(1.37,[(s1,5.6,55)],700),2,25,dp=.7e6,H=2.5)
    go('5',dict(S,D=8.5,Lc=66,t=.028,nr=2,rows=1,Pth=70,rt='zwykly',mt='zwykla',sonar=100),(1.37,[(s1,5.6,55)],700),2,25,dp=.7e6,vq=9)
    go('5 lekka maszyna',dict(S,D=8,Lc=57,t=.026,nr=2,rows=1,Pth=70,sonar=100),(1.37,[(s1,5.6,55)],700),2,25,dp=.7e6,vq=9)
    go('6',dict(D=9,Lc=69,t=.026,steel='B',nr=4,rows=2,Pth=70),(1.37,[(s1,4.0,55),(s1,1.8,60)],600),8,25,dp=.8e6)
    go('6 jednostopniowa',dict(D=8.6,Lc=74,t=.025,steel='B',nr=4,rows=2,Pth=70),(1.4,[(s1,5.9,55)],600),8,25,dp=.8e6)
    go('7',dict(D=9.5,Lc=67,t=.028,steel='B',nr=4,rows=2,Pth=78),(1.5,[(s1,4.0,55),(s1,1.8,60)],600),8,25,dp=.8e6)
    go('7 ciekle',dict(D=9.3,Lc=68,t=.028,steel='B',nr=4,rows=2,Pth=78),(1.5,[(c2,5.4,110)],600),8,25,dp=.8e6)
    B8=dict(D=10,Lc=77,t=.030,steel='B',nr=8,rows=2,Pth=78);R8=(1.4,[(s1,4.1,55),(s1,1.8,60)],500)
    go('8',B8,R8,16,30,dp=.9e6)
    go('8 waska z garbem',dict(B8,D=9,Lc=92,t=.027),R8,16,30,dp=.9e6)
    go('8 lekka maszyna',dict(B8,D=9.4,Lc=73,t=.028,rt='lekki',mt='lekka'),R8,16,30,dp=.9e6)
    go('10',dict(D=10.5,Lc=78,t=.044,steel='B',nr=8,rows=2,Pth=100,crewk=.9),(1.4,[(s2,4.9,60),(s2,2.2,65)],500),16,40,dp=1e6)
    go('10 stal C',dict(D=10.5,Lc=76,t=.035,steel='C',nr=8,rows=2,Pth=90,crewk=.9),(1.4,[(s2,4.9,60),(s2,2.2,65)],500),16,40,dp=1e6)
    B11=dict(D=12.8,Lc=112,t=.050,steel='B',nr=12,rows=2,Pth=200,eta=.13,rt='cichy',mt='cicha',crewk=.8);R11=(1.9,[(s3,5.4,65),(s3,1.8,65),(s3,.6,40)],1500)
    go('11',B11,R11,24,40,dp=1.4e6,vq=8)
    go('11 @5 w',B11,R11,24,40,dp=1.4e6,vq=5)
    go('11 garb',dict(B11,D=11.5,Lc=132,t=.045),R11,24,40,dp=1.4e6,vq=5)
