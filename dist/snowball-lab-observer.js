// @description Local personal Snowball statistics observer with native panel; no command execution
// @version 1.2.0
// @author Snowball Lab
// @permissions gateway
(() => {
  'use strict';
  const bot='1572007031743713323', channel='1575194420809048094';
  const prefix='[Snowball Observer v1.2.0] ';
  const names=['Bigger Pockets','Snow Shovel','Aim Training','Warm Mittens'];
  const seen=new Map(), SEEN_LIMIT=20000;
  let checkpointId=null, limitWarned=false;
  let self=null, state=null, shop=null, latestId=null, stale=false;
  const storageKey='last-personal-snapshot-v1';
  let saved=null, storageAvailable=false, storageFailed=false;
  function validSaved(x){
    const s=x?.state;
    if(x?.schema!==1||typeof x.savedAt!=='string'||!Number.isFinite(Date.parse(x.savedAt))||!s)return false;
    if(!['snowballs','capacity','coins','hits','misses','timesHit','collected','chance','cooldown'].every(k=>Number.isSafeInteger(s[k])&&s[k]>=0))return false;
    return s.capacity>0&&s.snowballs<=s.capacity&&s.chance<=100&&s.cooldown>0&&names.every(n=>{const u=s.upgrades?.[n];return u&&Number.isSafeInteger(u.level)&&Number.isSafeInteger(u.max)&&u.level>=0&&u.max>0&&u.level<=u.max;});
  }
  try{
    storageAvailable=typeof phoenix.storage?.get==='function'&&typeof phoenix.storage?.set==='function';
    if(storageAvailable){const record=phoenix.storage.get(storageKey);if(validSaved(record))saved=record;}
  }catch(_){storageFailed=true;}
  function validReview(c,s){
    return !!c&&['chance','hits','misses','coins'].every(k=>Number.isSafeInteger(c[k])&&c[k]>=0)
      &&c.chance===s.chance&&c.hits<=s.hits&&c.misses<=s.misses
      &&Number.isSafeInteger(10*c.hits+3*c.misses)&&c.coins===10*c.hits+3*c.misses;
  }
  function persist(){
    if(!state||stale||!storageAvailable)return;
    try{
      const record={schema:1,savedAt:new Date().toISOString(),state:JSON.parse(JSON.stringify(state)),review:validReview(cohort,state)?{...cohort}:null};
      phoenix.storage.set(storageKey,record);saved=record;storageFailed=false;
    }catch(_){storageFailed=true;}
  }
  const log=(kind, data)=>phoenix.log.info(prefix+JSON.stringify({kind,...data}));
  let staleReason=null;
  const warn=reason=>{stale=true;if(!staleReason)staleReason=reason;log('needs_stats',{reason});};
  const str=x=>typeof x==='string'?x:'';
  const plain=x=>str(x).replace(/\*\*/g,'');
  const num=(x,re)=>{const a=plain(x).match(re); if(!a)return null;const n=Number(a[1]);return Number.isSafeInteger(n)&&n>=0?n:null;};
  const pair=x=>{const a=plain(x).match(/^\s*(\d+)\s*\/\s*(\d+)\s*$/);if(!a)return null;const p=[Number(a[1]),Number(a[2])];return p.every(Number.isSafeInteger)&&p[0]>=0&&p[1]>0&&p[0]<=p[1]?p:null;};
  const levels=x=>{const r={};for(const n of names){const m=str(x).match(new RegExp(n+':\\s*Lv\\s*(\\d+)\\/(\\d+)'));if(!m)return null;const p=pair(m[1]+'/'+m[2]);if(!p)return null;r[n]={level:p[0],max:p[1]};}return r;};
  const fieldMap=e=>{const map=new Map();if(!Array.isArray(e?.fields))return map;for(const f of e.fields){if(typeof f?.name==='string'&&typeof f?.value==='string')map.set(f.name.trim(),f.value);}return map;};
  function stats(m){
    const e=(m.embeds||[]).find(e=>str(e?.title).includes('Snowball Stats')); const f=fieldMap(e);
    const inventory=pair(f.get('Snowballs')); const upgrades=levels(f.get('Upgrades'));
    const coins=num(f.get('Coins'),/^\s*(\d+)\s*(?:🪙)?\s*$/u), hits=num(f.get('Hits'),/^\s*(\d+)\s*$/), misses=num(f.get('Misses'),/^\s*(\d+)\s*$/), timesHit=num(f.get('Times hit'),/^\s*(\d+)\s*$/), collected=num(f.get('Snowballs collected'),/^\s*(\d+)\s*$/), chance=num(f.get('Hit chance'),/^\s*(\d+)\s*%\s*$/), cooldown=num(f.get('Collect cooldown'),/^\s*(\d+)\s*s\s*$/);
    if(!inventory||!upgrades||[coins,hits,misses,timesHit,collected,chance,cooldown].includes(null)||chance>100||cooldown===0)return null;
    return {snowballs:inventory[0],capacity:inventory[1],coins,hits,misses,timesHit,collected,chance,cooldown,upgrades};
  }
  function parseShop(m){
    const e=(m.embeds||[]).find(e=>str(e?.title).includes('Upgrade Shop'));if(!e||!Array.isArray(e.fields))return null;
    const items={};for(const n of names){const f=e.fields.find(f=>str(f?.name).includes(n));if(!f)return null;const match=str(f.name).match(/\(Lv\s*(\d+)\/(\d+)\)/);if(!match)return null;const p=pair(match[1]+'/'+match[2]);if(!p)return null;const current=str(f.value).match(/^Now:\s*([^\n]+)$/m);const next=plain(f.value).match(/^Next:\s*(.*?)\s+for\s+(\d+)\s*🪙\s*$/mu);if(!current||(!next&&p[0]!==p[1]))return null;const cost=next?Number(next[2]):null;if(cost!==null&&!Number.isSafeInteger(cost))return null;items[n]={level:p[0],max:p[1],current:current[1],next:next?next[1]:null,cost};}
    const coins=num(e.footer?.text,/You have\s+(\d+)\s+coins/);return {coins,items};
  }
  // Retrospective personal statistics only. No timing, targeting or command controls.
  let cohort=null, lastReconciliation='No previous fresh snapshot';
  function newCohort(chance){
    return {chance,hits:0,misses:0,coins:0};
  }
  function reconcile(previous,fresh,wasStale){
    if(!previous)return {status:'initial snapshot',mismatches:[]};
    const keys=['snowballs','capacity','coins','hits','misses','collected','chance','cooldown'];
    const mismatches=keys.filter(k=>previous[k]!==fresh[k]);
    if(names.some(n=>previous.upgrades[n].level!==fresh.upgrades[n].level||previous.upgrades[n].max!==fresh.upgrades[n].max))mismatches.push('upgrades');
    return {status:wasStale?'recovered from stale state':mismatches.length?'snapshot differs':'matched',mismatches};
  }
  function acceptSnapshot(fresh){
    const comparison=reconcile(state,fresh,stale);
    lastReconciliation=comparison.status+(comparison.mismatches.length?': '+comparison.mismatches.join(', '):'');
    if(!cohort||!state||stale||comparison.mismatches.length||cohort.chance!==fresh.chance)cohort=newCohort(fresh.chance);
    log('reconciliation',comparison);
  }
  function recordOutcome(hit,reward){
    if(!cohort||cohort.chance!==state.chance)cohort=newCohort(state.chance);
    cohort={...cohort,hits:cohort.hits+(hit?1:0),misses:cohort.misses+(hit?0:1),coins:cohort.coins+reward};
  }
  function retrospective(c){
    if(!c||!Number.isSafeInteger(c.hits)||!Number.isSafeInteger(c.misses)||c.hits<0||c.misses<0||!Number.isFinite(c.chance)||c.chance<0||c.chance>100)return null;
    const n=c.hits+c.misses;
    if(!Number.isSafeInteger(n)||n===0)return null;
    const p=c.hits/n, nominal=c.chance/100, z=1.959963984540054, z2=z*z;
    const center=(p+z2/(2*n))/(1+z2/n);
    const half=z*Math.sqrt(p*(1-p)/n+z2/(4*n*n))/(1+z2/n);
    return {n,observed:p,nominal,expected:n*nominal,low:Math.max(0,center-half),high:Math.min(1,center+half),earned:c.coins};
  }
  function retrospectiveText(){
    const lines=['','SESSION REVIEW — observed personal throws only','Last stats reconciliation: '+lastReconciliation];
    if(stale){lines.push('Review paused until a fresh manual /stats.');return lines;}
    const v=retrospective(cohort);
    if(!v){lines.push('No verified throws in the current observation segment yet.');return lines;}
    const pct=x=>(100*x).toFixed(1)+'%';
    lines.push('Throws: '+v.n+' | Hits: '+cohort.hits+' | Misses: '+cohort.misses,
      'Observed '+pct(v.observed)+' | Listed chance '+pct(v.nominal),
      '95% Wilson interval: '+pct(v.low)+'–'+pct(v.high),
      'Expected hits: '+v.expected.toFixed(1)+' | Actual: '+cohort.hits,
      'Gross coins observed: '+v.earned,
      'Interval assumes independent outcomes; small samples are noisy.');
    return lines;
  }
  function report(source){persist();const total=state.hits+state.misses;log('state',{source,status:stale?'needs_stats':'observed',...state,accuracy:total?Math.round(state.hits/total*10000)/100:0,timesHitAsOfStats:true,shopKnown:!!shop});}
  // Discord IDs are decimal strings, never converted to unsafe JS numbers.
  const cmp=(a,b)=>a.length-b.length||(a<b?-1:a>b?1:0);
  // Report only bounded, redacted header/footer excerpts, never the full message.
  function throwDiagnostic(m,event,content,hit,miss,reward){
    const lines=content.split(/\r?\n/).map(x=>x.trim()).filter(Boolean);
    const redact=x=>Array.from(x.replace(/<[^>\r\n]{1,120}>/g,'[redacted]').replace(/@\S+/g,'[redacted]').replace(/\d{15,}/g,'[id]')).slice(0,120).join('');
    const header=lines[0]||'', footer=lines.find(x=>/\bcoins?\b|snowballs?\s+left/i.test(x)&&x!==header)||'';
    log('throw_parse_diagnostic',{event,ephemeral:typeof m.flags==='number'&&(m.flags&64)!==0,
      contentLength:content.length,embedCount:Array.isArray(m.embeds)?m.embeds.length:0,
      header:redact(header),rewardLine:redact(footer),hitMarker:hit,missMarker:miss,rewardMatched:!!reward});
  }
  // Public leaderboard snapshots, independent from personal gameplay state.
  // Persist aggregate position scores only; no player identities, targeting, or commands.
  const boardKey='leaderboard-aggregate-v1', BOARD_LIMIT=256;
  let boardHistory=[], boardStorageFailed=false, boardPersonal=null, boardDiagnostic=null;
  let boardEnabled=true;
  const boardInt=x=>Number.isSafeInteger(x)&&x>=0;
  function validBoard(row){
    return !!row&&typeof row.id==='string'&&/^[1-9]\d{0,24}$/.test(row.id)&&
      typeof row.at==='string'&&Number.isFinite(Date.parse(row.at))&&
      Array.isArray(row.scores)&&row.scores.length===10&&row.scores.every((n,i)=>boardInt(n)&&(i===0||n<=row.scores[i-1]));
  }
  try{
    if(storageAvailable){
      const record=phoenix.storage.get(boardKey);
      if(record?.schema===1&&Array.isArray(record.rows)&&record.rows.length<=BOARD_LIMIT&&
        record.rows.every((x,i)=>validBoard(x)&&(i===0||cmp(record.rows[i-1].id,x.id)<0))){
        boardHistory=record.rows.map(x=>({id:x.id,at:x.at,scores:x.scores.slice()}));
      }
    }
  }catch(_){boardStorageFailed=true;}
  function parseBoard(m){
    const embeds=Array.isArray(m?.embeds)?m.embeds:[];
    const e=embeds.find(x=>str(x?.title).includes('Top Snipers'));
    if(!e||typeof e.description!=='string')return null;
    const clean=x=>plain(x).replace(/[\uFE0E\uFE0F]/g,'').trim();
    const lines=e.description.split(/\r?\n/).map(clean).filter(Boolean);
    const scores=[];
    let personal=null;
    for(const line of lines.concat(typeof e.footer?.text==='string'?[clean(e.footer.text)]:[])){
      const p=line.match(/^(?:-#\s*)?Your rank:\s*#(\d+)\s*\((\d+)\s+hits?\)$/i);
      if(p){
        const rank=Number(p[1]),hits=Number(p[2]);
        if(personal||!boardInt(rank)||rank<1||!boardInt(hits))return null;
        personal={rank,hits};continue;
      }
      const a=line.match(/^(🥇|🥈|🥉|\d+\.)\s+(.+?)\s*(?:[—–·:]\s*)?(\d+)\s+hits?$/u);
      if(!a)continue;
      // Require a separator or whitespace before the score; never infer a player's identity.
      const tail=line.match(/(?:\s|[—–·:])(\d+)\s+hits?$/i);
      if(!tail||tail[1]!==a[3])return null;
      const rank=a[1]==='🥇'?1:a[1]==='🥈'?2:a[1]==='🥉'?3:Number(a[1].slice(0,-1));
      const hits=Number(a[3]);
      if(rank!==scores.length+1||rank>10||!boardInt(hits))return null;
      scores.push(hits);
    }
    if(scores.length!==10||scores.some((n,i)=>i>0&&n>scores[i-1]))return null;
    if(personal&&personal.rank<=10&&scores[personal.rank-1]!==personal.hits)return null;
    return {scores,personal};
  }
  function boardObserve(m,user,event){
    if(!boardEnabled)return;
    if(typeof m.id!=='string'||!/^[1-9]\d{0,24}$/.test(m.id))return;
    if(typeof m.flags==='number'&&(m.flags&64)!==0)return;
    const prev=boardHistory[boardHistory.length-1];
    if(prev&&cmp(m.id,prev.id)<0)return;
    const parsed=parseBoard(m);
    if(!parsed){
      const e=(Array.isArray(m.embeds)?m.embeds:[]).find(x=>str(x?.title).includes('Top Snipers'));
      const lines=str(e?.description).split(/\r?\n/).filter(x=>x.trim());
      boardDiagnostic={event,embedCount:Array.isArray(m.embeds)?m.embeds.length:0,hasTitle:!!e,
        descriptionLines:lines.length,footerPresent:!!e?.footer?.text,
        rowShapes:lines.slice(0,14).map(x=>({medal:/[🥇🥈🥉]/u.test(x),numericRank:/^\s*(?:\*\*)?\d+\./.test(x),hasMention:/<@!?\d+>/.test(x),hasHits:/\bhits?\b/i.test(x),hasPersonal:/Your rank/i.test(x)}))};
      log('leaderboard_parse_diagnostic',boardDiagnostic);return;
    }
    boardDiagnostic=null;
    const own=self!==null&&user===self?parsed.personal:null;
    if(own)boardPersonal={...own,id:m.id};
    const same=prev&&prev.id===m.id;
    if(same&&prev.scores.every((n,i)=>n===parsed.scores[i]))return;
    const at=new Date().toISOString();
    const row={id:m.id,at,scores:parsed.scores};
    if(same)boardHistory=boardHistory.slice(0,-1).concat(row);
    else boardHistory=boardHistory.concat(row).slice(-BOARD_LIMIT);
    if(storageAvailable){
      try{phoenix.storage.set(boardKey,{schema:1,rows:boardHistory});boardStorageFailed=false;}
      catch(_){boardStorageFailed=true;}
    }
    log('leaderboard_snapshot',{at,scores:row.scores,count:boardHistory.length,replaced:!!same});
  }
  function boardText(){
    const lines=['','LEADERBOARD — historical public snapshots', 'Passive capture: '+(boardEnabled?'ON':'OFF')+' (no outgoing requests).'];
    const last=boardHistory[boardHistory.length-1],prev=boardHistory[boardHistory.length-2];
    if(!last){lines.push('No parsed leaderboard yet. Waiting for a public leaderboard response.');}
    else{
      lines.push('Last observed (UTC): '+last.at,'Saved snapshots: '+boardHistory.length+'/'+BOARD_LIMIT);
      for(const rank of [1,3,5,10]){
        const n=last.scores[rank-1],d=prev?n-prev.scores[rank-1]:null;
        lines.push('#'+rank+': '+n+' hits'+(d===null?'':' | change '+(d>=0?'+':'')+d));
      }
      if(prev){
        const seconds=(Date.parse(last.at)-Date.parse(prev.at))/1000;
        lines.push('Between latest two snapshots: '+Math.max(0,seconds).toFixed(1)+'s.');
      }
      lines.push('Position scores, not individual player trajectories.');
      if(boardPersonal&&boardPersonal.id===last.id)lines.push('Your rank in this snapshot: #'+boardPersonal.rank+' ('+boardPersonal.hits+' hits)');
      lines.push(boardStorageFailed?'Leaderboard storage error; latest data is session-only.':storageAvailable?'Aggregate history saved locally.':'Aggregate history is session-only.');
    }
    if(boardDiagnostic)lines.push('Unrecognized leaderboard format; see leaderboard_parse_diagnostic in logs.');
    return lines;
  }
  function observe(event,m){
    if(!m||m.channel_id!==channel||m.author?.id!==bot)return;
    const command=m.interaction_metadata?.name??m.interaction?.name;
    const user=m.interaction_metadata?.user?.id??m.interaction?.user?.id;
    const interaction=m.interaction_metadata?.id??m.interaction?.id;
    const ephemeral=typeof m.flags==='number'&&(m.flags&64)!==0;
    if(command==='leaderboard'){try{boardObserve(m,user,event);}catch(_){log('leaderboard_parse_diagnostic',{event,reason:'invalid payload'});}return;}
    if(!['stats','upgrade','collect','throw'].includes(command)||typeof user!=='string')return;
    if(self===null){if(command!=='stats'||!ephemeral||!stats(m))return;self=user;}
    if(user!==self)return;
    if(command!=='throw'&&!ephemeral)return;
    if(typeof m.id!=='string'||!/^\d+$/.test(m.id))return;
    const key=typeof interaction==='string'?interaction:m.id;
    const body=JSON.stringify([command,m.content??'',m.embeds??[]]);
    // Only an accepted authoritative snapshot may reset a full deduplication window.
    // Older response IDs are then historical and must never mutate the new snapshot.
    if(checkpointId!==null&&cmp(m.id,checkpointId)<0)return;
    if(seen.has(key)){if(seen.get(key)!==body)warn('changed response; refresh with /stats');return;}
    if(latestId!==null&&cmp(m.id,latestId)<=0){warn('out of order response');return;}
    if(seen.size>=SEEN_LIMIT){
      if(command!=='stats'||!stats(m)){
        if(!limitWarned){warn('session limit reached; run /stats manually to recover');limitWarned=true;}
        return;
      }
      seen.clear();checkpointId=m.id;limitWarned=false;
      log('dedup_checkpoint',{reason:'fresh stats at capacity'});
    }
    seen.set(key,body);
    latestId=m.id;
    if(command==='stats'){
      const s=stats(m);if(!s){warn('unrecognized stats');return;}acceptSnapshot(s);state=s;stale=false;staleReason=null;if(shop&&!modelInputs(s,shop))shop=null;report('stats');return;
    }
    if(command==='upgrade'){
      const s=parseShop(m);
      if(s){shop=s;log('shop',s);if(state&&(s.coins!==null&&s.coins!==state.coins||names.some(n=>s.items[n].level!==state.upgrades[n].level)))warn('shop differs from last statistics');return;}
      // Only the observed shovel confirmation format is accepted, with a matching shop quote.
      const purchase=plain(m.content).match(/Snow Shovel is now level (\d+)!\s*(\d+) per collect\s*→\s*(\d+) per collect\.\s*You have (\d+) 🪙 left\./u);
      if(purchase&&state&&!stale&&shop){
        const [level,oldScoop,newScoop,remaining]=purchase.slice(1).map(Number);
        const offer=shop.items['Snow Shovel'], current=state.upgrades['Snow Shovel'];
        const model=modelInputs(state,shop);
        if(model&&[level,oldScoop,newScoop,remaining].every(Number.isSafeInteger)&&level===current.level+1&&level<=current.max&&oldScoop===model.base.scoop&&offer.next===newScoop+' per collect'&&Number.isSafeInteger(offer.cost)&&offer.cost>0&&state.coins>=offer.cost&&remaining===state.coins-offer.cost){
          state={...state,coins:remaining,upgrades:{...state.upgrades,'Snow Shovel':{level,max:current.max}}};
          shop=null;report('upgrade');return;
        }
      }
      shop=null;warn('upgrade response not a shop snapshot; refresh with /stats');return;
    }
    if(!state||stale)return;
    const content=plain(m.content);
    if(command==='collect'){
      const a=content.match(/You scooped up (\d+) snowballs?!\s*You now have\s*(\d+)\/(\d+)\./i);
      if(!a){if(/hands are still frozen/i.test(content)){log('unapplied',{command,reason:'cooldown'});return;}warn('unrecognized collection response');return;}
      const [g,b,c]=a.slice(1).map(Number);if(![g,b,c].every(Number.isSafeInteger)||g<1||c!==state.capacity||b>c||state.snowballs+g!==b){warn('collection inventory mismatch');return;}
      state={...state,snowballs:b,collected:state.collected+g};report('collect');return;
    }
    if(command==='throw'){
      // Formatting variants only: keep the original reward and inventory validation.
      const normalized=content.replace(/[\uFE0E\uFE0F]/g,'').trim();
      const hit=/^#\s*🎯\s*HIT!/u.test(normalized), miss=/^#\s*💨\s*Miss(?:\.{3}|…)/iu.test(normalized);
      const a=normalized.match(/\+(\d+)\s*🪙\s*coins\s*·\s*(\d+)\s*snowballs? left/u);
      if(!a||hit===miss){if(/Still winding up/i.test(content)){log('unapplied',{command,reason:'cooldown'});return;}if(/out of snowballs/i.test(content)&&state.snowballs===0){log('unapplied',{command,reason:'empty inventory'});return;}throwDiagnostic(m,event,content,hit,miss,a);warn('unrecognized or inconsistent throw response');return;}
      const [coins,b]=a.slice(1).map(Number);if(coins!==(hit?10:3)||b!==state.snowballs-1||b<0){warn('throw inventory or reward mismatch');return;}
      state={...state,snowballs:b,coins:state.coins+coins,hits:state.hits+(hit?1:0),misses:state.misses+(miss?1:0)};recordOutcome(hit,coins);report('throw');
    }
  }
  // Pure offline projection, no timers, no client actions, no network.
  const modelRules={
    'Bigger Pockets':{key:'capacity',re:/^(\d+) max snowballs$/i,improve:(a,b)=>b>a},
    'Snow Shovel':{key:'scoop',re:/^(\d+) per collect$/i,improve:(a,b)=>b>a},
    'Aim Training':{key:'chance',re:/^(\d+)% hit chance$/i,improve:(a,b)=>b>a&&b<=100},
    'Warm Mittens':{key:'cooldown',re:/^(\d+)s collect cooldown$/i,improve:(a,b)=>b<a&&b>0}
  };
  function modelInputs(s,sh){
    if(!s||!sh||!sh.items)return null;
    const base={}, offers=[];
    for(const n of names){
      const it=sh.items[n], r=modelRules[n];
      if(!it||!s.upgrades[n]||it.level!==s.upgrades[n].level||it.max!==s.upgrades[n].max)return null;
      const a=num(it.current,r.re);
      if(a===null||a>100000||(r.key==='chance'?a>100:a<=0))return null;
      base[r.key]=a;
      if(it.level<it.max){
        const b=num(it.next,r.re);
        if(b===null||b>100000||!r.improve(a,b)||!Number.isSafeInteger(it.cost)||it.cost<=0)return null;
        offers.push({name:n,key:r.key,value:b,cost:it.cost});
      }
    }
    if(base.capacity!==s.capacity||base.chance!==s.chance||base.cooldown!==s.cooldown)return null;
    return {base,offers};
  }
  // A bounded one-hour hypothetical activity window. Actions are instantaneous
  // at completion, spaced by a manual interaction interval; cooldowns independent.
  // No real-world scheduler, command generation, input handling, or target choice.
  function project(p,initialBalls,seconds,throwInterval,actionGap){
    const ints=[p.capacity,p.scoop,p.chance,p.cooldown,initialBalls,seconds,throwInterval,actionGap];
    if(!ints.every(Number.isSafeInteger)||p.capacity<1||p.scoop<1||p.chance<0||p.chance>100||p.cooldown<1||initialBalls<0||initialBalls>p.capacity||seconds<1||seconds>86400||throwInterval<1||actionGap<1)throw Error('invalid projection input');
    let t=0,b=initialBalls,nextCollect=0,nextThrow=0,throws=0,collects=0,gathered=0,wasted=0;
    while(t<seconds){
      const c=b<p.capacity?Math.max(t,nextCollect):Infinity;
      const r=b>0?Math.max(t,nextThrow):Infinity;
      const at=Math.min(c,r);
      if(at>=seconds)break;
      // Fixed comparison convention: spend stock first when both are eligible.
      if(r<=c){b--;throws++;nextThrow=at+throwInterval;}
      else{const add=Math.min(p.scoop,p.capacity-b);b+=add;gathered+=add;wasted+=p.scoop-add;collects++;nextCollect=at+p.cooldown;}
      t=at+actionGap;
    }
    const probability=p.chance/100;
    return {throws,collects,gathered,wasted,endingBalls:b,hits:throws*probability,earned:throws*(3+7*probability),sd:Math.sqrt(throws*probability*(1-probability))};
  }
  function economy(s,sh){
    const model=modelInputs(s,sh);if(!model)return null;
    const scenarios=[5,10,15], horizon=3600,gap=2;
    const baselines=scenarios.map(i=>project(model.base,s.snowballs,horizon,i,gap));
    const rows=model.offers.map(o=>{
      const params={...model.base,[o.key]:o.value};
      const comparisons=scenarios.map((i,j)=>{const a=project(params,s.snowballs,horizon,i,gap), b=baselines[j];return {hits:a.hits,deltaHits:a.hits-b.hits,deltaNet:a.earned-b.earned-o.cost,throws:a.throws};});
      return {name:o.name,cost:o.cost,affordable:s.coins>=o.cost,comparisons};
    });
    return {scenarios,horizon,gap,baselines,rows};
  }
  function economyText(s,sh){
    const e=economy(s,sh);if(!e)return ['','MODEL — shop and stats do not match or effect unknown.'];
    const signed=x=>(x>=0?'+':'')+x.toFixed(1);
    const lines=['','OFFLINE WHAT-IF — 1 hour of hypothetical active play',
      'Throw cooldown UNKNOWN: 5 / 10 / 15s (assumed).',
      'Independent cooldowns; 2s action gap; no interruptions.',
      'Baseline hits: '+e.baselines.map(x=>x.hits.toFixed(1)).join(' / '),
      'Baseline gross coins: '+e.baselines.map(x=>x.earned.toFixed(1)).join(' / '),
      'Per row: extra hits | extra net coins (same scenario order).'];
    for(const row of e.rows){
      lines.push(`${row.name} — ${row.cost} coins${row.affordable?'':' (not affordable)'}`,
        '  Hits '+row.comparisons.map(x=>signed(x.deltaHits)).join(' / ')+' | Coins '+row.comparisons.map(x=>signed(x.deltaNet)).join(' / '));
    }
    lines.push('Single hypothetical upfront purchase. No future levels assumed.');
    return lines;
  }

  // Offline finite-horizon comparison only. No live timers or command execution.
  // Each observed offer can be purchased at most once; no unknown future levels.
  function offlineRng(seed){
    let x=seed>>>0;
    return ()=>{x=(Math.imul(x,1664525)+1013904223)>>>0;return x/4294967296;};
  }
  function offlineOrders(offers){
    const out=[[]];
    function visit(prefix,remaining){
      for(let i=0;i<remaining.length;i++){
        const next=prefix.concat(remaining[i]);
        out.push(next);visit(next,remaining.filter((_,j)=>i!==j));
      }
    }
    visit([],offers);return out;
  }
  function offlineTrial(base,start,sequence,horizon,throwInterval,gap,seed){
    const p={...base}, random=offlineRng(seed);
    let time=0, balls=start.snowballs, coins=start.coins, collectAt=0, throwAt=0;
    let hits=0, misses=0, earned=0, spent=0, gathered=0, purchases=0, collects=0;
    while(time<horizon){
      const offer=sequence[purchases];
      if(offer&&coins>=offer.cost){
        coins-=offer.cost;spent+=offer.cost;p[offer.key]=offer.value;
        purchases++;time+=gap;continue;
      }
      const c=balls<p.capacity?Math.max(time,collectAt):Infinity;
      const t=balls>0?Math.max(time,throwAt):Infinity;
      const at=Math.min(c,t);
      if(at>=horizon)break;
      if(t<=c){
        balls--;
        const hit=random()<p.chance/100;
        const reward=hit?10:3;
        if(hit)hits++;else misses++;
        coins+=reward;earned+=reward;throwAt=at+throwInterval;
      }else{
        const add=Math.min(p.scoop,p.capacity-balls);
        balls+=add;gathered+=add;collects++;collectAt=at+p.cooldown;
      }
      time=at+gap;
    }
    return {hits,misses,earned,spent,coins,balls,gathered,purchases,collects,capacity:p.capacity};
  }
  function offlineSamples(base,s,sequence,seconds,interval,gap,count,offset){
    const trials=[];
    for(let i=0;i<count;i++){
      const seed=Math.imul(offset+i+1,2654435761)>>>0;
      trials.push(offlineTrial(base,s,sequence,seconds,interval,gap,seed));
    }
    const avg=key=>trials.reduce((sum,t)=>sum+t[key],0)/count;
    const hits=trials.map(t=>t.hits).sort((a,b)=>a-b);
    return {hits:avg('hits'),coins:avg('coins'),purchases:avg('purchases'),
      p10:hits[Math.floor(.1*(count-1))],p90:hits[Math.floor(.9*(count-1))],
      completed:trials.filter(t=>t.purchases===sequence.length).length/count};
  }
  function offlineMulti(s,sh){
    const m=modelInputs(s,sh);if(!m)return null;
    const sequences=offlineOrders(m.offers), seconds=3600,gap=2,screen=16,validation=64;
    const rows=[5,10,15].map(interval=>{
      // Paired random streams across fixed hypothetical sequences.
      const ranked=sequences.map(sequence=>({sequence,
        score:offlineSamples(m.base,s,sequence,seconds,interval,gap,screen,0)}));
      ranked.sort((a,b)=>b.score.hits-a.score.hits||b.score.coins-a.score.coins||a.sequence.length-b.sequence.length);
      const winner=ranked[0].sequence;
      // Separate seeds for validation; no re-selection on validation outcomes.
      const baseline=offlineSamples(m.base,s,[],seconds,interval,gap,validation,100000);
      const result=offlineSamples(m.base,s,winner,seconds,interval,gap,validation,100000);
      return {interval,sequence:winner.map(o=>o.name),baseline,result};
    });
    return {rows,seconds,gap,screen,validation,sequenceCount:sequences.length};
  }
  let offlineCache=null;
  function offlineMultiText(s,sh){
    const key=JSON.stringify([s.snowballs,s.coins,s.capacity,s.chance,s.cooldown,s.upgrades,sh.items]);
    if(!offlineCache||offlineCache.key!==key)offlineCache={key,value:offlineMulti(s,sh)};
    const m=offlineCache.value;
    if(!m)return [];
    const lines=['','OFFLINE MULTI-STEP — 1h hypothetical manual play',
      m.sequenceCount+' sequences; '+m.screen+' screening / '+m.validation+' independent validation runs.',
      'Only current shop offers, once each. Purchases consume one action gap.',
      'New cooldown applies to the next collection; existing deadline unchanged (assumed).'];
    for(const row of m.rows){
      const r=row.result,b=row.baseline;
      lines.push(row.interval+'s assumed throw cooldown: '+(row.sequence.join(' → ')||'No purchases'),
        '  Mean hits '+r.hits.toFixed(1)+' vs '+b.hits.toFixed(1)+' baseline; P10–P90 '+r.p10+'–'+r.p90,
        '  Mean ending coins '+r.coins.toFixed(1)+'; sequence completed '+Math.round(r.completed*100)+'%');
    }
    lines.push('Screen-selected scenarios, not a proven optimal strategy. Random hits assumed independent.');
    return lines;
  }

  // Native, local snapshot viewer. Never invokes a Discord command.
  let viewerOpen=false;
  function personalPanelText(){
    if(!state){
      if(saved){const s=saved.state, c=saved.review;const rows=['SAVED HISTORY — not current, account not verified',`Saved at: ${saved.savedAt}`,`Coins: ${s.coins}`,`Snowballs: ${s.snowballs}/${s.capacity}`,`Hits: ${s.hits} | Misses: ${s.misses}`];
        if(validReview(c,s)&&c.hits+c.misses>0){const v=retrospective(c);if(v)rows.push('', 'Historical observation segment (not resumed)',`Throws: ${v.n} | Hits: ${c.hits} | Misses: ${c.misses}`,`Observed: ${(v.observed*100).toFixed(1)}% | Listed: ${c.chance}%`);}
        return rows.concat(['','Run /stats manually to start a fresh session.']).join('\n');}
      return 'No personal snapshot yet. Run /stats manually in the Snowball channel.';
    }
    const total=state.hits+state.misses;
    const rows=[stale?'STALE — run /stats manually':'Observed session snapshot',
      '',`Coins: ${state.coins}`,`Snowballs: ${state.snowballs}/${state.capacity}`,
      `Hits: ${state.hits} | Misses: ${state.misses} | Accuracy: ${total?(state.hits/total*100).toFixed(2):'0.00'}%`,
      `Times hit (last /stats): ${state.timesHit} | Collected: ${state.collected}`,
      `Hit chance: ${state.chance}% | Collect cooldown: ${state.cooldown}s`, '', 'UPGRADES'];
    for(const n of names){const u=state.upgrades[n];let line=`${n}: ${u.level}/${u.max}`;
      if(!stale && shop && shop.items[n].level===u.level && shop.items[n].max===u.max){const item=shop.items[n];if(item.cost!==null)line+=` | Next: ${item.next} — ${item.cost} coins`;} rows.push(line);}
    if(stale&&staleReason)rows.push('', 'First stale reason: '+staleReason);
    rows.push(...retrospectiveText());
    rows.push('', 'Deduplication window: '+seen.size+'/'+SEEN_LIMIT);
    if(!shop||stale)rows.push('', 'Shop snapshot unavailable or stale.');
    else {rows.push(...economyText(state,shop));rows.push(...offlineMultiText(state,shop));}
    rows.push('', storageFailed?'Local storage error — snapshot not saved.':storageAvailable?'Last valid statistics saved locally.':'Local storage unavailable; session only.','Local snapshot at opening. Reopen to see newer observations.');
    return rows.join('\n');
  }
  function panelText(){return personalPanelText()+ '\n'+boardText().join('\n');}
  // Native UI only. Data and persistence remain in the existing observer.
  const screens=['overview','leaderboard','session','economy','diagnostics'];
  const screenNames={overview:'Overview',leaderboard:'Leaderboard',session:'Session',economy:'Economy',diagnostics:'Diagnostics'};
  let nativePage=null, pageGeneration=0;
  const uiText=(title,text)=>({type:'text',title,text});
  const uiCode=(title,text)=>({type:'code',title,text,monospace:true,highlight:false});
  const uiButtons=(title,buttons)=>({type:'buttons',title,buttons});
  const fmt=n=>String(n);
  const signed=n=>(n>0?'+':'')+n;
  function bar(n,max,width=12){
    const fill=max>0?Math.round(Math.max(0,Math.min(1,n/max))*width):0;
    return '█'.repeat(fill)+'░'.repeat(width-fill);
  }
  function spark(values){
    const glyphs='▁▂▃▄▅▆▇█', lo=Math.min(...values),hi=Math.max(...values);
    return values.map(n=>glyphs[hi===lo?3:Math.round((n-lo)/(hi-lo)*7)]).join('');
  }
  function boardSections(){
    const last=boardHistory[boardHistory.length-1],prev=boardHistory[boardHistory.length-2];
    const out=[uiText('Capture', (boardEnabled?'● ON':'○ OFF')+'  ·  Public responses only  ·  '+boardHistory.length+'/'+BOARD_LIMIT+' snapshots')];
    if(!last){out.push(uiText('Waiting for data','No public leaderboard snapshot has been parsed yet.'));return out;}
    const table=last.scores.map((n,i)=>String(i+1).padStart(2,' ')+'  '+bar(n,last.scores[0],14)+'  '+String(n).padStart(7,' ')+(prev?'  '+signed(n-prev.scores[i]):'')).join('\n');
    out.push(uiCode('Top 10 · hits'+(prev?' / change':''),table));
    const history=boardHistory.slice(-24);
    if(history.length>1){
      out.push(uiCode('Recent history · '+history.length+' snapshots',
        [1,3,5,10].map(rank=>{const values=history.map(x=>x.scores[rank-1]);return '#'+String(rank).padEnd(2,' ')+' '+spark(values)+'  '+signed(values[values.length-1]-values[0]);}).join('\n')));
      out.push(uiText('Chart notes','Each row uses its own vertical scale. Equal spacing = one snapshot, not equal elapsed time. Position totals, not individual players.'));
    }
    out.push(uiText('Last snapshot (UTC)',last.at+(prev?'\nLatest interval: '+Math.max(0,(Date.parse(last.at)-Date.parse(prev.at))/1000).toFixed(1)+'s':'')));
    if(boardPersonal&&boardPersonal.id===last.id)out.push(uiText('Your rank','#'+boardPersonal.rank+'  ·  '+boardPersonal.hits+' hits'));
    if(boardDiagnostic)out.push(uiText('Format warning','Latest response was not recognized; previous valid history retained.'));
    out.push(uiText('Storage',boardStorageFailed?'Write failed; current history is session-only.':storageAvailable?'Saved locally.':'Session only.'));
    return out;
  }
  function overviewSections(){
    const s=state||saved?.state;
    const out=[uiText('Status',state?(stale?'STALE · last valid numbers':'OBSERVED · current session'):(s?'HISTORICAL · account not verified':'NO SNAPSHOT'))];
    if(!s){out.push(uiText('Getting started','Run /stats manually to obtain a personal snapshot.'));return out;}
    const total=s.hits+s.misses, accuracy=total?s.hits/total*100:0;
    out.push(uiCode('Wallet & inventory',
      'COINS       '+fmt(s.coins)+'\nSNOWBALLS   '+bar(s.snowballs,s.capacity)+'  '+s.snowballs+'/'+s.capacity));
    out.push(uiCode('Accuracy',
      'Observed    '+bar(accuracy,100)+'  '+accuracy.toFixed(1)+'%\nListed      '+bar(s.chance,100)+'  '+s.chance+'%\n\nHits '+s.hits+'    Misses '+s.misses));
    out.push(uiCode('Upgrades',names.map(n=>{const u=s.upgrades[n];return n.padEnd(15,' ')+' '+bar(u.level,u.max,10)+' '+u.level+'/'+u.max;}).join('\n')));
    out.push(uiText('Activity','Collected: '+s.collected+'  ·  Times hit (last stats): '+s.timesHit+'\nListed collect cooldown: '+s.cooldown+'s'));
    const last=boardHistory[boardHistory.length-1];
    if(last)out.push(uiText('Leaderboard snapshot','#1 '+last.scores[0]+' hits   ·   #10 '+last.scores[9]+' hits\n'+boardHistory.length+' recorded snapshots'));
    if(!state)out.push(uiText('Historical data',saved.savedAt));
    return out;
  }
  function sessionSections(){
    const c=state?cohort:saved?.review, s=state||saved?.state;
    const out=[uiText('Observation',state?(stale?'Paused — stale data':'Current segment'):'Historical segment — not resumed')];
    if(state)out.push(uiText('Reconciliation',lastReconciliation));
    if(state&&stale){out.push(uiText('Reason',staleReason||'Unknown'));return out;}
    const v=s&&validReview(c,s)?retrospective(c):null;
    if(!v){out.push(uiText('Sample','No verified throws in this segment.'));return out;}
    out.push(uiCode('Outcomes','HITS    '+bar(c.hits,v.n)+'  '+c.hits+'\nMISSES  '+bar(c.misses,v.n)+'  '+c.misses+'\n\nTotal '+v.n+'  ·  Gross coins '+v.earned));
    out.push(uiCode('Probability','Observed  '+bar(v.observed,1)+'  '+(v.observed*100).toFixed(1)+'%\nListed    '+bar(v.nominal,1)+'  '+(v.nominal*100).toFixed(1)+'%\n95% Wilson: '+(v.low*100).toFixed(1)+'–'+(v.high*100).toFixed(1)+'%'));
    out.push(uiText('Interpretation','Expected hits: '+v.expected.toFixed(1)+'. Actual: '+c.hits+'.\nInterval assumes independent outcomes; small samples are noisy.'));
    return out;
  }
  function economySections(){
    if(!state||stale||!shop)return [uiText('Model unavailable','Requires current /stats and a matching /upgrade shop snapshot. Historical data is not used for projections.')];
    return [uiText('Assumptions','Hypothetical manual activity. Throw cooldown unknown: 5 / 10 / 15s. No unobserved upgrade levels.'),
      uiCode('One-step comparison',economyText(state,shop).slice(2).join('\n')),
      uiCode('Offline multi-step comparison',offlineMultiText(state,shop).slice(2).join('\n')||'No validated model.')];
  }
  function diagnosticsSections(){
    return [uiText('Observer','Version 1.2.0 · read-only gateway\n'+(state?(stale?'STALE':'OBSERVED'):'Waiting for fresh stats')),
      uiText('Deduplication',seen.size+'/'+SEEN_LIMIT+' entries\n'+(staleReason||'No current stale reason')),
      uiText('Reconciliation',lastReconciliation),
      uiText('Storage',storageFailed?'Personal storage error':storageAvailable?'Local storage available':'Session only'),
      uiText('Leaderboard',boardDiagnostic?'Unrecognized response; see leaderboard_parse_diagnostic.':boardHistory.length+' accepted snapshots.'),
      uiText('Interface','Native page where supported; otherwise local sheet. No automatic server requests.')];
  }
  function sectionsFor(screen){
    const body=screen==='leaderboard'?boardSections():screen==='session'?sessionSections():screen==='economy'?economySections():screen==='diagnostics'?diagnosticsSections():overviewSections();
    const nav=uiButtons('Navigate',screens.filter(x=>x!==screen).map(x=>({label:screenNames[x],onPress:()=>openScreen(x)})));
    const actions=[{label:'Refresh view',onPress:()=>openScreen(screen)}];
    if(screen==='leaderboard')actions.push({label:boardEnabled?'Pause capture':'Resume capture',onPress:()=>{boardEnabled=!boardEnabled;log('leaderboard_capture',{enabled:boardEnabled});openScreen('leaderboard');}});
    actions.push({label:'Close',onPress:()=>closeNativePage()});
    return [nav,...body,uiButtons('Actions',actions)];
  }
  function closeNativePage(){
    const previous=nativePage;nativePage=null;pageGeneration++;
    if(previous&&typeof previous.close==='function'){try{previous.close();}catch(_){}}
  }
  async function fallbackScreen(screen){
    if(viewerOpen)return;
    viewerOpen=true;
    try{
      let current=screen;
      while(true){
        const body=sectionsFor(current).filter(x=>x.type!=='buttons').map(x=>(x.title?x.title+'\n':'')+x.text).join('\n\n');
        const choices=screens.filter(x=>x!==current);
        const actions=choices.map(x=>screenNames[x]).concat(['Refresh']);
        if(current==='leaderboard')actions.push(boardEnabled?'Pause capture':'Resume capture');
        const picked=await phoenix.ui.showSheet({title:'Snowball Lab · '+screenNames[current],text:body,monospace:false,highlight:false,options:actions});
        if(!Number.isInteger(picked)||picked<0||picked>=actions.length)break;
        if(picked<choices.length)current=choices[picked];
        else if(picked>choices.length&&current==='leaderboard'){boardEnabled=!boardEnabled;log('leaderboard_capture',{enabled:boardEnabled});}
      }
    }catch(_){phoenix.log.warn(prefix+'native viewer unavailable');}
    finally{viewerOpen=false;}
  }
  function openScreen(screen='overview'){
    if(!screens.includes(screen))screen='overview';
    if(viewerOpen)return;
    closeNativePage();
    if(typeof phoenix.ui?.openPage==='function'){
      try{
        const generation=pageGeneration;
        const sections=sectionsFor(screen);
        for(const section of sections)if(section.type==='buttons')for(const button of section.buttons){
          const press=button.onPress;button.onPress=()=>{if(generation===pageGeneration)press();};
        }
        nativePage=phoenix.ui.openPage({title:'Snowball Lab · '+screenNames[screen],sections});
        if(nativePage&&typeof nativePage.close==='function')return;
      }catch(_){phoenix.log.warn(prefix+'native page unavailable; using sheet');}
    }
    void fallbackScreen(screen);
  }
  try{
    if(typeof phoenix.ui?.addHeaderButton==='function'&&(typeof phoenix.ui?.openPage==='function'||typeof phoenix.ui?.showSheet==='function')){
      phoenix.ui.addHeaderButton({icon:'res://ic_mana_panel_open',label:'Snowball Lab — dashboard',onPress:()=>openScreen('overview')});
      phoenix.log.info(prefix+'UI registered');
      try{
        phoenix.ui.addHeaderButton({icon:'res://ic_mana_panel_open',label:'Snowball Lab — leaderboard',onPress:()=>openScreen('leaderboard')});
      }catch(_){phoenix.log.warn(prefix+'Leaderboard shortcut unavailable; use dashboard navigation');}
    }
  }catch(_){phoenix.log.warn(prefix+'native header registration failed; logs still available');}
  let count=0;
  for(const event of ['messageCreate','messageUpdate']){
    try{const h=phoenix.gateway?.[event];if(!h||typeof phoenix.on!=='function')continue;phoenix.on(h,m=>{try{observe(event,m);}catch(_){warn('invalid event payload');}});count++;}catch(_){phoenix.log.warn(prefix+'registration failed: '+event);}
  }
  phoenix.log.info(prefix+'READY listeners='+count+'; manually run /stats; local historical snapshots; fresh stats required after reload');
})();
