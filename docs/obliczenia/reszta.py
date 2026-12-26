from math import *
from rakieta import *
from wyrzut import eject
from zlecenia import noise
from okret import boat
print('bateria v',22.7*(.4/11)**(1/3))
W=100;print('lod 1 m sila 100 t; szasowanie bar m3 z 20 m:',100/1.025*(1.013+1025*9.81*20/1e5))
R8=rocket(1.4,[('stale1',4.1,55),('stale1',1.8,60)],500);print(R8)
print('u',[(u,round(eject(R8['m'],1.4,R8['L'],30,dp=.9e6,u=u)['thmax'],1)) for u in (0,.5,1,1.5,2,3,4)])
for dp in (.15e6,.2e6,.3e6,.45e6,.6e6,.9e6,1.2e6):
    e=eject(R8['m'],1.4,R8['L'],30,dp=dp);print(dp/1e6,{k:round(x,1) for k,x in e.items()})
for H,T in ((0.5,4),(2,7),(3,10),(5,12)): print('fala',H,T,[round(eject(R8['m'],1.4,R8['L'],h,dp=.9e6,H=H,T=T)['thmax'],1) for h in (15,30,45)])
b=boat(10,77,.03);
for bl in('zwykla','skosna'): print(bl,[(v,h,round(noise(v,b['S'],.0033*b['S'],.15,78,h=h,blades=bl)[0]),round(noise(v,b['S'],.0033*b['S'],.15,78,h=h,blades=bl)[1])) for v,h in((5,100),(10,100),(15,100),(20,100),(20,50),(20,200))])
c=dict(D=8,Lc=57,t=.026,steel='A',nr=2,rows=1,Pth=70,rt='lekki',mt='lekka',sonar=100,batt=60,air=15,npart=5)
b=boat(**c)
print('5 lekka',[(v,noise(v,b['S'],.0033*b['S'],.15,70,'lekki','lekka',blades='skosna')[:2]) for v in (5,8.6)])
print('odrzut',15*38/(2*6532),'m/s'); print('BG',degrees(atan(7.6*20/(6532*.64))))
# rakieta z wywazeniem: lżejszy ladunek
for p in (300,500,700,1000): print(p,round(rocket(1.4,[('stale1',4.1,55),('stale1',1.8,60)],p)['R']))
print('jedno- i dwustopniowa ta sama dlugosc',rocket(1.4,[('stale1',5.9+.7,60)],500)['R'],R8['R'])
print('grubosc na 200 m prob:',[(s,D,round(200*1.5*1025*9.81*D/(2*sg*1e6)*1000,1)) for s,sg in(('A',340),('B',550),('C',690),('Ti',800)) for D in (8,10,12.8)])
print('ped tonacy 7.6t*4', sqrt(30.4*9.81/(.5*1.025*.85*112*10)))
print('makieta 15 m R3:'); r=rocket(1.3,[('stale1',5.6,55)],700)
for dp in (.15e6,.2e6,.3e6,.4e6,.6e6):e=eject(r['m'],1.3,r['L'],15,dp=dp);print(dp,{k:round(x,1) for k,x in e.items()})
