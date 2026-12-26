from math import *
from rakieta import rng,rocket
from wyrzut import eject
from okret import seg,boat
G=9.81
print('V kadluba D10 Lc77',pi*25*77+pi*1000/12, 'okret',boat(10,77,.03))
print('zgniecenie 10m 30mm 550',2*550*.03/10, 2*550e6*.03/10/(1025*G))
print('udzial masy poszycia: ',[ (h,round(1.4*4*7.85/1.025*(1025*G*h*1.5/550e6)/2,3)) for h in (100,200,300,400,600)])
print('zeza',(acos(.55)-.55*sqrt(1-.55**2))/pi)
for xx in (5,30): print('trym 10 t na',xx, degrees(atan(10*xx/(6500*.30))))
def rise(): pass
print('wyciek 10cm 200m',.6*pi*.01/4*sqrt(2*G*200)*1025, 'bez cisnienia')
print('szasowanie 784 m3 na 200 m bar*m3',784*(1+1025*G*200/1e5/1.0), ' na 30 m',784*(1.013+1025*G*30/1e5))
print('predkosc 11 MW',(2*.75*11e6/(1025*.0033*3050))**(1/3)/.5144, '22 MW',(2*.75*22e6/(1025*.0033*3050))**(1/3)/.5144)
print('kaw 50,100 m',[round(sqrt((101325+1025*G*h)/(512.5*k))/.5144,1) for h in (50,100) for k in (31,14)])
print('zasieg nasluchu',[(L,round(10**((L-70)/20))) for L in (110,120,130,140,150)])
print('Ciolk 1', 240*G*log(14.4/6.18))
print('zasieg',[(v,round(rng(v)/1e3)) for v in (1500,3000,5000,7000)])
print('wyrzut: v wzor',sqrt(2*(.9e6*pi*1.37**2/4/13100-G)*8.7))
print('makieta',eject(13100,1.37,8.7,15,dp=.3e6),eject(13100,1.37,8.7,15,dp=.1e6),eject(13100,1.37,8.7,60,dp=.15e6))
A=pi*1.37**2/4
print('zanik predkosci na 20 m wykladniczo',exp(-.5*1025*.15*A/(1.05*13100)*20))
print('powietrze na strzal bar m3',13.03*pi*1.67**2/4*9.7,'zuzyte z 20 m3 przy 250 bar',20*250)
for T,H,L in ((7,2,84),(10,3,71),(10,3,84),(10,3,112),(10,3,157),(12,5,112)):
    lam=G*T*T/2/pi;x=pi*L/lam;print('fala',T,H,L,'lam',round(lam,1),'przechyl',round(degrees(pi*H/lam*abs(sin(x)/x)),2),'v_orb 0/15/30',[round(pi*H/T*exp(-2*pi/lam*z),2) for z in (0,15,30)])
print('trwalosc 90 dni', {k:round(exp(-90/365/t),3) for k,t in dict(c1=.5,c2=12,s1=5,s2=15,s3=25).items()})
print('masa butli',2*7850*25e6/400e6)
for u in (1,2,3,4): print('stery u',u,.5*1025*30*.6*u*u/G/1000)
# wynurzanie po szasowaniu: pusty 100 m3 balastu, M 6500
W=102.5;print('ped wynurzania',sqrt(W*G/(.5*1.025*.85*112*10)))
# zanurzenie i freeboard: V 90% kadluba
def draft(frac):
    lo,hi=-1,1
    for _ in range(60):
        m=(lo+hi)/2; f=(acos(-m)+m*sqrt(1-m*m))/pi
        lo,hi=(m,hi) if f<frac else (lo,m)
    return (1+m)/2
print('zanurzenie/D przy V 0.88',draft(.88), draft(.8))
