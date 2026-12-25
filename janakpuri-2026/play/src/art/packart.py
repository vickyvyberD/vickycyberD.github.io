"""Pack textures and cut-outs for the page. usage: packart.py rawdir cutdir outdir"""
import sys,json,base64,io,os,numpy as np
from PIL import Image,ImageFilter,ImageEnhance
raw,cut,out=sys.argv[1:4];os.makedirs(out,exist_ok=True)
pick=json.load(open('pick.json'))
def seam(a,o):                                   # make the left and right edges meet along the least visible path
    h,w=a.shape[:2];L=a[:,:o].astype(float);R=a[:,w-o:].astype(float);e=((L-R)**2).sum(2);c=e.copy()
    for y in range(1,h):
        p=c[y-1];c[y]+=np.minimum(np.minimum(np.r_[1e18,p[:-1]],p),np.r_[p[1:],1e18])
    s=np.zeros(h,int);s[-1]=c[-1].argmin()
    for y in range(h-2,-1,-1):
        x=s[y+1];lo=max(0,x-1);s[y]=lo+c[y,lo:x+2].argmin()
    m=np.clip((np.arange(o)[None]-s[:,None])/6+.5,0,1)[...,None];r=a[:,:w-o].astype(float).copy();r[:,:o]=R*(1-m)+L*m;return r
def tile(im,o=230):
    a=seam(np.asarray(im.convert('RGB')),o);a=seam(a.transpose(1,0,2),o).transpose(1,0,2);return Image.fromarray(np.clip(a,0,255).astype(np.uint8))
def withered(im):
    a=np.asarray(im.convert('RGB')).astype(float)/255;l=a@[.35,.5,.15];l=l[...,None];t=l*np.array([1.18,.93,.70])+np.array([.045,.03,.02]);a=t*.8+a*.2;return Image.fromarray((np.clip(a**.92,0,1)*255).astype(np.uint8))
R=lambda k:Image.open(f'{raw}/{k}.png').convert('RGB')
fr=np.asarray(R(pick['fresh'])).astype(float);fr=Image.fromarray(np.clip(fr*[1.05,1.24,1.0]+[3,0,0],0,255).astype(np.uint8));dr=withered(R(pick['dry']))
art={}
def b64(im,q,**k):
    b=io.BytesIO();im.save(b,'WEBP',quality=q,method=6,**k);return 'data:image/webp;base64,'+base64.b64encode(b.getvalue()).decode(),len(b.getvalue())
size={}
def tone(im,flat,mul):                            # calm a texture: pull it towards its own average, then tint it
    a=np.asarray(im).astype(float);w=np.asarray(im.filter(ImageFilter.GaussianBlur(60))).astype(float);m=a.mean((0,1));a=(a-w)*flat+m;return Image.fromarray(np.clip(a*mul,0,255).astype(np.uint8))
for k,im,s,q in[('fresh',tone(tile(R(pick['ground'])),.8,[1.16,1.05,1.0]),560,60),('dry',tone(tile(R(pick['earth'])),.9,[.60,.55,.52]),480,58),('leaf',tone(tile(R(pick['leaf'])),1,[1.12,1.12,.95]),420,60),('dark',ImageEnhance.Brightness(R(pick['dark']).filter(ImageFilter.GaussianBlur(14))).enhance(.62),320,60)]:
    im=im.resize((s,s),Image.LANCZOS);im.save(f'{out}/{k}.png');art[k],size[k]=b64(im,q)
S=[]
def head(im,c,k,z=104):                          # one flower, cut round with an uneven petal edge
    x,y,r=c;b=im.crop((x-r-6,y-r-6,x+r+6,y+r+6)).resize((z*2,z*2),Image.LANCZOS);yy,xx=np.mgrid[:z*2,:z*2]-z+.5;a=np.arctan2(yy,xx);d=np.hypot(xx,yy)/(z*r/(r+6));h=sum(map(ord,k))%7
    e=1+.025*np.sin(a*13+h)+.018*np.sin(a*21+2*h)+.02*np.sin(a*5+h);m=np.clip((e-d)*26,0,1);b=b.convert('RGBA');b.putalpha(Image.fromarray((m*255).astype(np.uint8)));return b.resize((z,z),Image.LANCZOS)
for i,c in enumerate(pick['heads']):S.append((f'f_{i}',head(fr,c,f'f{i}')))
for i,c in enumerate(pick['deadheads']):S.append((f'd_{i}',head(dr,c,f'd{i}')))
for k,(f,h) in pick['stickers'].items():
    im=Image.open(f'{cut}/{f}.png').convert('RGBA');q=h/im.height;S.append((k,im.resize((round(im.width*q),h),Image.LANCZOS)))
W=1180;x=y=row=0;P=[]
for k,im in sorted(S,key=lambda s:-s[1].height):
    if x+im.width+4>W:x=0;y+=row+4;row=0
    P.append((k,x,y,im));x+=im.width+4;row=max(row,im.height)
A=Image.new('RGBA',(W,y+row),(247,240,227,0))
for k,X,Y,im in P:A.paste(im,(X,Y))
A.save(f'{out}/atlas.png');art['atlas'],size['atlas']=b64(A,pick.get('q',74),alpha_quality=70);art['map']=[[k,X,Y,im.width,im.height] for k,X,Y,im in P]
json.dump(art,open(f'{out}/art.json','w'));print(A.size,size,'total',sum(size.values()))
