// Loads the finished page's city engine and compares every point it unpacked with board.json: node check.mjs ../index.html
import fs from 'node:fs';
const page=fs.readFileSync(process.argv[2],'utf8'),part=k=>Buffer.from(page.match(new RegExp(k+'="([^"]+)"'))[1],'base64');
const{instance:{exports:X}}=await WebAssembly.instantiate(part('WASM'),{}),pack=part('CITY');new Uint8Array(X.memory.buffer,X.inbuf(),pack.length).set(pack);const n=X.load();
const want={b:[],p:[],r:[],m:[]};let tile=0;
for(const l of fs.readFileSync(new URL('board.json',import.meta.url),'utf8').split('\n')){if(l[1]!=='"')continue;const r=JSON.parse(l.replace(/,$/,'')),k=r[0];if(k==='t')continue;const a=r.slice(k==='p'||k==='m'?2:3),o=[];for(let i=0;i<a.length;i+=2){const x=Math.sign(a[i])*Math.round(Math.abs(a[i])/10),y=Math.sign(a[i+1])*Math.round(Math.abs(a[i+1])/10);if(!o.length||o.at(-1)[0]!==x||o.at(-1)[1]!==y)o.push([x,y])}if('bp'.includes(k)&&o.length>1&&o[0].join()===o.at(-1).join())o.pop();want[k].push(o)}
const total=Object.values(want).flat(2).length,got=new Int16Array(X.memory.buffer,X.points(),total*2);let at=0;
for(const k of'bprm'){const c=want[k].flat().length,have=[];for(let i=0;i<c;i++,at+=2)have.push(got[at]+','+got[at+1]);const w=want[k].flat().map(String);const same=k==='m'?w.join()===have.join():w.sort().join()===have.sort().join();if(!same)throw Error('engine disagrees with the map on '+k)}
console.log(`engine matches board.json: ${n} shapes, ${total} points`);
