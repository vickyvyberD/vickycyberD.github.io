"""Hand finishing: clinic cross, blank bus sign, and a storm drain drawn from scratch in the same pen."""
import numpy as np
from PIL import Image,ImageDraw,ImageFilter
INK=(27,24,26,255);PAPER=(247,240,227,255)
b=Image.open('cut/bus-1.png');W,H=b.size;d=ImageDraw.Draw(b);q=W/278
d.polygon([(x*q,y*q) for x,y in[(33,20),(108,16),(131,20),(131,34),(108,31),(35,35)]],fill=(34,31,33,255));b.save('cut/bus-x.png')
c=Image.open('cut/clinic-3.png');W,H=c.size;d=ImageDraw.Draw(c);x,y,r=W*.765,H*.36,W*.105
d.ellipse((x-r*1.1,y-r*1.1,x+r*1.1,y+r*1.1),fill=PAPER,outline=INK,width=7);t=r*.3;d.rectangle((x-t,y-r*.75,x+t,y+r*.75),fill=(176,28,102,255));d.rectangle((x-r*.75,y-t,x+r*.75,y+t),fill=(176,28,102,255));c.save('cut/clinic-x.png')
R=np.random.default_rng(4);S=2;W,H=760*S,700*S;im=Image.new('RGBA',(W,H),PAPER[:3]+(0,));d=ImageDraw.Draw(im)
P=lambda l:[(x*S,y*S) for x,y in l]
def wob(p,n=14,a=1.5):
    o=[]
    for(x0,y0),(x1,y1)in zip(p,p[1:]):
        for i in range(n):t=i/n;o.append((x0+(x1-x0)*t+R.normal(0,a),y0+(y1-y0)*t+R.normal(0,a)))
    return o+[p[-1]]
def pen(p,w=5,a=1.2,c=INK):d.line(P(wob(p,a=a)),fill=c,width=int(w*S),joint='curve')
d.polygon(P([(18,96),(120,58),(330,18),(470,22),(640,60),(742,104),(748,330),(738,470),(700,520),(662,640),(540,682),(300,688),(140,650),(82,540),(20,470),(10,300)]),fill=PAPER)
wall=[(48,120),(712,120),(712,455),(48,455)];d.polygon(P(wall),fill=(214,206,194,255))
for r in range(9):                                      # bricks
    y=120+r*37.5;pen([(48,y),(712,y)],3)
    for k in range(10):
        x=48+k*74+(37 if r%2 else 0)
        if x<712:pen([(x,y),(x,y+37)],3)
        if R.random()<.5 and x<640:
            for h in range(6):pen([(x+8+h*9,y+32),(x+20+h*9,y+8)],1.4,.6)
pen(wall+[wall[0]],7)
d.rectangle(P([(34,96),(726,132)])[0]+P([(34,96),(726,132)])[1],fill=PAPER);pen([(34,96),(726,96),(726,132),(34,132),(34,96)],7)
cx,cy=380,330;arc=lambda r,a0=180,a1=360,n=40:[(cx+r*np.cos(np.radians(a0+(a1-a0)*i/n)),cy+r*np.sin(np.radians(a0+(a1-a0)*i/n))) for i in range(n+1)]
d.polygon(P([(cx-196,470)]+arc(196)+[(cx+196,470)]),fill=PAPER);pen([(cx-196,462)]+arc(196)+[(cx+196,462)],7,.6)
for i in range(12):
    a=np.radians(180+i*180/11);pen([(cx+148*np.cos(a),cy+148*np.sin(a)),(cx+196*np.cos(a),cy+196*np.sin(a))],4,.6)
d.polygon(P([(cx-148,470)]+arc(148)+[(cx+148,470)]),fill=INK)
fall=[(cx-140,420),(cx+140,420),(cx+186,520),(cx+262,610),(cx+120,656),(cx-150,658),(cx-268,606),(cx-186,520)];d.polygon(P(wob(fall,8,4)),fill=(250,247,240,255));pen(fall+[fall[0]],7,3)
for i in range(17):
    u=-1+i/8;x0=cx+u*128;x1=cx+u*(196+R.random()*40);y1=575+R.random()*50-abs(u)*22;m=(x0+x1)/2-u*26
    p=[((1-t)**2*x0+2*t*(1-t)*m+t*t*x1,(1-t)**2*(432+R.random()*20)+2*t*(1-t)*500+t*t*y1) for t in np.linspace(0,1,9)];pen(p,2.2+R.random()*3,.8)
for x,y,w in[(250,628,60),(400,640,80),(520,606,50),(330,602,44)]:pen([(x,y),(x+w*.3,y-7),(x+w*.6,y+3),(x+w,y-4)],4,.6)
im=im.resize((W//S,H//S),Image.LANCZOS);im.crop(im.getbbox()).save('cut/drain-x.png')
