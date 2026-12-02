// Standalone Node benchmark; not a Sunbird plugin.
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
import assert from 'node:assert/strict';
const source=readFileSync(new URL('../dist/snowball-lab-observer.js',import.meta.url),'utf8');
const exposed=source.replace("(() => {","return (() => {").replace(/\}\)\(\);\s*$/,"return {offlineMulti,inspect:()=>({state,stale})};\n})();");
assert.notEqual(source,exposed);
function harness(){
  const handlers=new Map();
  const phoenix={gateway:{messageCreate:'create',messageUpdate:'update'},on:(e,f)=>handlers.set(e,f),log:{info:()=>{},warn:()=>{}},ui:{addHeaderButton:()=>{},showSheet:()=>{}}};
  const api=new Function('phoenix',exposed)(phoenix);
  return {...api,feed:m=>handlers.get('create')(m)};
}
const names=['Bigger Pockets','Snow Shovel','Aim Training','Warm Mittens'];
const s={snowballs:8,coins:216,capacity:20,chance:54,cooldown:30,upgrades:{}};
const sh={items:{}};
[[5,10,'20 max snowballs','23 max snowballs',152],[3,5,'4 per collect','5 per collect',175],[1,10,'54% hit chance','58% hit chance',40],[0,5,'30s collect cooldown','26s collect cooldown',40]].forEach((a,i)=>{s.upgrades[names[i]]={level:a[0],max:a[1]};sh.items[names[i]]={level:a[0],max:a[1],current:a[2],next:a[3],cost:a[4]};});
const h=harness();
const result=h.offlineMulti(s,sh);
assert.deepEqual(result.rows.map(r=>r.result.hits*64),[25647,13331,8903]);
assert.deepEqual(result.rows.map(r=>r.result.coins*64),[300376,173701,119665]);
assert.deepEqual(result.rows.map(r=>r.result.p10),[384,197,128]);
assert.deepEqual(result.rows.map(r=>r.result.p90),[416,218,149]);
let sink;
function measure(name,n,fn){
  for(let i=0;i<5;i++)sink=fn();
  const samples=[];
  for(let i=0;i<n;i++){const t=performance.now();sink=fn();samples.push((performance.now()-t)*1e6);}
  samples.sort((a,b)=>a-b);
  const q=p=>samples[Math.ceil(p*n)-1];
  console.log(JSON.stringify({name,n,mean_ns:samples.reduce((a,b)=>a+b,0)/n,p50_ns:q(.5),p95_ns:q(.95),p99_ns:q(.99)}));
}
function workload(){
  const h=harness();let id=1000;
  const msg=(name,body,flags=64)=>{const k=String(++id);return {id:k,channel_id:'1575194420809048094',author:{id:'1572007031743713323'},interaction_metadata:{id:k,name,user:{id:'fixture-user'}},flags,...body};};
  const fields={'Snowballs':'0/5','Coins':'0 🪙','Hits':'0','Misses':'0','Times hit':'0','Snowballs collected':'0','Hit chance':'50%','Collect cooldown':'30s','Upgrades':'Bigger Pockets: Lv 0/10\nSnow Shovel: Lv 0/5\nAim Training: Lv 0/10\nWarm Mittens: Lv 0/5'};
  h.feed(msg('stats',{embeds:[{title:'Snowball Stats',fields:Object.entries(fields).map(([name,value])=>({name,value}))}]}));
  for(let i=0;i<2000;i++){
    if(i%2===0)h.feed(msg('collect',{content:'❄️ You scooped up 1 snowball! You now have **1/5**.'}));
    else{const hit=i%4===1;h.feed(msg('throw',{content:(hit?'# 🎯 HIT!':'# 💨 Miss...')+'\n-# +'+(hit?10:3)+' 🪙 coins · 0 snowballs left'},0));}
  }
  const {state,stale}=h.inspect();assert.equal(stale,false);
  assert.deepEqual([state.snowballs,state.coins,state.hits,state.misses,state.collected],[0,6500,500,500,1000]);
  return state;
}
console.log(JSON.stringify({runtime:process.version,platform:process.platform,arch:process.arch,scope:'Node/V8; host storage absent; not QuickJS or Phoenix'}));
measure('mock_gateway_2000_events',100,workload);
measure('offline_model_65_sequences',40,()=>h.offlineMulti(s,sh));
console.log('PASS JS fixtures');
