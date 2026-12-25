/* The rules of the game, with no drawing in them, so they can be tested alone.
   Weather is 2026 as it happened over Janakpuri (Open-Meteo): [month, mean PM2.5 µg/m³, mean daily high °C, rain mm]. December runs to the 23rd. */
(function(root){
const YEAR=[['January',121,18.5,61],['February',81,25.4,2],['March',76,31.1,32],['April',73,35.8,20],['May',103,38.3,19],['June',102,38.5,20],
 ['July',72,34.0,216],['August',65,33.0,271],['September',52,32.6,93],['October',75,31.0,102],['November',119,26.9,0],['December',125,21.9,2]];
const level=(v,steps)=>steps.filter(s=>v>=s).length;
const STEPS={smog:[60,90,115],heat:[32,35,38],rain:[50,100,200]}, HAZ=['smog','heat','rain'];
const MONTHS=YEAR.map(([name,pm,hi,mm])=>({name,pm,hi,mm,smog:level(pm,STEPS.smog),heat:level(hi,STEPS.heat),rain:level(mm,STEPS.rain)}));
const KIT={bus:{cost:3,stops:'smog',wait:0},trees:{cost:2,stops:'heat',wait:2},drain:{cost:3,stops:'rain',wait:0},clinic:{cost:4,stops:null,wait:0}};
const BASE=10, PARK=15, MAXED=10;
const DIR=[[1,0],[0,1],[-1,1],[-1,0],[0,-1],[1,-1]];

function setup(rows){ // rows: ['t',q,r,name,buildings,park%,places]
  const T=rows.map(([,q,r,name,n,park,places],i)=>({i,q,r,name,n,park,places,near:[]})),at=new Map(T.map(t=>[t.q+','+t.r,t.i]));
  for(const t of T)t.near=DIR.map(([a,b])=>at.get((t.q+a)+','+(t.r+b))).filter(i=>i!==undefined);
  const has=(t,k)=>t.places.some(p=>p[0]===k);
  for(const t of T){const ring=[t,...t.near.map(i=>T[i])];t.metro=ring.some(x=>has(x,'metro'));t.hospital=ring.some(x=>has(x,'hospital'));t.earner=has(t,'metro')||has(t,'market')}
  return T;
}
const fresh=T=>({m:0,money:BASE+5,cond:T.map(()=>MAXED),built:{},gift:{},log:[]});
const ready=(b,m)=>m>=b.m+KIT[b.k].wait;
/* Shelter a tile has in month m against one hazard: 0 to 3 */
function shelter(T,S,i,h,m=S.m){
  const t=T[i];let s=h==='smog'?(t.metro?1:0):(t.park>=PARK?1:0);
  const add=(j,v)=>{const b=S.built[j];if(b&&KIT[b.k].stops===h&&ready(b,m))s+=v;if(h==='rain'&&S.gift[j])s+=v};
  add(i,2);for(const j of t.near)add(j,1);return Math.min(3,s);
}
const healed=(T,S,i)=>T[i].hospital||[i,...T[i].near].some(j=>S.built[j]&&S.built[j].k==='clinic');
/* What month m will do to a tile: points lost per hazard, points regained */
function outlook(T,S,i,m=S.m){const M=MONTHS[m],o={loss:0,gain:0};for(const h of HAZ){o[h]=Math.max(0,M[h]-(M[h]?shelter(T,S,i,h,m):0));o.loss+=o[h]}
  o.gain=(o.loss?0:1)+(healed(T,S,i)?1:0);return o}
const income=(T,S)=>BASE+T.filter(t=>t.earner&&S.cond[t.i]>=5).length;
const mean=S=>Math.round(S.cond.reduce((a,b)=>a+b,0)/S.cond.length*10);
const canBuild=(S,k,i)=>!S.built[i]&&S.money>=KIT[k].cost&&S.m<12;
function build(S,k,i){if(!canBuild(S,k,i))return false;S.built[i]={k,m:S.m};S.money-=KIT[k].cost;return true}
function unbuild(S,i){const b=S.built[i];if(!b||b.m!==S.m)return false;S.money+=KIT[b.k].cost;delete S.built[i];return true}
function endMonth(T,S){
  const hits=T.map(t=>outlook(T,S,t.i)),was=S.cond.slice();
  S.cond=S.cond.map((c,i)=>Math.max(0,Math.min(MAXED,c-hits[i].loss+hits[i].gain)));
  S.log.push(mean(S));S.m++;const earned=income(T,S)+(BONUS[S.m]||0);S.money+=earned;
  return{hits,was,earned};
}
const score=S=>Math.round(S.log.reduce((a,b)=>a+b,0)/S.log.length);
/* Works that really were reported: new sewers in March for C1A, C-2 and A Block */
const GIFTS={2:['C1A Block','C-2 Block','A-1 Block']};
function gifts(T,S){const out=[];for(const n of GIFTS[S.m]||[]){const c=T.filter(t=>t.name===n).sort((a,b)=>b.n-a.n)[0];if(c&&!S.gift[c.i]){S.gift[c.i]=1;out.push(c.i)}}return out}
/* Dilli Haat's Mango Festival, 3 to 5 July, brings a little extra budget */
const BONUS={6:3};
const api={BONUS,YEAR,STEPS,HAZ,MONTHS,KIT,BASE,PARK,setup,fresh,shelter,healed,outlook,income,mean,canBuild,build,unbuild,endMonth,score,gifts,ready};
if(typeof module!=='undefined')module.exports=api;else root.RULES=api;
})(typeof self!=='undefined'?self:this);
