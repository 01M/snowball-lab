// Standalone Node.js test; never load into Sunbird.
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
import {setTimeout as sleep} from 'node:timers/promises';

function createHarness(source) {
  const handlers = new Map(), storage = new Map();
  let writes = 0, latest = null, warnings = 0;
  const phoenix = {
    gateway: {messageCreate:'create',messageUpdate:'update'},
    on: (event,fn)=>handlers.set(event,fn),
    storage: {get:k=>storage.get(k),set:(k,v)=>{writes++;storage.set(k,JSON.parse(JSON.stringify(v)));}},
    log: {info:line=>{
      const i=line.indexOf('{');
      if(i<0)return;
      const data=JSON.parse(line.slice(i));
      if(data.kind==='state')latest=data;
      if(data.kind==='needs_stats')warnings++;
    },warn:()=>{warnings++;}},
    ui: {addHeaderButton:()=>{},showSheet:()=>{}}
  };
  new Function('phoenix',source)(phoenix);
  if(!handlers.has('create')||!handlers.has('update'))throw Error('Missing observer handlers');
  return {
    feed:(message,event='create')=>handlers.get(event)(message),
    result:()=>({latest,warnings,writes})
  };
}
function createWorkload(){
  // Entirely synthetic fixtures. No client connection or outgoing commands.
  const owner='fixture-user', truth={snowballs:0,coins:0,hits:0,misses:0,collected:0};
  let id=1000, last=null;
  function msg(command,body,flags=64,user=owner){
    const key=String(++id);
    return {id:key,channel_id:'1575194420809048094',author:{id:'1572007031743713323'},interaction_metadata:{id:key,name:command,user:{id:user}},flags,...body};
  }
  function snapshot(){
    const fields={'Snowballs':truth.snowballs+'/5','Coins':truth.coins+' 🪙','Hits':String(truth.hits),'Misses':String(truth.misses),'Times hit':'0','Snowballs collected':String(truth.collected),'Hit chance':'50%','Collect cooldown':'30s','Upgrades':'Bigger Pockets: Lv 0/10\nSnow Shovel: Lv 0/5\nAim Training: Lv 0/10\nWarm Mittens: Lv 0/5'};
    return msg('stats',{embeds:[{title:'Snowball Stats',fields:Object.entries(fields).map(([name,value])=>({name,value}))}]});
  }
  function next(index){
    // Every 100th event repairs the deliberately malformed preceding event.
    if(index%100===0)return {message:snapshot()};
    if(index%100===99)return {message:msg('collect',{content:'malformed fixture'})};
    if(index%10===1&&last)return {message:last,event:'update'};
    if(index%10===2)return {message:msg('throw',{content:'foreign fixture'},0,'other-fixture-user')};
    if(index%10===3)return {message:msg('throw',{content:'Still winding up...'})};
    if(truth.snowballs===0){
      truth.snowballs++;truth.collected++;
      last=msg('collect',{content:'❄️ You scooped up 1 snowball! You now have **1/5**.'});
    }else{
      truth.snowballs--;
      const hit=(truth.hits+truth.misses)%2===0;
      const reward=hit?10:3;
      truth.coins+=reward;if(hit)truth.hits++;else truth.misses++;
      last=msg('throw',{content:(hit?'# 🎯 HIT!':'# 💨 Miss...')+'\n-# +'+reward+' 🪙 coins · 0 snowballs left'},0);
    }
    return {message:last};
  }
  return {next,truth};
}
function verify(h,w){
  const r=h.result();
  if(!r.latest||r.latest.status!=='observed')throw Error('No fresh state');
  for(const [k,v] of Object.entries(w.truth))if(r.latest[k]!==v)throw Error('Mismatch '+k+': '+r.latest[k]+' != '+v);
  return {truth:{...w.truth},warnings:r.warnings,writes:r.writes};
}

const duration=Number(process.argv[2]??60);
if(!Number.isInteger(duration)||duration<1||duration>180)throw Error('Duration must be 1–180 seconds');
const source=readFileSync(new URL('../dist/snowball-lab-observer.js',import.meta.url),'utf8');
const h=createHarness(source),w=createWorkload();
const count=duration*100, start=performance.now(), samples=[];
const initialHeap=process.memoryUsage().heapUsed;
for(let i=0;i<count;i++){
  const due=start+i*10;
  const remaining=due-performance.now();
  if(remaining>0)await sleep(remaining);
  const e=w.next(i), t=performance.now();
  h.feed(e.message,e.event);samples.push(performance.now()-t);
}
const elapsed=performance.now()-start;
samples.sort((a,b)=>a-b);
const percentile=p=>samples[Math.ceil(p*samples.length)-1];
console.log(JSON.stringify({events:count,elapsedMs:elapsed,eventsPerSecond:count*1000/elapsed,p50Ms:percentile(.5),p95Ms:percentile(.95),p99Ms:percentile(.99),heapDeltaBytes:process.memoryUsage().heapUsed-initialHeap,...verify(h,w)},null,2));
