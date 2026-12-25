"""Turn generated drawings into cut-paper stickers: find the subject, ink it onto cream paper, cut a faceted paper edge around it.
usage: cut.py srcdir outdir id[,id...] | all"""
import sys,os,glob,numpy as np,onnxruntime as ort
from PIL import Image,ImageDraw,ImageFilter
from scipy import ndimage as nd
from skimage import measure
src,out,ids=sys.argv[1:4];os.makedirs(out,exist_ok=True)
so=ort.SessionOptions();so.intra_op_num_threads=2;so.log_severity_level=3
net=ort.InferenceSession(os.path.dirname(os.path.abspath(__file__))+'/model/isnet.onnx',so,providers=['CPUExecutionProvider'])
def matte(im):
    a=np.asarray(im.convert('RGB').resize((1024,1024),Image.LANCZOS),np.float32);a=a/max(a.max(),1e-6)-.5
    m=net.run(None,{net.get_inputs()[0].name:a.transpose(2,0,1)[None].astype(np.float32)})[0][0,0];m=(m-m.min())/(m.max()-m.min()+1e-6)
    return np.asarray(Image.fromarray((m*255).astype(np.uint8)).resize(im.size,Image.LANCZOS),np.float32)/255
def biggest(b,keep=.04):
    l,n=nd.label(b);s=nd.sum(b,l,range(1,n+1)) if n else [];return np.isin(l,[i+1 for i,v in enumerate(s) if v>max(s)*keep]) if n else b
def sticker(im,edge=.028):
    g=np.asarray(im.convert('L'),np.float32)/255;m=biggest(matte(im)>.45);m=nd.binary_fill_holes(m)
    w=max(im.size);r=int(w*edge)
    d=nd.distance_transform_edt(~m)<r;d=nd.binary_closing(np.pad(d,r*3),iterations=r)[r*3:-r*3,r*3:-r*3];d=nd.binary_fill_holes(biggest(d,.2))
    pad=30;D=np.pad(d,pad)
    c=max(measure.find_contours(D.astype(float),.5),key=len);p=measure.approximate_polygon(c,tolerance=w*.0075)  # straight scissor cuts
    S=Image.new('L',(D.shape[1]*2,D.shape[0]*2),0);ImageDraw.Draw(S).polygon([(x*2,y*2) for y,x in p],fill=255);S=S.resize((D.shape[1],D.shape[0]),Image.LANCZOS)
    white=np.percentile(g[m],92) if m.any() else 1;ink=np.clip((g/max(white,.5)-.17)/.70,0,1)**1.05
    soft=nd.gaussian_filter(m.astype(np.float32),1.2);ink=1-(1-ink)*np.clip(soft*1.15,0,1);ink=np.pad(ink,pad,constant_values=1)
    paper=np.array([247,240,227.]);black=np.array([27,24,26.]);rgb=black+(paper-black)*ink[...,None]
    a=np.asarray(S);o=Image.fromarray(np.dstack([rgb,a]).astype(np.uint8),'RGBA');return o.crop(o.getbbox() if a.any() else None)
def colour(im):                                   # keep the photo's colour, one piece at a time
    m=matte(im);l,k=nd.label(m>.5);o=[]
    for i in sorted(range(1,k+1),key=lambda i:-(l==i).sum())[:4]:
        b=nd.binary_dilation(l==i,iterations=3)
        if b.sum()<4000: continue
        a=np.dstack([np.asarray(im.convert('RGB')),(np.clip(m*1.3-.15,0,1)*b*255).astype(np.uint8)]);o.append(bbox(Image.fromarray(a,'RGBA')))
    return o
def bbox(o):
    a=np.asarray(o)[...,3]>8;y,x=np.where(a);return o.crop((x.min(),y.min(),x.max()+1,y.max()+1))
for f in sorted(glob.glob(src+'/*.png')):
    k=os.path.basename(f)[:-4]
    if ids!='all' and k.rsplit('-',1)[0] not in ids.split(',') and k not in ids.split(','): continue
    im=Image.open(f)
    if k.startswith('mleaf'):
        for i,o in enumerate(colour(im)):o.save(f'{out}/{k}_{i}.png');print(k,i,o.size)
        continue
    o=bbox(sticker(im));o.save(f'{out}/{k}.png');print(k,o.size,flush=True)
