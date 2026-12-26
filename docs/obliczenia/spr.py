from math import *
from zlecenia import noise,S
from okret import boat
from wyrzut import eject
from rakieta import rocket
from salwa import run
b=boat(**dict(S,D=8.5,Lc=66,t=.028,nr=2,rows=1,Pth=70,rt='zwykly',mt='zwykla',sonar=100))
print('5 zwykla 8.6',noise(8.6,b['S'],.0033*b['S'],.15,70,blades='skosna'))
print('masa rury',.3*pi, 'zeza wys', .45/2)
print('27:',[round(8*exp(-90/365/t)) for t in(.5,5,12)])
xs=[-.555+(3.5-(i//2))*3.47 for i in range(16)];dzi=list(range(16))
for g,c,d in((30,.8,7.6),(36,.8,7.6),(15,.3,7.6),(30,.8,-2.3),(36,.3,7.6)):print(g,c,d,run(dzi,xs,d,570,M=6532,L=112,BG=.64,gap=g,comp=c,trimrate=6))
# zlecenie 6: suche i zalane, 8 rur, co 40 s
xs=[-.5+(1.5-(i//2))*3.47 for i in range(8)]
for d in(7.2,-2.4):
  for c in(.2,.3,.5):print('6',d,c,run(list(range(8)),xs,d,14.2*35.3,M=4763,L=100,D=9,BG=.5,gap=45,comp=c,trimrate=4))
# 9: szasowanie 100 t z 20 m; 3 -> dziobem?
r=rocket(1.37,[('stale1',5.6,55)],700)
print('4 u',[(u,round(eject(r['m'],1.37,r['L'],25,dp=.7e6,u=u,H=2.5,TW=r['TW'])['thmax'],1)) for u in(.5,1,2,3)], 'gaz bar m3',10.5*pi*1.67**2/4*8.66)
for o,h,R,dp,lim in(('8',30,0,0,0),):pass
print('GW podwodna',1.025*(5910+6118/1.025-5910+784))
