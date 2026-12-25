/* The board: real marigolds in a blue tray, with everything drawn cut out of paper and stood in the flowers.
   Still things are painted once into `base`, a little larger than the view, and slid about until the camera leaves it. */
async function board(){
const TAU=Math.PI*2,SZ=300,R=SZ/Math.sqrt(3),SQ=.74,n=T.length,INK='#1b181a',PAPER='#f7f0e3';
const rnd=s=>()=>{s|=0;s=s+0x6D2B79F5|0;let t=Math.imul(s^s>>>15,1|s);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296};
/* ---- map ---- */
const raw=Uint8Array.from(atob(CITY),c=>c.charCodeAt(0));let at=0;
const u=()=>{let v=0,k=0,c;do{c=raw[at++];v|=(c&127)<<k;k+=7}while(c>127);return v>>>0},z=()=>{const v=u();return(v>>>1)^-(v&1)};
const list=(o,tag)=>{const a=[o[0],o[1]],l=[];for(let i=u();i--;){const g=tag?u():0,p=[];for(let j=u();j--;){a[0]+=z();a[1]+=z();p.push([a[0],a[1]])}if(tag){a[0]=p[0][0];a[1]=p[0][1]}p.tag=g;l.push(p)}return l};
const xs=[],ys=[],B=[],K=[],W0=[];{const c=u(),o=[0,0];for(let i=0;i<c;i++){o[0]+=z();o[1]+=z();xs.push(SZ*(T[i].q+T[i].r/2));ys.push(1.5*R*T[i].r);for(const s of list(o,true)){s.t=i;B.push(s)}for(const s of list(o,false)){s.t=i;K.push(s)}for(const s of list(o,true)){s.t=i;W0.push(s)}}}
const METRO=list([0,0],true);window.MAP={B,K,W0,METRO};
const cell=new Map(T.map(t=>[t.q+','+t.r,t.i]));
const tileAt=(x,y)=>{const r=y/(1.5*R),q=x/SZ-r/2;let a=Math.round(q),b=Math.round(r);const c=Math.round(-q-r),da=Math.abs(a-q),db=Math.abs(b-r),dc=Math.abs(c+q+r);if(da>db&&da>dc)a=-b-c;else if(db>dc)b=-a-c;const i=cell.get(a+','+b);return i===undefined?-1:i};
const near2=(x,y,l)=>{let d=1e9;for(const p of l)for(let i=1;i<p.length;i++){const[a,b]=p[i-1],[c,e]=p[i],X=c-a,Y=e-b,t=clamp(((x-a)*X+(y-b)*Y)/(X*X+Y*Y||1));d=Math.min(d,Math.hypot(x-a-X*t,y-b-Y*t))}return d};
/* a block is every touching tile with the same name; neighbours never share a shade */
const REG=[],regOf=T.map(()=>-1);for(const t of T)if(regOf[t.i]<0){const l=[t.i],id=REG.length;regOf[t.i]=id;for(let j=0;j<l.length;j++)for(const q of T[l[j]].near)if(regOf[q]<0&&T[q].name===t.name){regOf[q]=id;l.push(q)}const x=l.reduce((a,i)=>a+xs[i],0)/l.length,y=l.reduce((a,i)=>a+ys[i],0)/l.length;REG.push({l,name:t.name.replace(/ Block$/,'').replace(/^Janakpuri /,''),at:l.reduce((a,b)=>Math.hypot(xs[a]-x,ys[a]-y)<=Math.hypot(xs[b]-x,ys[b]-y)?a:b)})}
REG.forEach((r,i)=>{const used=new Set(r.l.flatMap(a=>T[a].near.map(b=>regOf[b])).filter(b=>b<i).map(b=>REG[b].c));r.c=[0,1,2,3,4].find(c=>!used.has(c))});
const EDGES=[[],[]];for(const t of T)for(const j of t.near)if(j>t.i){const a=Math.atan2(ys[j]-ys[t.i],xs[j]-xs[t.i]),v=[-1,1].map(e=>[xs[t.i]+Math.cos(a+e*TAU/12)*R,ys[t.i]+Math.sin(a+e*TAU/12)*R]);v.t=t.i;EDGES[regOf[j]===regOf[t.i]?0:1].push(v)}
const inside=(x,y,p)=>{let r=false;for(let i=0,j=p.length-1;i<p.length;j=i++)if(p[i][1]>y!==p[j][1]>y&&x<(p[j][0]-p[i][0])*(y-p[i][1])/(p[j][1]-p[i][1])+p[i][0])r=!r;return r};
const box=p=>{let a=1e9,b=1e9,c=-1e9,d=-1e9;for(const[x,y]of p){a=Math.min(a,x);b=Math.min(b,y);c=Math.max(c,x);d=Math.max(d,y)}return[a,b,c,d]};
const BIG=W0.filter(r=>r.tag<3),MAINS=T.map((_,i)=>BIG.filter(r=>r.t===i||T[i].near.includes(r.t))),PK=T.map((_,i)=>K.filter(p=>p.t===i)),RAIL=METRO.filter(m=>m.length>1);
const road=(x,y,i)=>near2(x,y,MAINS[i]),park=(x,y,i)=>PK[i].some(p=>inside(x,y,p));
/* ---- pictures ---- */
const load=s=>new Promise((ok,no)=>{const i=new Image();i.onload=()=>ok(i);i.onerror=no;i.src=s});
const[atlas,fresh,dry,leaf,back]=await Promise.all([ART.atlas,ART.fresh,ART.dry,ART.leaf,ART.dark].map(load));
const cv=(w,h)=>{const c=document.createElement('canvas');c.width=Math.max(1,Math.ceil(w));c.height=Math.max(1,Math.ceil(h));return c};
/* Each sticker gets its shadow baked in, at full, half and quarter size, so small ones stay crisp */
const SP={};for(const[k,x,y,w,h]of ART.map){const flat=k[0]==='f'||k[0]==='l'&&k[1]==='f',pad=flat?.16:.12,lv=[];let src=null;
 for(let q=1;q>=.25;q/=2){const c=cv(w*(1+2*pad)*q,h*(1+2*pad)*q),g=c.getContext('2d');g.imageSmoothingQuality='high';
  if(q===1){g.shadowColor=flat?'rgba(20,6,0,.7)':'rgba(12,6,4,.62)';g.shadowBlur=w*(flat?.12:.045);g.shadowOffsetX=w*(flat?.03:.03);g.shadowOffsetY=w*(flat?.07:.035);g.drawImage(atlas,x,y,w,h,w*pad,h*pad,w,h)}else g.drawImage(src,0,0,c.width,c.height);src=c;lv.push(c)}
 SP[k]={w,h,pad,lv}}
/* x,y is where the sticker stands; h is its height on screen in device pixels */
function stamp(g,k,x,y,h,flip=0,rot=0,foot=.03){const s=SP[k];if(!s)return;const w=h*s.w/s.h,q=h/s.h,c=s.lv[q>.62?0:q>.3?1:2],W=w*(1+2*s.pad),H=h*(1+2*s.pad);
 if(!flip&&!rot){g.drawImage(c,x-W/2,y-H+h*(s.pad+foot),W,H);return}g.save();g.translate(x,y);if(rot)g.rotate(rot);if(flip)g.scale(-1,1);g.drawImage(c,-W/2,-H+h*(s.pad+foot),W,H);g.restore()}
const names=p=>ART.map.map(a=>a[0]).filter(k=>k.startsWith(p));const any=(l,v)=>l[Math.min(l.length-1,v*l.length|0)],FF=names('f'),FD=names('d_'),LF=names('lf');
for(const c of document.querySelectorAll('[data-art]')){const k=['bus','tree1','drain','clinic'][c.dataset.art],s=SP[k],g=c.getContext('2d'),q=Math.min(c.width/s.w,c.height/s.h)*.97;g.imageSmoothingQuality='high';stamp(g,k,c.width/2,c.height/2+s.h*q/2,s.h*q,0,0,0)}
/* ---- what stands where ---- */
/* Real buildings first, then plain houses for lanes OpenStreetMap leaves bare, then trees. Each knows how far it is from
   everything placed before it, so zooming out thins them evenly instead of shrinking them to dust. */
const STAND=[];{const r=rnd(7),cand=[];
 for(const b of B){const o=box(b),x=(o[0]+o[2])/2,y=(o[1]+o[3])/2,a=(o[2]-o[0])*(o[3]-o[1]);cand.push({x,y,t:b.t,w:1+Math.min(1,a/2600),k:a>1500?'house3':a>700?['house3','house1'][r()*2|0]:['house1','house2','house2','house4'][r()*4|0],s:a>1500?1.12:.86+r()*.22})}
 const by=T.map((_,i)=>cand.filter(c=>c.t===i||T[i].near.includes(c.t)));
 for(const l of W0)if(l.tag===3||l.tag===2)for(let i=1;i<l.length;i++){const[a,b]=l[i-1],[c,d]=l[i],L=Math.hypot(c-a,d-b);for(let s=20;s<L;s+=46)for(const e of[-1,1]){const x=a+(c-a)*s/L-(d-b)/L*24*e,y=b+(d-b)*s/L+(c-a)/L*24*e,t=tileAt(x,y);if(t>=0&&!by[t].some(q=>Math.hypot(q.x-x,q.y-y)<50))cand.push({x,y,t,w:.8,k:['house1','house2','house4'][r()*3|0],s:.8+r()*.2})}}
 for(const p of K){const o=box(p);for(let x=o[0]+14;x<o[2];x+=40)for(let y=o[1]+14;y<o[3];y+=40){const X=x+r()*20,Y=y+r()*20;if(inside(X,Y,p))cand.push({x:X,y:Y,t:p.t,w:1.15,k:['tree1','tree1','tree3','tree2'][r()*4|0],s:.8+r()*.35,g:1})}}
 for(let i=0;i<n;i++)for(let j=0;j<4;j++){const a=r()*TAU,d=r()*130;cand.push({x:xs[i]+Math.cos(a)*d,y:ys[i]+Math.sin(a)*d,t:i,w:.72,k:['tree1','tree2'][r()*2|0],s:.7+r()*.25,g:1})}
 const ok=cand.filter(c=>{c.t=tileAt(c.x,c.y);if(c.t<0)return false;const X=c.x-xs[c.t],Y=c.y-ys[c.t];return Math.max(Math.abs(X),Math.abs(X/2+Y*.866),Math.abs(X/2-Y*.866))<132&&road(c.x,c.y,c.t)>24&&near2(c.x,c.y,RAIL)>26&&(c.g||!park(c.x,c.y,c.t))});
 for(const t of T)for(const[k,,X,Y]of t.places){const s={metro:'metro',market:'market',hospital:'clinic'}[k];if(s&&!STAND.some(q=>q.t===t.i&&q.k===s)){const L=Math.hypot(X/10-xs[t.i],Y/10-ys[t.i]),q=Math.min(1,95/(L||1));STAND.push({x:xs[t.i]+(X/10-xs[t.i])*q,y:ys[t.i]+(Y/10-ys[t.i])*q,t:t.i,k:s,s:s==='metro'?.62:.8,sp:1e9,mark:1})}}
 /* a few residents, always asleep */
 for(const[i,k]of[[33,'cat'],[41,'cow'],[12,'dog'],[55,'cow'],[24,'dog'],[63,'dog'],[70,'cat'],[47,'pigeon'],[6,'cow']])if(T[i]){let bx=xs[i],by2=ys[i],bd=0;for(let j=0;j<40;j++){const a=r()*TAU,d=r()*95,x=xs[i]+Math.cos(a)*d,y=ys[i]+Math.sin(a)*d,q=Math.min(60,road(x,y,i));if(q>bd){bd=q;bx=x;by2=y}}STAND.push({x:bx,y:by2,t:i,k,s:{cow:.86,dog:.62,cat:1.12,pigeon:.5}[k],sp:1e9,pet:1})}
 for(const c of ok){c.d=1e9;for(const s of STAND)c.d=Math.min(c.d,Math.hypot(c.x-s.x,c.y-s.y)*(s.pet?.7:.8))}
 while(ok.length){let b=0,v=-1;for(let i=0;i<ok.length;i++){const q=ok[i].d*ok[i].w;if(q>v){v=q;b=i}}const c=ok[b];if(v<60)break;ok[b]=ok[ok.length-1];ok.pop();c.sp=c.d;STAND.push(c);for(const o of ok){const d=Math.hypot(c.x-o.x,c.y-o.y);if(d<o.d)o.d=d}}
}
for(const s of STAND){const r=rnd(s.x*31+s.y*7|0);s.f=r()<.5&&!s.mark?1:0;s.feet=[0,1,2].map(i=>[(i-1)*.34+r()*.16-.08,r()*.05,r(),r()])}
/* ---- camera ---- */
const gl=$('#gl'),cx=gl.getContext('2d',{alpha:false}),rad=$('#radar'),rx=rad.getContext('2d'),stage=$('#stage'),base=cv(1,1),bx=base.getContext('2d');
const A=T.map(()=>({v:1,to:1,y:0,vy:0,delay:0})),C={x:0,y:0,m:1,ca:1,sa:0};let D=1,W=1,H=1,all=null,goal=null,saved=null,last=0,t0=0,radarAt=[0,0],radarM=50;
const uv=(x,y)=>[x*C.ca+y*C.sa,-x*C.sa+y*C.ca],xy=(a,b)=>[a*C.ca-b*C.sa,a*C.sa+b*C.ca];
const TOP=()=>stage.clientWidth>1080?84:158,LOW=()=>26;
function whole(){let best;for(const a of W<H?[-1.75,-1.5,-1.25,-.75,.75,1.25,1.5,1.75]:[-.75,-.5,.35,.6,.8]){const c=Math.cos(a),s=Math.sin(a);let b=[1e9,1e9,-1e9,-1e9];xs.forEach((x,i)=>{const p=x*c+ys[i]*s,q=-x*s+ys[i]*c;b=[Math.min(b[0],p-190),Math.min(b[1],q-190),Math.max(b[2],p+190),Math.max(b[3],q+190)]});
  const m=Math.max((b[2]-b[0])/(W-16),(b[3]-b[1])*SQ/(H-TOP()-LOW()));if(!best||m<best.m)best={m,a,b}}
 C.ca=Math.cos(best.a);C.sa=Math.sin(best.a);const mx=(best.b[0]+best.b[2])/2,my=(best.b[1]+best.b[3])/2;radarAt=xy(mx,my);radarM=Math.max((best.b[2]-best.b[0])/114,(best.b[3]-best.b[1])*SQ/66);const[x,y]=xy(mx,my+(TOP()-LOW())/2*best.m/SQ);all={x,y,m:best.m}}
const MINM=.5,near=()=>Math.min(all.m,SZ/clamp(W/3.9,184,350)),clampC=()=>{C.x=clamp(C.x,Math.min(...xs),Math.max(...xs));C.y=clamp(C.y,Math.min(...ys),Math.max(...ys));C.m=clamp(C.m,MINM,all.m)};
new ResizeObserver(()=>{const w=stage.clientWidth,h=stage.clientHeight;if(!w||!h)return;const first=!all;D=Math.min(devicePixelRatio||1,2);W=w;H=h;gl.width=W*D;gl.height=H*D;rad.width=rad.clientWidth*D||240;rad.height=rad.clientHeight*D||144;view.key='';radKey='';
 const was=all&&C.m>=all.m*.99;whole();if(first){const h2=T[33];const s=STAND.find(q=>q.pet);C.x=(xs[h2.i]+s.x)/2;C.y=(ys[h2.i]+s.y)/2+30*C.ca;C.m=near()}else if(was)Object.assign(C,all);clampC();drawYear();frame(0,true)}).observe(stage);
const to=(x,y)=>{const[a,b]=uv(x,y),[c,d]=uv(C.x,C.y);return[(a-c)/C.m+W/2,H/2-(b-d)*SQ/C.m]};
const from=(px,py)=>{const[a,b]=uv(C.x,C.y);return xy(a+(px-W/2)*C.m,b-(py-H/2)*C.m/SQ)};
const pick=e=>{const b=gl.getBoundingClientRect(),[x,y]=from(e.clientX-b.left,e.clientY-b.top);return tileAt(x,y)};
function zoomBy(k,px=W/2,py=H/2){goal=null;const[x,y]=from(px,py);C.m=clamp(C.m*k,MINM,all.m);const[a,b]=from(px,py);C.x+=x-a;C.y+=y-b;clampC();mark();wake()}
const travel=g=>{goal={...g,k:0,a:{...C}};if(calm){Object.assign(C,g);goal=null}mark();wake()};
const mark=()=>{const w=(goal||C).m>=all.m*.99;$('#all').setAttribute('aria-pressed',w);stage.classList.toggle('all',w)};
$('#zin').onclick=()=>zoomBy(.7);$('#zout').onclick=()=>zoomBy(1.43);$('#all').onclick=()=>C.m<all.m*.99?travel(all):travel({x:C.x,y:C.y,m:near()});
/* one finger or the mouse drags, two fingers zoom */
const pts=new Map();let down=null;
gl.addEventListener('pointerdown',e=>{goal=null;pts.set(e.pointerId,[e.clientX,e.clientY]);gl.setPointerCapture(e.pointerId);down=pts.size===1&&e.button===0?[e.clientX,e.clientY,false]:null});
gl.addEventListener('pointermove',e=>{const p=pts.get(e.pointerId);if(p){const b=gl.getBoundingClientRect();if(pts.size===2){const o=[...pts].find(([i])=>i!==e.pointerId)[1],d0=Math.hypot(p[0]-o[0],p[1]-o[1]),d1=Math.hypot(e.clientX-o[0],e.clientY-o[1]);if(d1>10)zoomBy(d0/d1,(e.clientX+o[0])/2-b.left,(e.clientY+o[1])/2-b.top)}
   else if(!down||down[2]||Math.hypot(e.clientX-down[0],e.clientY-down[1])>7){if(down&&!down[2]){down[2]=true;p[0]=down[0];p[1]=down[1]}const[a,b2]=uv(C.x,C.y),[x,y]=xy(a-(e.clientX-p[0])*C.m,b2+(e.clientY-p[1])*C.m/SQ);C.x=x;C.y=y;clampC();wake()}else return;
   p[0]=e.clientX;p[1]=e.clientY}
  if(e.pointerType==='touch'||p)return;const i=pick(e);if(i!==hover){hover=i;wake()}});
const lift=e=>{pts.delete(e.pointerId);const d=down;down=null;if(e.type==='pointerup'&&d&&!d[2])tap(pick(e),e.pointerType==='touch')};
gl.addEventListener('pointerup',lift);gl.addEventListener('pointercancel',lift);gl.addEventListener('pointerleave',()=>{hover=-1;wake()});gl.addEventListener('contextmenu',e=>e.preventDefault());
gl.addEventListener('wheel',e=>{e.preventDefault();const b=gl.getBoundingClientRect();zoomBy(Math.exp(clamp(e.deltaY,-120,120)*.0022),e.clientX-b.left,e.clientY-b.top)},{passive:false});
let rd=false;const jump=e=>{const b=rad.getBoundingClientRect(),[a,c]=uv(...radarAt),[x,y]=xy(a+((e.clientX-b.left)/b.width-.5)*120*radarM,c-((e.clientY-b.top)/b.height-.5)*72*radarM/SQ);if(C.m>=all.m*.99)C.m=near();goal=null;C.x=x;C.y=y;clampC();mark();wake()};
rad.addEventListener('pointerdown',e=>{rd=true;rad.setPointerCapture(e.pointerId);jump(e)});rad.addEventListener('pointermove',e=>rd&&jump(e));for(const k of['pointerup','pointercancel'])rad.addEventListener(k,()=>rd=false);
/* ---- still layer ---- */
const HUE={bus:'#8a6a58',trees:'#d9640f',drain:'#2673bd',clinic:'#b01c66'},HERO={bus:['bus',.62],trees:['tree1',.86],drain:['drain',.66],clinic:['clinic',.74]};
const EDGE=130,TAGM=2.3,view={key:''};let order=[],lens=T.map(()=>0),state='';
const small=m=>Math.pow(clamp(330*m/SZ,1,8),.52);                  // how much stickers grow against the map as it shrinks
const HGT=100;                                                        // a house, in metres on the board: far taller than life
function still(){const k=D/C.m,E=EDGE*D;base.width=gl.width+2*E;base.height=gl.height+2*E;const g=bx,f=small(C.m);view.t=performance.now();view.x=C.x;view.y=C.y;view.m=C.m;g.imageSmoothingQuality=C.m<1.6?'high':'medium';
 const[cu,cv2]=uv(C.x,C.y),ox=base.width/2,oy=base.height/2,P=(x,y)=>{const a=x*C.ca+y*C.sa,b=-x*C.sa+y*C.ca;return[(a-cu)*k+ox,oy-(b-cv2)*SQ*k]};view.P=P;
 const seen=T.filter(t=>{const p=P(xs[t.i],ys[t.i]),r=200*k;return p[0]>-r&&p[0]<base.width+r&&p[1]>-r&&p[1]<base.height+r*1.6}).map(t=>t.i),on=new Set(seen);
 const hex=(i,s=1,dy=0)=>{const g=hex.g;for(let j=0;j<6;j++){const a=TAU*(j+.5)/6,p=P(xs[i]+Math.cos(a)*R*s,ys[i]+Math.sin(a)*R*s);j?g.lineTo(p[0],p[1]+dy):g.moveTo(p[0],p[1]+dy)}g.closePath()};hex.g=g;view.hex=(i,s)=>{hex.g=cx;hex(i,s);hex.g=g};
 const union=(s,dy)=>{for(const i of seen){g.beginPath();hex(i,s,dy);g.fill()}},line=(p,dx=0,dy=0)=>{p.forEach((q,i)=>{const[a,b]=P(q[0],q[1]);i?g.lineTo(a+dx,b+dy):g.moveTo(a+dx,b+dy)})};
 const deep=Math.max(7*D,30*k*Math.sqrt(f));
 g.fillStyle='#0c1127';union(1.13,deep*1.25);g.fillStyle='#1c2853';union(1.12,deep);g.fillStyle='#253568';union(1.12,deep*.55);g.fillStyle='#5b70b4';union(1.125,-1.5*D);g.fillStyle='#31447f';union(1.11,1.5*D);g.fillStyle='#10182f';union(1.035,0);
 const org=P(0,0),pat=(im,size)=>{const p=g.createPattern(im,'repeat'),s=size*k/im.width;p.setTransform(new DOMMatrix([s,0,0,s*.86,org[0],org[1]]));return p},big=clamp(f,1,1.9);
 const pf=pat(fresh,420*big),pd=pat(dry,360*big),pl=pat(leaf,230*big);
 g.beginPath();for(const i of seen)hex(i,1.006);g.fillStyle=pf;g.fill();
 for(const i of seen){const v=A[i].v;if(v<.995){g.globalAlpha=clamp(1.08-v,0,1)*.97;g.fillStyle=pd;g.beginPath();hex(i,1.004);g.fill()}}g.globalAlpha=1;
 for(const i of seen){const c=REG[regOf[i]].c;if(c){g.fillStyle=['','rgba(0,10,12,.24)','rgba(236,240,150,.12)','rgba(0,10,12,.12)','rgba(236,240,150,.22)'][c];g.beginPath();hex(i,1.004);g.fill()}}
 for(const p of K)if(on.has(p.t)){g.beginPath();line(p);g.closePath();g.lineWidth=7*k;g.strokeStyle='rgba(6,16,4,.5)';g.stroke();g.fillStyle=pl;g.fill();if(A[p.t].v<.995){g.globalAlpha=clamp(1-A[p.t].v)*.75;g.fillStyle=pd;g.fill();g.globalAlpha=1}}
 /* land borders: blue dividers between blocks, a faint stitch between two tiles of the same block */
 g.lineCap='round';const edges=(l,dy=0)=>{g.beginPath();for(const e of l)if(on.has(e.t)){const a=P(...e[0]),b=P(...e[1]);g.moveTo(a[0],a[1]+dy);g.lineTo(b[0],b[1]+dy)}g.stroke()},bw=Math.max(3.4*D,11*k);
 g.lineWidth=Math.max(D,2*k);g.strokeStyle='rgba(247,240,227,.5)';g.setLineDash([6*k+2*D,8*k+3*D]);edges(EDGES[0]);g.setLineDash([]);
 g.lineWidth=bw*1.25;g.strokeStyle='rgba(4,8,6,.5)';edges(EDGES[1],bw*.45);g.lineWidth=bw;g.strokeStyle='#31447f';edges(EDGES[1]);g.lineWidth=bw*.42;g.strokeStyle='#93a6ea';edges(EDGES[1],-bw*.2);
 /* streets: strips of the same paper, with a dashed pen line down the middle */
 g.lineJoin='round';g.lineCap='round';const lanes=W0.filter(r=>on.has(r.t)&&r.tag<3);
 const wide=r=>[25,21,14][r.tag]*k*clamp(f,1,1.7);
 for(const pass of[0,1,2])for(const r of lanes){if(pass===2&&wide(r)<6*D)continue;g.beginPath();line(r,pass?0:wide(r)*.08,pass?0:wide(r)*.2);g.lineWidth=wide(r)*(pass===2?.09:pass?1:1.1);g.strokeStyle=pass===2?'#4b4446':pass?PAPER:'rgba(18,6,0,.5)';g.setLineDash(pass===2?[wide(r)*.62,wide(r)*.55]:[]);g.stroke()}g.setLineDash([]);
 for(const m of RAIL){const w=Math.max(4*D,15*k*clamp(f,1,1.6));g.beginPath();line(m,w*.25,w*.6);g.lineWidth=w*1.1;g.strokeStyle='rgba(14,5,0,.5)';g.stroke();for(const[s,c]of[[1.12,PAPER],[.8,m.tag?'#c2347f':'#2f6fc4'],[.12,PAPER]]){g.beginPath();line(m);g.lineWidth=w*s;g.strokeStyle=c;g.stroke()}}
  if(kit&&!busy)for(const i of seen)if(!lens[i]){g.beginPath();hex(i,.955);g.lineWidth=Math.max(2.4*D,5*k);g.strokeStyle='rgba(255,250,236,.9)';g.stroke()}
 /* stickers, back to front */
 order=[];for(const s of STAND){if(!on.has(s.t))continue;const b=S&&S.built[s.t],h=Math.hypot(s.x-xs[s.t],s.y-ys[s.t]);if(!s.mark&&(s.sp<98*f*(s.g?.84:1)||b&&!s.pet&&h<126*Math.sqrt(f)))continue;if(s.pet&&f>1.7&&s.k!=='cat')continue;let ox2=0,oy2=0;const near4=C.m<TAGM;if(near4&&!s.mark&&!s.pet){const[a,c]=uv(s.x-xs[s.t],s.y-ys[s.t]),y=-c*SQ;if(Math.abs(a)<92&&y>58)continue}if((s.mark||s.pet)&&b){const q=h>1?1:0;ox2=q?(s.x-xs[s.t])/h*Math.max(0,105-h):105;oy2=q?(s.y-ys[s.t])/h*Math.max(0,105-h):0}
  const p=P(s.x+ox2,s.y+oy2);if(near4&&(s.mark||s.pet)){const q=P(xs[s.t],ys[s.t]);if(s.pet&&b){p[0]=q[0]+(p[0]<q[0]?-1:1)*98*k;p[1]=q[1]+30*k}else if(s.pet)p[1]=clamp(p[1],q[1]+26*k,q[1]+52*k);else if(Math.abs(p[0]-q[0])<95*k)p[1]=Math.min(p[1],q[1]+56*k)}order.push({s,k:s.k,x:p[0],y:p[1],h:HGT*s.s*k*f*(s.mark?1.05:1),f:s.f,r:A[s.t].v})}
 if(S){for(const i of seen){const b=S.built[i],p=P(xs[i],ys[i]);if(b)hero(order,b.k,i,p,k,f);if(S.gift[i]){const q=P(xs[i]+70,ys[i]-70);order.push({k:'drain',x:q[0],y:q[1],h:46*k*f,f:0,r:A[i].v,feet:FEET})}}}
 order.sort((a,b)=>a.y-b.y);for(const o of order)if(o.mat)mat(g,o,k,f);for(const o of order)put(g,o,k,f);
}
/* the one real flower each resident wears: across and up, as a share of its size */
const WEAR={cat:[-.08,.955],cow:[-.01,.93],dog:[.02,.8]};
const FEET=[[-.3,0,.2,.4],[.05,.03,.7,.2],[.36,0,.4,.8]];
function spot(g,k,x,y,d,a){const s=SP[k],q=d/s.h,c=s.lv[q>.62?0:q>.3?1:2],W=s.w*q*(1+2*s.pad),H=d*(1+2*s.pad);const r=(a*3|0)*.7;g.save();g.translate(x,y);g.scale(1,.88);g.rotate(r);g.drawImage(c,-W/2,-H/2,W,H);g.restore()}
function hero(o,k,i,p,q,f){const[n2,s]=HERO[k],a=A[i],age=clamp(S.m-S.built[i].m,0,2),grow=k==='trees'?[.5,.74,1][age]:1,u=HGT*1.5*s*q*Math.pow(f,.66)*grow*(1+a.y/100),e={r:a.v,f:0,hero:k,t:i};
 if(k==='trees'){o.push({...e,k:'tree2',x:p[0]-u*.52,y:p[1]-u*.02,h:u*.86,feet:[]},{...e,k:'tree1',x:p[0]+u*.5,y:p[1]+u*.02,h:u*.72,f:1,feet:[]},{...e,k:n2,x:p[0],y:p[1]+u*.26,h:u,feet:FEET,mat:1})}
 else o.push({...e,k:n2,x:p[0],y:p[1]+u*.42,h:u,feet:FEET,mat:1})}
/* a coloured paper coaster under anything you built, so it stands out even from far away */
function mat(g,o,k,f){const w=o.h*SP[o.k].w/SP[o.k].h,r=Math.max(w*.5,o.h*.42)*(o.hero==='trees'?1.35:1.08),y=o.y-o.h*.12,n2=14,path=(s,dx=0,dy=0)=>{g.beginPath();for(let i=0;i<n2;i++){const a=TAU*i/n2,q=r*s*(i%2?1:.965);g.lineTo(o.x+Math.cos(a)*q+dx,y+Math.sin(a)*q*.56+dy)}g.closePath()};
 g.fillStyle='rgba(16,6,0,.5)';path(1.03,r*.03,r*.09);g.fill();g.fillStyle=PAPER;path(1.05);g.fill();g.fillStyle=HUE[o.hero];path(.97);g.fill();g.strokeStyle='rgba(255,250,236,.75)';g.lineWidth=Math.max(1,r*.022);g.setLineDash([r*.07,r*.06]);path(.87);g.stroke();g.setLineDash([])}
function put(g,o,k,f){stamp(g,o.k,o.x,o.y,o.h,o.f);const hat=WEAR[o.k];if(hat){const x=o.x+hat[0]*(o.f?-1:1)*o.h*SP[o.k].w/SP[o.k].h,y=o.y-hat[1]*o.h,r=o.h*.175;g.fillStyle=PAPER;g.beginPath();for(let i=0;i<11;i++){const a=TAU*i/11,q=r*(i%2?1.05:.98);g.lineTo(x+Math.cos(a)*q,y+Math.sin(a)*q*.92)}g.fill();spot(g,'f_1',x,y,r*1.72,0)}const ft=o.s&&o.s.feet;if(!ft||o.s.g)return;const s=SP[o.k],w=o.h*s.w/s.h,d=Math.min(34*k*clamp(f,1,1.9),o.h*.42);for(const q of ft)if(q[2]>.45)spot(g,any(LF,q[3]),o.x+q[0]*w,o.y+q[1]*o.h,d*.8,q[2]*9)}
/* ---- name tags: the block's name on paper, with a garland of ten under it. One marigold dries for every tenth of wellbeing lost ---- */
const TAG=new Map();document.fonts&&document.fonts.ready.then(()=>{TAG.clear();wake()});
function tag(i,near4,px){const r=REG[regOf[i]],v=near4?Math.round(A[i].v*10):10,key=[near4?i:'r'+regOf[i],v,px].join();let c=TAG.get(key);if(c)return c;if(TAG.size>400)TAG.clear();
 const F=`600 ${px}px Mukta,sans-serif`;c=cv(1,1);let g=c.getContext('2d');g.font=F;const tw=g.measureText(r.name).width,d=px*1.24,gw=near4?d*.83*9:0,w=Math.max(tw+px*1.1,0),h=px*1.42,pad=px*.5;c.width=Math.ceil(Math.max(w,gw+d)+pad*2);c.height=Math.ceil(h+pad*2+(near4?d*1.25:0));g=c.getContext('2d');
 const x=c.width/2,y=pad+h/2,q=rnd(i*91+7),j=()=>(q()-.5)*px*.16;g.shadowColor='rgba(6,8,4,.6)';g.shadowBlur=px*.3;g.shadowOffsetY=px*.14;
 if(near4){const at=e=>[x+(e/9-.5)*gw,y+h*.5+d*.18+Math.sin(e/9*Math.PI)*d*.42];g.strokeStyle='#e9dcc0';g.lineWidth=px*.1;g.beginPath();for(let e=0;e<=9;e++)g.lineTo(...at(e));g.stroke();for(let e=0;e<10;e++){const p=at(e),dead=e>=v;g.filter=dead?'none':'brightness(1.18) saturate(1.1)';spot(g,dead?FD[e%FD.length]:FF[(e*3+i)%FF.length],p[0],p[1],d*(dead?.8:1.04),q())}g.filter='none'}
 g.fillStyle=PAPER;g.beginPath();for(const[a,b]of[[-w/2,-h/2],[0,-h/2],[w/2,-h/2],[w/2,h/2],[0,h/2],[-w/2,h/2]])g.lineTo(x+a+j(),y+b+j());g.fill();g.shadowColor='transparent';g.font=F;g.textAlign='center';g.textBaseline='middle';g.fillStyle=INK;g.fillText(r.name,x,y+px*.09);c.top=y;TAG.set(key,c);return c}
function tags(g,sc,X,Y){const near4=C.m<TAGM;if(!near4&&busy)return;const gap=W<560?7*D:0,k=D/view.m,px=Math.round((near4?clamp(17/view.m,13,19):13)*D),used=[];const put2=(i,p)=>{const c=tag(i,near4,px),x=p[0]*sc+X,y=p[1]*sc+Y;if(x<-c.width||x>gl.width+c.width||y<-c.height||y>gl.height+c.height)return;const b=[x-c.width*.42-gap,y-px*.7-gap,x+c.width*.42+gap,y+px*.7+gap];if(!near4){if(used.some(u=>b[0]<u[2]&&b[2]>u[0]&&b[1]<u[3]&&b[3]>u[1]))return;used.push(b)}g.drawImage(c,Math.round(x-c.width/2),Math.round(y-c.top))};
 if(near4)for(const t of T){const p=view.P(xs[t.i],ys[t.i]);put2(t.i,[p[0],p[1]+75*k])}
 else for(const r of [...REG].sort((a,b)=>b.l.length-a.l.length)){const p=view.P(xs[r.at],ys[r.at]);put2(r.at,[p[0],p[1]+26*k])}}
/* ---- traffic: cut-outs pushed along the real streets, eight steps a second like stop-motion ---- */
const ends=new Map(),ek=p=>Math.round(p[0]/6)+','+Math.round(p[1]/6);for(const r of BIG){for(const[e,p]of[[0,r[0]],[1,r[r.length-1]]]){const k=ek(p);ends.has(k)||ends.set(k,[]);ends.get(k).push([r,e])}r.L=[0];for(let i=1;i<r.length;i++)r.L.push(r.L[i-1]+Math.hypot(r[i][0]-r[i-1][0],r[i][1]-r[i-1][1]))}
const CAR=[];{const r=rnd(99),tot=BIG.reduce((a,b)=>a+b.L[b.length-1],0);for(let i=0;i<120;i++){let d=r()*tot,q=0;while(d>BIG[q].L[BIG[q].length-1]&&q<BIG.length-1)d-=BIG[q++].L[BIG[q-1].length-1];const k=['auto','auto','auto','scooter','bus','auto','scooter','cow'][i%8];CAR.push({r:BIG[q],d,e:r()<.5?1:-1,k,v:{auto:26,scooter:30,bus:20,cow:4}[k]*(.8+r()*.4),h:{auto:.42,scooter:.34,bus:.44,cow:.36}[k],w:r()})}}
function drive(dt,rn){for(const c of CAR){c.d+=c.e*c.v*dt;const L=c.r.L[c.r.length-1];if(c.d<0||c.d>L){const o=(ends.get(ek(c.d<0?c.r[0]:c.r[c.r.length-1]))||[]).filter(q=>q[0]!==c.r);if(o.length){const[r,e]=o[rn()*o.length|0];c.r=r;c.e=e?-1:1;c.d=e?r.L[r.length-1]:0}else{c.e*=-1;c.d=clamp(c.d,0,L)}}}}
const spotOn=c=>{const L=c.r.L;let i=1;while(i<L.length-1&&L[i]<c.d)i++;const t=clamp((c.d-L[i-1])/(L[i]-L[i-1]||1)),a=c.r[i-1],b=c.r[i];return[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,(b[0]-a[0])*c.e,(b[1]-a[1])*c.e]};
const LINE=RAIL.map(m=>{const L=[0];for(let i=1;i<m.length;i++)L.push(L[i-1]+Math.hypot(m[i][0]-m[i-1][0],m[i][1]-m[i-1][1]));m.L=L;return m}).sort((a,b)=>b.L[b.length-1]-a.L[a.length-1]).slice(0,3);
/* ---- weather, from the month's real figures ---- */
let air={smog:0,heat:0,wet:0},airTo=air,strong=false;
function weather(m,on){const M=G.MONTHS[m];strong=on;airTo={smog:M.smog*(on?1:.24)/3,heat:M.heat*(on?1:.4)/3,wet:M.rain*(on?1:.34)/3};sky(M,on);wake()}
const DROPS=Array.from({length:150},(_,i)=>{const r=rnd(i+1);return[r(),r(),.6+r()*.7]}),PUFF=Array.from({length:9},(_,i)=>{const r=rnd(i*17+3);return[r(),r(),.5+r()*.6,r()]});
function sheet(g,t){const w=gl.width,h=gl.height,q=kit&&!busy?.4:1,sm=air.smog*q,he=air.heat*q,we=air.wet;
 if(sm>.01){g.globalCompositeOperation='multiply';g.fillStyle=`rgba(168,146,128,${sm*.3})`;g.fillRect(0,0,w,h);g.globalCompositeOperation='source-over';g.fillStyle=`rgba(196,180,164,${sm*.3})`;g.fillRect(0,0,w,h)}
 if(he>.01){g.globalCompositeOperation='soft-light';g.fillStyle=`rgba(255,120,10,${he*.62})`;g.fillRect(0,0,w,h);g.globalCompositeOperation='source-over'}
 if(we>.01){g.globalCompositeOperation='multiply';g.fillStyle=`rgba(128,154,190,${we*.42})`;g.fillRect(0,0,w,h);g.globalCompositeOperation='source-over';g.strokeStyle='rgba(247,243,232,.8)';g.lineCap='round';g.lineWidth=2*D;g.beginPath();const c=Math.round(DROPS.length*clamp(we*1.1));for(let i=0;i<c;i++){const d=DROPS[i],y=((d[1]+t*d[2]*1.3)%1)*(h+60*D)-30*D,x=((d[0]-t*.05+4)%1)*w,l=15*D*d[2];g.moveTo(x,y);g.lineTo(x-l*.22,y+l)}g.stroke()}
 if(strong&&(sm>.2||we>.5)){const c=Math.min(230*D,w*.3);for(let i=0;i<5;i++){const p=PUFF[i],s=c*(.62+p[2]*.42);puff(g,((i*.27+t*.035*(p[3]+.5))%1.36-.18)*w,h*[.3,.62,.44,.8,.24][i],s,we>.5?'#dbe5f0':'#d3c4b2',we>.5)}}}
function puff(g,x,y,s,c,wet){const l=[[-.34,.05,.2],[-.12,-.09,.25],[.16,-.05,.22],[.36,.07,.16],[0,.09,.24]],go=(e,dx,dy,f)=>{g.fillStyle=f;g.beginPath();for(const[a,b,r]of l){g.moveTo(x+(a+r+e)*s+dx,y+b*s+dy);g.arc(x+a*s+dx,y+b*s+dy,(r+e)*s,0,TAU)}g.fill()};go(.028,s*.02,s*.04,'rgba(10,6,4,.35)');go(.028,0,0,PAPER);go(0,0,0,INK);go(-.012,0,0,c);g.strokeStyle=INK;g.lineCap='round';g.lineWidth=s*.021;for(const e of[-1,1]){g.beginPath();if(wet)g.arc(x+e*s*.1,y-s*.03,s*.036,.2,Math.PI-.2);else{g.moveTo(x+e*s*.14,y-s*.05);g.lineTo(x+e*s*.07,y-s*.02);g.lineTo(x+e*s*.14,y+s*.01)}g.stroke()}g.beginPath();g.arc(x,y+s*.11,s*.045,Math.PI+.3,TAU-.3);g.stroke()}
/* the little face in the corner says how the month feels */
function sky(M,on){const c=$('#sky'),g=c.getContext('2d'),w=c.width=c.clientWidth*2||200;c.height=w;const k=M.rain>1?'rain':M.heat>1?'hot':M.smog>1?'smog':'sun';c.dataset.k=k;c.setAttribute('aria-label',{rain:'Rain cloud',hot:'Hot sun',smog:'Smog',sun:'Mild sun'}[k]);g.clearRect(0,0,w,w);g.save();g.translate(w/2,w/2);g.scale(w/200,w/200);g.lineCap=g.lineJoin='round';
 const cut=(pts2,e)=>{g.beginPath();pts2.forEach(p=>g.lineTo(p[0]*e,p[1]*e));g.closePath()},cloud=k==='rain'||k==='smog';
 if(!cloud){const N=12,p=[];for(let i=0;i<N;i++){const a=TAU*i/N+.1;for(const[d,r]of[[-.17,90],[-.08,97],[.08,97],[.17,90]])p.push([Math.cos(a+d)*r,Math.sin(a+d)*r]);p.push([Math.cos(a+TAU/N/2)*66,Math.sin(a+TAU/N/2)*66])}g.shadowColor='rgba(0,0,0,.45)';g.shadowBlur=8;g.shadowOffsetY=4;g.fillStyle=PAPER;cut(p,1);g.fill();g.shadowColor='transparent';g.strokeStyle=INK;g.lineWidth=5.5;for(let i=0;i<N;i++){const a=TAU*i/N+.1;g.beginPath();g.moveTo(Math.cos(a)*66,Math.sin(a)*66);g.lineTo(Math.cos(a)*84,Math.sin(a)*84);g.stroke()}g.beginPath();g.arc(0,0,53,0,TAU);g.fillStyle=k==='hot'?'#f28a1c':PAPER;g.fill();g.lineWidth=5;g.stroke()}
 else{const l=[[-46,8,34],[-14,-20,42],[30,-10,37],[56,14,26],[4,18,38]],go=(e,f)=>{g.fillStyle=f;g.beginPath();for(const[a,b,r]of l){g.moveTo(a+r+e,b);g.arc(a,b,r+e,0,TAU)}g.fill()};g.shadowColor='rgba(0,0,0,.45)';g.shadowBlur=8;g.shadowOffsetY=4;go(12,PAPER);g.shadowColor='transparent';go(3,INK);go(-2,k==='rain'?'#dfe8f2':'#d8cbbb');if(k==='rain'){for(const x of[-34,2,38]){g.beginPath();g.moveTo(x,66);g.quadraticCurveTo(x-11,82,x,86);g.quadraticCurveTo(x+11,82,x,66);g.fillStyle='#2f7fd0';g.fill();g.strokeStyle=PAPER;g.lineWidth=5;g.stroke();g.strokeStyle=INK;g.lineWidth=2.5;g.stroke()}}}
 g.strokeStyle=INK;g.lineWidth=5;const y=cloud?4:-6;for(const s of[-1,1]){g.beginPath();if(k==='sun')g.arc(s*19,y+3,8,Math.PI*1.08,TAU*.96);else if(k==='rain')g.arc(s*19,y-4,8,.15,Math.PI-.15);else{g.moveTo(s*28,y-7);g.lineTo(s*12,y);g.lineTo(s*28,y+6)}g.stroke()}
 g.beginPath();if(k==='sun')g.arc(0,y+14,10,.2,Math.PI-.2);else if(k==='rain')g.arc(0,y+27,9,Math.PI+.3,TAU-.3);else{g.moveTo(-13,y+22);g.quadraticCurveTo(-6,y+14,0,y+22);g.quadraticCurveTo(6,y+29,13,y+21)}g.stroke();
 g.lineWidth=2;for(const s of[-1,1])for(let i=0;i<4;i++){g.beginPath();g.moveTo(s*33-6+i*4,y+18);g.lineTo(s*33-9+i*4,y+25);g.stroke()}g.restore()}
/* ---- frame ---- */
const glint=(g,x,y,r)=>{for(const[w,c]of[[4*D,INK],[2*D,PAPER]]){g.beginPath();for(let i=0;i<8;i++){const a=TAU*i/8-Math.PI/2,q=i%2?r*.3:r;g.lineTo(x+Math.cos(a)*q*.72,y+Math.sin(a)*q)}g.closePath();g.lineWidth=w;g.lineJoin='round';g.strokeStyle=c;g.stroke()}};
let late=false,lastM=0,zoomT=0,dirty=true,radKey='',tick=0,spark=null;const wake=()=>{dirty=true},trafficRnd=rnd(5);
function frame(dt,force){if(!all)return;
 for(let i=0;i<n;i++){const a=A[i];if(a.next!==undefined){a.delay-=dt;if(a.delay<=0){a.to=a.next;a.next=undefined}}a.v=calm?a.to:Math.abs(a.to-a.v)<.05?a.to:a.v+Math.sign(a.to-a.v)*.05*Math.ceil(dt*30);if(Math.abs(a.v-a.to)<.05)a.v=a.to;if(dt){a.vy+=(-a.y*260-a.vy*15)*Math.min(dt,.05);a.y+=a.vy*Math.min(dt,.05);if(Math.abs(a.y)+Math.abs(a.vy)<1.5)a.y=a.vy=0}}
 for(const k of['smog','heat','wet'])air[k]=calm?airTo[k]:air[k]+(airTo[k]-air[k])*Math.min(1,dt*3);
 if(goal){goal.k=Math.min(1,goal.k+dt*2.4);const k=goal.k*goal.k*(3-2*goal.k);C.x=mix(goal.a.x,goal.x,k);C.y=mix(goal.a.y,goal.y,k);C.m=1/mix(1/goal.a.m,1/goal.m,k);if(goal.k>=1){goal=null;mark()}}
 const key=state+A.map(a=>Math.round(a.v*20)+(a.y?a.y.toFixed(1):'')).join(),fix=state+C.ca+busy+W+H+D;
 let[u0,v0]=uv(C.x,C.y),[u1,v1]=uv(view.x||0,view.y||0),dx=(u1-u0)*D/C.m,dy=(v0-v1)*SQ*D/C.m,sc=(view.m||1)/C.m;const now=performance.now();if(C.m!==lastM){lastM=C.m;zoomT=now}
 /* A redraw is the dear part. While zooming, stretch the last one until it runs out or you stop; while tiles wilt, redraw in steps */
 const covers=base.width*sc/2-Math.abs(dx)>=gl.width/2-1&&base.height*sc/2-Math.abs(dy)>=gl.height/2-1&&sc<1.6,settled=now-zoomT>130&&!goal;late=false;
 if(force||calm||view.key===''||view.fix!==fix||!covers||sc!==1&&settled||key!==view.key&&now-view.t>85){view.key=key;view.fix=fix;still();dx=dy=0;sc=1}else late=key!==view.key||sc!==1;
 const g=cx,q=Math.max(gl.width/back.width,gl.height/back.height)*1.12;g.drawImage(back,(gl.width-back.width*q)/2-clamp(C.x/60,-1,1)*18*D,(gl.height-back.height*q)/2,back.width*q,back.height*q);
 const X=Math.round(gl.width/2+dx-base.width*sc/2),Y=Math.round(gl.height/2+dy-base.height*sc/2);if(sc===1)g.drawImage(base,X,Y);else g.drawImage(base,X,Y,base.width*sc,base.height*sc);
 /* traffic, then again whatever stands in front of it */
 const k=D/view.m,f=small(view.m),t=calm?0:Math.floor(t0*8)/8;while(tick<Math.floor(t0*8)){tick++;if(!calm)drive(1/8,trafficRnd)}
 const go=[];if(f<2.1)for(const c of CAR){const[x,y,a,b]=spotOn(c),p=view.P(x,y);const sx=p[0]*sc+X,sy=p[1]*sc+Y;if(sx<-60*D||sx>gl.width+60*D||sy<-20*D||sy>gl.height+90*D)continue;const i=tileAt(x,y);if(i<0||S&&S.built[i]&&Math.hypot(x-xs[i],y-ys[i])<112)continue;if(go.some(o=>Math.hypot(o.x-p[0],o.y-p[1])<30*k*f))continue;go.push({k:c.k,x:p[0],y:p[1]+5*k,h:HGT*c.h*k*f,f:a*C.ca+b*C.sa>0?1:0,r:calm?0:((tick+(c.w*9|0))%2?1:-1)*.022})}
 if(f<2.6)for(let j=0;j<LINE.length;j++){const m=LINE[j],L=m.L[m.L.length-1];if(L<300)continue;const w=(t*60+j*700)%(2*L),d=w<L?w:2*L-w,[x,y,a,b]=spotOn({r:m,d,e:w<L?1:-1}),p=view.P(x,y);go.push({k:'metro',x:p[0],y:p[1]+8*k,h:HGT*.5*k*f,f:a*C.ca+b*C.sa>0?1:0,r:0})}
 go.sort((a,b)=>a.y-b.y);g.save();g.translate(X,Y);g.scale(sc,sc);const over=new Set();for(const c of go){stamp(g,c.k,c.x,c.y,c.h,c.f,c.r);const w=c.h*SP[c.k].w/SP[c.k].h;for(const o of order)if(o.y>c.y&&o.y-o.h*1.02<c.y&&!over.has(o)){const v=o.h*SP[o.k].w/SP[o.k].h;if(Math.abs(o.x-c.x)<(v+w)*.55)over.add(o)}}
 if(over.size){for(const o of order)if(!over.has(o))for(const e of over)if(o.y>e.y&&o.y-o.h<e.y&&Math.abs(o.x-e.x)<(o.h*SP[o.k].w/SP[o.k].h+e.h*SP[e.k].w/SP[e.k].h)*.52){over.add(o);break}for(const o of order)if(over.has(o))put(g,o,k,f)}
 /* what the chosen thing would still fix: the shorter of shelter, the darker */
 if(kit&&!busy)for(const t of T)if(lens[t.i]){g.beginPath();view.hex(t.i,1);g.fillStyle=`rgba(22,14,34,${[0,.3,.44,.56][lens[t.i]]})`;g.fill()}
 g.restore();tags(g,sc,X,Y);g.save();g.translate(X,Y);g.scale(sc,sc);
 /* where you are pointing */
 const i=hover>=0&&!busy&&!over_()?hover:sel;if(i>=0){const path=s=>{g.beginPath();for(let j=0;j<6;j++){const a=TAU*(j+.5)/6,p=view.P(xs[i]+Math.cos(a)*R*s,ys[i]+Math.sin(a)*R*s);g.lineTo(p[0],p[1])}g.closePath()};
  const c=kit&&!(S&&S.built[i])||i===sel&&S&&S.built[i];if(c){g.fillStyle='rgba(255,250,236,.16)';for(const j of T[i].near){g.beginPath();for(let e=0;e<6;e++){const a=TAU*(e+.5)/6,p=view.P(xs[j]+Math.cos(a)*R*.97,ys[j]+Math.sin(a)*R*.97);g.lineTo(p[0],p[1])}g.fill()}}
  g.lineJoin='round';for(const[w,s]of[[9,INK],[6,PAPER]]){path(.97);g.lineWidth=w*D;g.strokeStyle=s;g.stroke()}}
 if(spark&&S&&S.built[spark.i]){const p=view.P(xs[spark.i],ys[spark.i]),h=HGT*k*f,a=calm?1:.8+.3*Math.sin(t*6);glint(g,p[0]+h*.95,p[1]-h*.6,h*.16*a);glint(g,p[0]+h*1.17,p[1]-h*.32,h*.08*(2-a))}
 g.restore();sheet(g,t0);radar();dirty=false}
const over_=()=>over;
function radar(){const q=rad.width/120,ry=rad.height/72,key=[C.x|0,C.y|0,C.m,A.map(a=>Math.round(a.v*10)).join(''),S&&Object.keys(S.built).join(),W,H].join();if(key===radKey)return;radKey=key;const g=rx,[a,b]=uv(...radarAt),P=(x,y)=>{const[c,d]=uv(x,y);return[((c-a)/radarM+60)*q,(36-(d-b)*SQ/radarM)*ry]};g.fillStyle='#efe4cf';g.fillRect(0,0,rad.width,rad.height);
 for(const t of T){const v=A[t.i].v;g.beginPath();for(let j=0;j<6;j++){const w=TAU*(j+.5)/6,p=P(xs[t.i]+Math.cos(w)*R*1.04,ys[t.i]+Math.sin(w)*R*1.04);g.lineTo(p[0],p[1])}g.fillStyle=`rgb(${mix(150,58,v)|0},${mix(112,112,v)|0},${mix(74,52,v)|0})`;g.fill()}
 g.strokeStyle='#efe4cf';g.lineWidth=.55*q;g.beginPath();for(const e of EDGES[1]){g.moveTo(...P(...e[0]));g.lineTo(...P(...e[1]))}g.stroke();
 g.lineJoin='round';g.strokeStyle=PAPER;g.lineWidth=1.1*q;g.beginPath();for(const r of BIG)if(r.tag<2)r.forEach((p,i)=>{const o=P(p[0],p[1]);i?g.lineTo(...o):g.moveTo(...o)});g.stroke();for(const m of RAIL){g.beginPath();m.forEach((p,i)=>{const o=P(p[0],p[1]);i?g.lineTo(...o):g.moveTo(...o)});g.strokeStyle=m.tag?'#c2347f':'#2f6fc4';g.lineWidth=1.7*q;g.stroke()}
 if(S)for(const i in S.built){const p=P(xs[i],ys[i]);g.beginPath();g.arc(p[0],p[1],2.6*q,0,TAU);g.fillStyle=HUE[S.built[i].k];g.fill();g.strokeStyle='#fff';g.lineWidth=q;g.stroke()}
 const[c,d]=uv(C.x,C.y),w=W*C.m/radarM*q,h=H*C.m/radarM*ry,x=((c-a)/radarM+60)*q-w/2,y=(36-(d-b)*SQ/radarM)*ry-h/2;g.strokeStyle=INK;g.lineWidth=1.8*q;g.strokeRect(x,y,w,h)}
/* ---- what the rest of the page uses ---- */
function paint(){for(const t of T){if(!busy)A[t.i].to=S.cond[t.i]/10;let v=0;if(kit&&!busy){if(kit==='clinic')v=G.healed(T,S,t.i)?0:2;else{const m=lensMonth(kit);v=m<0?0:short(t.i,G.KIT[kit].stops,m)}}lens[t.i]=v}state=[kit,lens.join(''),JSON.stringify(S.built),JSON.stringify(S.gift),S.m].join();if(spark&&spark.m!==S.m)spark=null;wake()}
const place=(i,k,pop)=>{if(pop){spark={i,m:S.m};if(!calm){A[i].y=-45;A[i].vy=260}}wake()};
function strike(r){xs.map((x,i)=>[uv(x,ys[i])[0],i]).sort((a,b)=>a[0]-b[0]).forEach(([,i],j)=>{const a=A[i];a.delay=calm?0:j/n*.8;a.next=S.cond[i]/10});wake()}
const loop=now=>{const s=now/1000,dt=Math.min(s-last,.1),move=goal||late||pts.size||rd||A.some(a=>a.next!==undefined||a.y||a.v!==a.to)||['smog','heat','wet'].some(k=>Math.abs(air[k]-airTo[k])>.004)||air.wet>.05&&!calm||strong&&!calm;
 if(dirty||move&&dt>=.015||!calm&&Math.floor((t0+dt)*8)>tick){last=s;t0+=dt;frame(dt)}requestAnimationFrame(loop)};
return{C,pick,paint,place,unplace:()=>{spark=null;wake()},gift:wake,strike,weather,wake,frame,zoomBy,STAND,reset(){for(const a of A){a.to=1;a.next=undefined;a.delay=0}},width:()=>SZ/C.m,zoom:i=>travel({x:xs[i],y:ys[i],m:Math.min(near(),SZ/184)}),toggle:()=>$('#all').click(),
 home(){const g=goal||C;saved={x:g.x,y:g.y,m:g.m};travel(all)},back(){if(saved){travel(saved);saved=null}},run:()=>{last=performance.now()/1000;requestAnimationFrame(loop)},
 at:i=>{const b=gl.getBoundingClientRect(),p=to(xs[i],ys[i]);return[b.left+p[0],b.top+p[1]]},
 show(i){const p=to(xs[i],ys[i]),m=80;if(p[0]<m||p[1]<TOP()||p[0]>W-m||p[1]>H-m)travel({x:xs[i],y:ys[i],m:C.m})},
 go(dx,dy){if(sel<0){const b=gl.getBoundingClientRect(),i=pick({clientX:b.left+W/2,clientY:b.top+H/2});return i<0?33:i}const p=this.at(sel);let b=sel,bv=.35;for(const j of T[sel].near){const o=this.at(j),L=Math.hypot(o[0]-p[0],o[1]-p[1]),v=((o[0]-p[0])*dx+(o[1]-p[1])*dy)/L;if(v>bv){bv=v;b=j}}return b}}
}
