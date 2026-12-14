//! Host-independent, bounded event validation.
use std::collections::BTreeMap;

pub const NAMES: [&str; 4] = ["Bigger Pockets", "Snow Shovel", "Aim Training", "Warm Mittens"];
const MAX_SEEN: usize = 4096;

// Exact allowlist: keep the host subscriptions and guest routing in sync.
pub const GAME_CHANNELS: [u64; 2] = [1575194420809048094, 1578079430520209449];
pub fn game_channel(channel: Option<u64>) -> bool {
    channel.is_some_and(|id| GAME_CHANNELS.contains(&id))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stats {
    pub balls: u32, pub capacity: u32, pub coins: u32, pub hits: u32,
    pub misses: u32, pub times_hit: u32, pub collected: u32,
    pub chance: u32, pub cooldown: u32, pub upgrades: [(u32,u32);4],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    Stats(Stats), Collect { gained:u32, left:u32, capacity:u32 },
    Throw { hit:bool, reward:u32, left:u32 }, Cooldown,
    Empty, SelfTarget, ImmuneTarget,
    InventoryFull{balls:u32,capacity:u32}, UpgradeMaxed{index:usize},
    InsufficientCoins{index:usize,cost:u32,balance:u32,missing:u32},
    #[cfg(test)]
    Shop,
    ShopQuote(crate::economy::Shop), Purchase(Purchase), Invalid(&'static str),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Purchase { pub index:usize,pub level:u32,pub from:u32,pub to:u32,pub balance:u32 }
#[derive(Clone, Debug, Default)]
pub struct Review {
    pub hits:u32,pub misses:u32,pub coins:u32,pub spent:u64,
    pub throw_chance:Option<u32>,pub mixed_chance:bool,
    pub collections:u32,pub collected:u32,pub purchases:u32,
    pub chance_sum:u64,pub opening_balance:u32,
}
impl Review{
    pub fn throws(&self)->u64{u64::from(self.hits)+u64::from(self.misses)}
    pub fn net(&self)->i128{i128::from(self.coins)-i128::from(self.spent)}
    pub fn mean_listed_chance(&self)->Option<f64>{
        let n=self.throws();
        (n>0).then(||self.chance_sum as f64/n as f64)
    }
}
#[derive(Clone, Debug)]
pub struct Tracker {
    pub state: Option<Stats>, pub review: Review, pub stale: Option<&'static str>,
    pub last_rejection: Option<&'static str>,
    pub reconciliation: &'static str, pub accepted:u32, pub duplicates:u32,
    pub segment:u64,
    pub rejected:u32, pub cooldowns:u32,
    // Highest observed message, including rejected responses. A recovery
    // snapshot must be strictly newer, not merely newer than the last success.
    latest:u64,
    // Fixed message boundary from valid persisted history at account load.
    saved_boundary:u64,
    // Message boundary and conservative interaction-key watermark from a
    // retired deduplication window. Discord IDs are snowflakes, not a proof
    // of execution order; delayed responses may require another snapshot.
    checkpoint:u64, highest_key:u64, retired_key_max:u64,
    seen:BTreeMap<u64,(u64,Response)>,
}
/// A small, owned presentation snapshot; never copies the deduplication map.
#[derive(Clone, Debug)]
pub struct TrackerView {
    pub state: Option<Stats>, pub review: Review, pub stale: Option<&'static str>,
    pub last_rejection: Option<&'static str>,
    pub reconciliation: &'static str, pub accepted:u32, pub duplicates:u32,
    pub rejected:u32, pub cooldowns:u32,
    seen_len:usize,
}
impl TrackerView { pub fn seen_len(&self)->usize { self.seen_len } }
impl Default for Tracker {
    fn default() -> Self {
        Self { state:None, review:Review::default(), stale:None, last_rejection:None,
            reconciliation:"Waiting for /stats", accepted:0, duplicates:0, segment:0,
            rejected:0, cooldowns:0, latest:0, saved_boundary:0, checkpoint:0, highest_key:0, retired_key_max:0, seen:BTreeMap::new() }
    }
}
fn plain(s:&str)->String { s.replace("**","").replace(['\u{fe0e}','\u{fe0f}'],"") }
fn number(s:&str)->Option<u32> {
    let s=s.trim(); if s.is_empty() || !s.bytes().all(|b|b.is_ascii_digit()) {return None;}
    s.parse().ok()
}
fn pair(s:&str)->Option<(u32,u32)> {
    let (a,b)=s.split_once('/')?;
    let (a,b)=(number(a)?,number(b)?);
    (b>0 && a<=b).then_some((a,b))
}
/// Caller identity is not proof of the subject of a stats response.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StatsOwner { Verified, Foreign, Unverified }
pub fn stats_title(title:&str)->bool{
    let title=title.trim();
    matches!(title,"Snowball Stats"|"❄ Snowball Stats"|"❄️ Snowball Stats")
}
fn mention_id(description:&str)->Option<u64>{
    if description.len()>64{return None;}
    let inner=description.trim().strip_prefix("<@")?.strip_suffix('>')?;
    let digits=inner.strip_prefix('!').unwrap_or(inner);
    if digits.is_empty()||!digits.bytes().all(|b|b.is_ascii_digit()){return None;}
    digits.parse::<u64>().ok().filter(|n|*n!=0)
}
/// The stats embed must identify one subject by exact mention. Targets are
/// additional constraints, not a substitute for subject evidence.
/// None in targets means an explicitly present but malformed non-null target.
pub fn stats_owner(me:u64,description:Option<&str>,targets:&[Option<u64>])->StatsOwner{
    if me==0{return StatsOwner::Unverified;}
    let subject=description.and_then(mention_id);
    if subject.is_some_and(|id|id!=me)||targets.iter().any(|t|t.is_some_and(|id|id!=0&&id!=me)){
        return StatsOwner::Foreign;
    }
    if targets.iter().any(|t|*t!=Some(me))||subject!=Some(me){
        return StatsOwner::Unverified;
    }
    StatsOwner::Verified
}
pub fn parse_stats(fields:&[(String,String)])->Result<Stats,&'static str> {
    let field=|key:&'static str|->Result<String,&'static str>{
        let mut f=fields.iter().filter(|(k,_)|k.trim()==key);
        let v=plain(&f.next().ok_or(key)?.1);
        if f.next().is_some(){Err(key)}else{Ok(v)}
    };
    let (balls,capacity)=pair(&field("Snowballs")?).ok_or("Snowballs")?;
    let coins=number(field("Coins")?.trim().trim_end_matches('🪙')).ok_or("Coins")?;
    let hits=number(&field("Hits")?).ok_or("Hits")?;
    let misses=number(&field("Misses")?).ok_or("Misses")?;
    hits.checked_add(misses).ok_or("Hits + Misses overflow")?;
    let times_hit=number(&field("Times hit")?).ok_or("Times hit")?;
    let collected=number(&field("Snowballs collected")?).ok_or("Snowballs collected")?;
    let chance_raw=field("Hit chance")?;
    let chance=number(chance_raw.trim().strip_suffix('%').ok_or("Hit chance")?).ok_or("Hit chance")?;
    let cooldown_raw=field("Collect cooldown")?;
    let cooldown=number(cooldown_raw.trim().strip_suffix('s').ok_or("Collect cooldown")?).ok_or("Collect cooldown")?;
    if chance>100{return Err("Hit chance");}
    if cooldown==0{return Err("Collect cooldown");}
    let levels=field("Upgrades")?;
    let mut upgrades=[(0,0);4];
    // Match the known JS grammar: search for each named upgrade anywhere in
    // the field, then parse only the immediately following Lv N/M tokens.
    // Extra emoji, bullets, markup or line separators cannot become numbers.
    for (i,name) in NAMES.iter().enumerate(){
        let mut matches=levels.match_indices(*name);
        let (offset,_)=matches.next().ok_or(*name)?;
        if matches.next().is_some(){return Err(*name);}
        let tail=levels[offset+name.len()..].strip_prefix(':').ok_or(*name)?;
        let tail=tail.trim_start().strip_prefix("Lv").ok_or(*name)?.trim_start();
        let n_len=tail.bytes().take_while(|b|b.is_ascii_digit()).count();
        let n=number(&tail[..n_len]).ok_or(*name)?;
        let tail=tail[n_len..].trim_start().strip_prefix('/').ok_or(*name)?.trim_start();
        let m_len=tail.bytes().take_while(|b|b.is_ascii_digit()).count();
        let m=number(&tail[..m_len]).ok_or(*name)?;
        if n>m||m==0||m>10{return Err(*name);}
        // Reject decimal, extra fraction, or letters attached to the number.
        if tail[m_len..].chars().next().is_some_and(|c|c.is_alphanumeric()||matches!(c,'.'|'/')){return Err(*name);}
        upgrades[i]=(n,m);
    }
    Ok(Stats{balls,capacity,coins,hits,misses,times_hit,collected,chance,cooldown,upgrades})
}
fn collect(s:&str)->Option<Response>{
    let (_,tail)=s.split_once("You scooped up ")?;
    let (g,tail)=tail.split_once(" snowball")?;
    let tail=tail.strip_prefix('s').unwrap_or(tail);
    let tail=tail.strip_prefix('!')?.trim_start().strip_prefix("You now have")?.trim_start();
    let (b,c)=pair(tail.strip_suffix('.')?)?;
    Some(Response::Collect{gained:number(g)?,left:b,capacity:c})
}
fn throw_result(s:&str)->Option<Response>{
    let head=s.lines().next()?.trim().strip_prefix('#')?.trim();
    let hit=if head=="🎯 HIT!" {true}
        else if head.eq_ignore_ascii_case("💨 Miss...")||head.eq_ignore_ascii_case("💨 Miss…"){false}
        else{return None;};
    let mut lines=s.lines().filter_map(|l|l.trim().strip_prefix("-#")).map(str::trim);
    let line=lines.next()?;
    if lines.next().is_some(){return None;}
    let (reward,rest)=line.strip_prefix('+')?.split_once('🪙')?;
    let rest=rest.trim().strip_prefix("coins")?.trim().strip_prefix('·')?.trim();
    let left=rest.strip_suffix(" snowballs left").or_else(||rest.strip_suffix(" snowball left"))?;
    Some(Response::Throw{hit,reward:number(reward)?,left:number(left)?})
}
fn purchase(s:&str)->Option<Purchase>{
    if s.len()>2048{return None;}
    let (head,rest)=s.split_once(" is now level ")?;
    let index=NAMES.iter().position(|name|head.ends_with(*name))?;
    let prefix=head.strip_suffix(NAMES[index])?.trim();
    if prefix.len()>32||prefix.chars().any(|c|c.is_alphanumeric()||c.is_ascii_punctuation()){return None;}
    let (level,rest)=rest.split_once('!')?;
    let level=number(level)?;
    if !(1..=10).contains(&level){return None;}
    let (change,balance)=rest.trim().split_once(". You have ")?;
    let (from,to)=change.split_once('→')?;
    let from=crate::economy::value(index,from)?;
    let to=crate::economy::value(index,to)?;
    if if index==3{to>=from}else{to<=from}{return None;}
    let balance=number(balance.strip_suffix(" 🪙 left.")?)?;
    Some(Purchase{index,level,from,to,balance})
}
// Exact observed refusal templates. Do not treat arbitrary messages containing
// "full", "maxed", or "coins" as harmless responses.
fn full_inventory(s:&str)->Option<Response>{
    let s=s.strip_prefix("🎒 ").unwrap_or(s);
    let tail=s.strip_prefix("Your pockets are full (")?;
    let (counts,rest)=tail.split_once("). Go ")?;
    if !matches!(rest,"/throw some, or upgrade Bigger Pockets."|"`/throw` some, or upgrade Bigger Pockets."){return None;}
    let (balls,capacity)=pair(counts)?;
    if balls!=capacity{return None;}
    Some(Response::InventoryFull{balls,capacity})
}
fn target_refusal(s:&str)->Option<Response>{
    if matches!(s,"Bots are immune to snowballs."|"Bots are immune to snowballs. 🤖"){return Some(Response::ImmuneTarget);}
    let s=s.strip_suffix(" ⛄").or_else(||s.strip_suffix(" ☃")).unwrap_or(s);
    let tail=s.strip_prefix("You could ").or_else(||s.strip_prefix("You *could* ")).or_else(||s.strip_prefix("You _could_ "));
    if matches!(tail,Some("throw a snowball at yourself, but that’s just sad."|"throw a snowball at yourself, but that's just sad.")){
        return Some(Response::SelfTarget);
    }
    None
}
fn upgrade_refusal(s:&str)->Option<Response>{
    if s.len()>2048{return None;}
    for (index,(name,emoji)) in NAMES.iter().zip(["🎒","🪣","🎯","🧤"]).enumerate(){
        let s=s.strip_prefix(emoji).map(str::trim_start).unwrap_or(s);
        let Some(tail)=s.strip_prefix(*name) else{continue;};
        if matches!(tail," is already maxed out!"|" is already maxed out! ✨"){return Some(Response::UpgradeMaxed{index});}
        let Some(rest)=tail.strip_prefix(" costs ") else{continue;};
        let (cost,rest)=rest.split_once(" 🪙. You have ")?;
        let (balance,rest)=rest.split_once(", so you need ")?;
        let missing=rest.strip_suffix(" more. Go hit someone!")?;
        let (cost,balance,missing)=(number(cost)?,number(balance)?,number(missing)?);
        if missing==0||cost.checked_sub(balance)!=Some(missing){return None;}
        return Some(Response::InsufficientCoins{index,cost,balance,missing});
    }
    None
}
pub fn parse_content(command:&str,body:&str)->Response {
    let s=plain(body);let s=s.trim();
    match command {
        "collect"=>collect(s).or_else(||full_inventory(s)).unwrap_or_else(|| if s.to_ascii_lowercase().contains("hands are still frozen"){Response::Cooldown}else{Response::Invalid("unrecognized collect")}),
        "throw"=>throw_result(s).or_else(||target_refusal(s)).unwrap_or_else(|| if s.to_ascii_lowercase().contains("still winding up"){Response::Cooldown}else if s.to_ascii_lowercase().contains("out of snowballs"){Response::Empty}else{Response::Invalid("unrecognized throw")}),
        "upgrade"=>purchase(s).map(Response::Purchase).or_else(||upgrade_refusal(s)).unwrap_or(Response::Invalid("unknown purchase or shop response; refresh stats")),
        _=>Response::Invalid("unsupported command"),
    }
}
/// MESSAGE_UPDATE is a patch, not necessarily a complete message. Do not
/// reconstruct missing identity or result fields from unrelated observations.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum UpdateDecision { Ignore, Uncertain, Route }
pub fn classify_update(known_personal:bool,body_touched:bool,complete_context:bool,complete_body:bool)->UpdateDecision{
    if complete_context&&complete_body{return UpdateDecision::Route;}
    if known_personal&&body_touched{return UpdateDecision::Uncertain;}
    UpdateDecision::Ignore
}
/// Keep interaction_metadata precedence when its name is a string (even empty).
/// Otherwise select the legacy interaction, including one without a name.
/// Read a selected primary name only once, and do not fetch legacy eagerly.
pub fn select_interaction<T>(primary:Option<T>,legacy:impl FnOnce()->Option<T>,
    name:impl Fn(&T)->Option<String>)->(Option<T>,Option<String>){
    if let Some(meta)=primary{
        if let Some(command)=name(&meta){return (Some(meta),Some(command));}
    }
    let meta=legacy();
    let command=meta.as_ref().and_then(name);
    (meta,command)
}
/// Host-independent routing facts. The host still rejects invalid message IDs
/// and unknown non-bot authors before collecting these facts or counting updates.
/// Presence is distinct from a nonempty string: null content may touch a body.
#[derive(Clone,Copy,Debug)]
pub struct UpdateFacts<'a>{
    pub known:bool,
    pub bot_author:bool,
    pub own_caller:bool,
    pub has_key:bool,
    pub command:Option<&'a str>,
    pub flags:Option<u64>,
    pub body_touched:bool,
    pub has_content:bool,
    pub nonempty_content:bool,
    pub has_embeds:bool,
}
impl UpdateFacts<'_>{
    pub fn decision(self)->UpdateDecision{
        let personal=self.own_caller&&self.has_key;
        let ephemeral=self.flags.is_some_and(|f|f&64!=0);
        let (context,body)=match self.command{
            Some("leaderboard")=>(!self.known&&self.flags.is_some_and(|f|f&64==0),self.has_embeds),
            Some("stats")=>(personal&&ephemeral,self.has_embeds),
            Some("collect")=>(personal&&ephemeral,self.has_content),
            Some("throw")=>(personal&&self.flags.is_some(),self.has_content),
            Some("upgrade")=>(personal&&ephemeral,self.nonempty_content||self.has_embeds),
            _=>(false,false),
        };
        classify_update(self.known,self.body_touched,context&&self.bot_author,body)
    }
}
impl Tracker {
    /// Restore only an ordering boundary; persisted state is never live state.
    pub fn with_saved_boundary(archive:Option<u64>,journal:Option<u64>)->Self{
        Self{saved_boundary:archive.unwrap_or(0).max(journal.unwrap_or(0)),..Self::default()}
    }
    pub fn predates_saved(&self,message:u64)->bool{message!=0&&message<=self.saved_boundary}
    pub fn knows_message(&self,id:u64)->bool{
        id!=0&&id>=self.checkpoint&&self.seen.values().any(|(message,_)|*message==id)
    }
    /// Incomplete edits cannot be applied or counted as another result.
    pub fn note_stats_owner_conflict(&mut self,id:u64)->bool{
        if !self.knows_message(id){return false;}
        self.reject("owner of known stats response no longer verified; refresh stats");
        true
    }
    pub fn note_partial_update(&mut self,id:u64)->bool{
        if !self.knows_message(id){return false;}
        self.reject("incomplete update to known response; refresh stats");
        true
    }
    pub fn view(&self)->TrackerView {
        TrackerView { state:self.state.clone(),review:self.review.clone(),stale:self.stale,last_rejection:self.last_rejection,
            reconciliation:self.reconciliation,accepted:self.accepted,duplicates:self.duplicates,
            rejected:self.rejected,cooldowns:self.cooldowns,seen_len:self.seen.len() }
    }
    fn reject(&mut self,reason:&'static str)->Outcome {
        self.stale=Some(reason);self.last_rejection=Some(reason);self.rejected=self.rejected.saturating_add(1);Outcome::Rejected(reason)
    }
    pub fn apply(&mut self,id:u64,key:u64,response:Response)->Outcome {
        self.apply_with_shop(id,key,response,None)
    }
    /// Caller supplies an already validated observed quote. Duplicate detection precedes quote checking.
    pub fn apply_with_shop(&mut self,id:u64,key:u64,response:Response,shop:Option<&crate::economy::Shop>)->Outcome {
        if id==0||key==0||self.predates_saved(id)||id<self.checkpoint{return Outcome::IgnoredOld;}
        let previous_latest=self.latest;
        let previous_highest_key=self.highest_key;
        self.latest=self.latest.max(id);
        self.highest_key=self.highest_key.max(key);
        if let Some((old_id,old))=self.seen.get(&key){
            if *old_id==id && *old==response {
                self.duplicates=self.duplicates.saturating_add(1);return Outcome::Duplicate;
            }
            return self.reject("changed response; refresh stats");
        }
        if id<=previous_latest{return self.reject("out of order; refresh stats");}
        if key<=self.retired_key_max{
            return self.reject("interaction key predates retired window; refresh stats");
        }
        if self.seen.len()>=MAX_SEEN {
            if !matches!(&response,Response::Stats(_)){return self.reject("window full; refresh stats");}
            self.seen.clear();self.checkpoint=id;
            self.retired_key_max=self.retired_key_max.max(previous_highest_key);
        }
        self.seen.insert(key,(id,response.clone()));
        if let Response::Stats(fresh)=response {
            let matched=self.state.as_ref().is_some_and(|s| {
                let mut old=s.clone();old.times_hit=fresh.times_hit;old==fresh
            });
            self.reconciliation=if self.state.is_none(){"initial snapshot"}
                else if self.stale.is_some(){"recovered from stale"}
                else if matched{"matched"}else{"snapshot differs"};
            if !matched||self.stale.is_some(){self.review=Review{opening_balance:fresh.coins,..Review::default()};self.segment=id;}
            self.state=Some(fresh);self.stale=None;
            self.accepted=self.accepted.saturating_add(1);return Outcome::StatsAccepted;
        }
        if let Response::Invalid(reason)=response {return self.reject(reason);}
        #[cfg(test)]
        if matches!(response,Response::Shop){return Outcome::ShopObserved;}
        if matches!(response,Response::ShopQuote(_)){return Outcome::ShopObserved;}
        if self.stale.is_some()||self.state.is_none(){return Outcome::NeedsStats;}
        let mut s=self.state.clone().expect("checked above");
        let mut review=self.review.clone();
        match response {
            Response::Cooldown=>{self.cooldowns=self.cooldowns.saturating_add(1);return Outcome::Cooldown;}
            Response::Empty if s.balls==0=>return Outcome::Empty,
            Response::SelfTarget=>return Outcome::SelfTarget,
            Response::ImmuneTarget=>return Outcome::ImmuneTarget,
            Response::InventoryFull{balls,capacity}=>{
                if balls!=capacity||s.balls!=balls||s.capacity!=capacity{return self.reject("full inventory mismatch; refresh stats");}
                return Outcome::InventoryFull;
            }
            Response::UpgradeMaxed{index}=>{
                if !s.upgrades.get(index).is_some_and(|(level,max)|*max>0&&level==max){return self.reject("maxed upgrade mismatch; refresh stats");}
                return Outcome::UpgradeMaxed;
            }
            Response::InsufficientCoins{index,cost,balance,missing}=>{
                if balance!=s.coins||missing==0||cost.checked_sub(balance)!=Some(missing)
                    ||!s.upgrades.get(index).is_some_and(|(level,max)|level<max){
                    return self.reject("insufficient coins mismatch; refresh stats");
                }
                if let Some(q)=shop.filter(|q|q.input(&s).is_some()){
                    let mut offers=q.offers.iter().filter(|o|o.index==index);
                    if !offers.next().is_some_and(|o|o.cost==cost)||offers.next().is_some(){
                        return self.reject("insufficient coins quote mismatch; refresh stats and shop");
                    }
                }
                return Outcome::InsufficientCoins;
            }
            Response::Collect{gained,left,capacity}=>{
                if gained==0||capacity!=s.capacity||left>capacity||s.balls.checked_add(gained)!=Some(left){return self.reject("collection inventory mismatch");}
                let Some(n)=s.collected.checked_add(gained) else{return self.reject("collection overflow");};
                let Some(collected)=review.collected.checked_add(gained) else{return self.reject("segment collection overflow");};
                let Some(collections)=review.collections.checked_add(1) else{return self.reject("segment collection count overflow");};
                s.balls=left;s.collected=n;review.collected=collected;review.collections=collections;
            }
            Response::Purchase(p)=>{
                let Some(&(level,max))=s.upgrades.get(p.index) else{return self.reject("invalid purchase item");};
                let Some(q)=shop.filter(|q|q.input(&s).is_some()) else{return self.reject("purchase without matching shop; refresh stats");};
                let mut offers=q.offers.iter().filter(|o|o.index==p.index);
                let Some(o)=offers.next() else{return self.reject("purchase offer missing; refresh stats");};
                if offers.next().is_some()||level>=max||level.checked_add(1)!=Some(p.level)
                    ||q.current[p.index]!=p.from||o.value!=p.to||o.cost==0
                    ||s.coins.checked_sub(o.cost)!=Some(p.balance)
                    ||(if p.index==3{p.to==0||p.to>=p.from}else{p.to<=p.from})
                    ||(p.index==2&&p.to>100)||p.to>100_000{
                    return self.reject("purchase does not match observed quote; refresh stats");
                }
                let Some(spent)=review.spent.checked_add(u64::from(o.cost)) else{return self.reject("purchase total overflow");};
                s.coins=p.balance;s.upgrades[p.index].0=p.level;
                match p.index{0=>s.capacity=p.to,1=>{},2=>s.chance=p.to,3=>s.cooldown=p.to,_=>unreachable!()}
                let Some(purchases)=review.purchases.checked_add(1) else{return self.reject("segment purchase count overflow");};
                review.spent=spent;review.purchases=purchases;
            }
            Response::Throw{hit,reward,left}=>{
                if reward!=if hit{10}else{3}||s.balls.checked_sub(1)!=Some(left){return self.reject("throw inventory or reward mismatch");}
                let Some(coins)=s.coins.checked_add(reward) else{return self.reject("coin overflow");};
                let Some(earned)=review.coins.checked_add(reward) else{return self.reject("review overflow");};
                let (Some(h),Some(m))=(s.hits.checked_add(u32::from(hit)),s.misses.checked_add(u32::from(!hit))) else{return self.reject("throw count overflow");};
                if h.checked_add(m).is_none(){return self.reject("total throw overflow");}
                s.balls=left;s.coins=coins;s.hits=h;s.misses=m;
                if let Some(chance)=review.throw_chance{review.mixed_chance|=chance!=s.chance;}
                else{review.throw_chance=Some(s.chance);}
                let Some(chance_sum)=review.chance_sum.checked_add(u64::from(s.chance)) else{return self.reject("segment chance sum overflow");};
                review.chance_sum=chance_sum;
                review.hits=review.hits.saturating_add(u32::from(hit));
                review.misses=review.misses.saturating_add(u32::from(!hit));review.coins=earned;
            }
            _=>return self.reject("unexpected response; refresh stats"),
        }
        self.state=Some(s);self.review=review;self.accepted=self.accepted.saturating_add(1);
        Outcome::EventAccepted
    }
    #[cfg(test)]
    pub fn seen_len(&self)->usize {self.seen.len()}
}

/// Machine-readable reconciliation result; text is presentation only.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Outcome {
    IgnoredOld, Duplicate, StatsAccepted, EventAccepted, ShopObserved, NeedsStats, Cooldown, Empty, SelfTarget, ImmuneTarget, InventoryFull, UpgradeMaxed, InsufficientCoins, Rejected(&'static str),
}
impl Outcome {
    pub fn label(self)->&'static str{
        match self{
            Self::IgnoredOld=>"ignored old response",
            Self::Duplicate=>"duplicate",
            Self::StatsAccepted=>"stats accepted",
            Self::EventAccepted=>"event accepted",
            Self::ShopObserved=>"shop observed; not imported",
            Self::NeedsStats=>"waiting for fresh stats",
            Self::Cooldown=>"cooldown; unchanged",
            Self::Empty=>"empty; unchanged",
            Self::SelfTarget=>"self target; unchanged",
            Self::ImmuneTarget=>"immune target; unchanged",
            Self::InventoryFull=>"inventory full; unchanged",
            Self::UpgradeMaxed=>"upgrade maxed; unchanged",
            Self::InsufficientCoins=>"insufficient coins; unchanged",
            Self::Rejected(reason)=>reason,
        }
    }
    pub fn accepted(self)->bool{matches!(self,Self::StatsAccepted|Self::EventAccepted)}
    pub fn journal_candidate(self)->bool{self.accepted()||matches!(self,Self::Cooldown|Self::Empty)}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn interaction_selection_matches_old_precedence_and_reads_once(){
        use std::cell::Cell;
        // Outer None: absent object; inner None: absent/non-text name.
        // An empty string is still a valid name for precedence.
        let variants=[None,Some(None),Some(Some("")),Some(Some("stats")),Some(Some("upgrade"))];
        for primary in variants{
            for legacy in variants{
                let old=primary.filter(|m|m.is_some()).or(legacy);
                let old_name=old.flatten().map(str::to_owned);
                let legacy_reads=Cell::new(0);
                let name_reads=Cell::new(0);
                let selected=select_interaction(primary,||{
                    legacy_reads.set(legacy_reads.get()+1);legacy
                },|m|{
                    name_reads.set(name_reads.get()+1);m.map(str::to_owned)
                });
                assert_eq!(selected,(old,old_name));
                let primary_wins=primary.flatten().is_some();
                assert_eq!(legacy_reads.get(),usize::from(!primary_wins));
                let expected_reads=usize::from(primary.is_some())+
                    usize::from(!primary_wins&&legacy.is_some());
                assert_eq!(name_reads.get(),expected_reads);
            }
        }
    }
    #[test]fn update_facts_match_frozen_host_routing_matrix(){
        // Frozen pre-extraction predicate. Test every boolean combination,
        // including contradictory inputs, to detect accidental widening.
        use UpdateDecision::*;
        for command in [None,Some("leaderboard"),Some("stats"),Some("collect"),Some("throw"),Some("upgrade"),Some("unknown")]{
            for flags in [None,Some(0),Some(64),Some(128),Some(192),Some(u64::MAX)]{
                for bits in 0..256u32{
                    let bit=|n:u32|bits&(1u32<<n)!=0;
                    let known=bit(0);
                    let author=bit(1);
                    let caller=bit(2);
                    let key=bit(3);
                    let body_touched=bit(4);
                    let has_content=bit(5);
                    let nonempty_content=bit(6);
                    let has_embeds=bit(7);
                    let (context,body)=match command{
                        Some("leaderboard")=>(!known&&flags.is_some_and(|f|f&64==0),has_embeds),
                        Some("stats")=>(caller&&key&&flags.is_some_and(|f|f&64!=0),has_embeds),
                        Some("collect")=>(caller&&key&&flags.is_some_and(|f|f&64!=0),has_content),
                        Some("throw")=>(caller&&key&&flags.is_some(),has_content),
                        Some("upgrade")=>(caller&&key&&flags.is_some_and(|f|f&64!=0),nonempty_content||has_embeds),
                        _=>(false,false),
                    };
                    let expected=if context&&author&&body{Route}
                        else if known&&body_touched{Uncertain}else{Ignore};
                    let facts=UpdateFacts{known,bot_author:author,own_caller:caller,has_key:key,
                        command,flags,body_touched,has_content,nonempty_content,has_embeds};
                    assert_eq!(facts.decision(),expected,"{facts:?}");
                    if expected==Route{
                        assert!(author&&command.is_some()&&flags.is_some());
                        if command!=Some("leaderboard"){assert!(caller&&key);}
                    }
                }
            }
        }
    }
    #[test]fn update_facts_keep_distinct_body_and_ownership_rules(){
        use UpdateDecision::*;
        let base=UpdateFacts{known:false,bot_author:true,own_caller:true,has_key:true,
            command:Some("collect"),flags:Some(64),body_touched:true,
            has_content:true,nonempty_content:false,has_embeds:false};
        assert_eq!(base.decision(),Route); // empty but present text
        assert_eq!(UpdateFacts{command:Some("upgrade"),..base}.decision(),Ignore);
        assert_eq!(UpdateFacts{command:Some("upgrade"),has_embeds:true,..base}.decision(),Route);
        assert_eq!(UpdateFacts{command:Some("stats"),has_embeds:true,own_caller:false,..base}.decision(),Ignore);
        assert_eq!(UpdateFacts{command:Some("throw"),flags:Some(0),..base}.decision(),Route);
        assert_eq!(UpdateFacts{command:Some("collect"),flags:Some(0),..base}.decision(),Ignore);
        assert_eq!(UpdateFacts{command:Some("leaderboard"),flags:Some(0),has_embeds:true,
            own_caller:false,has_key:false,..base}.decision(),Route);
        assert_eq!(UpdateFacts{known:true,command:Some("leaderboard"),flags:Some(0),
            has_embeds:true,..base}.decision(),Uncertain);
        assert_eq!(UpdateFacts{known:true,bot_author:false,..base}.decision(),Uncertain);
        assert_eq!(UpdateFacts{known:true,bot_author:false,body_touched:false,..base}.decision(),Ignore);
        assert_eq!(UpdateFacts{known:true,has_content:false,..base}.decision(),Uncertain);
    }
    fn fields()->Vec<(String,String)>{
        [("Snowballs","2/8"),("Coins","254 🪙"),("Hits","36"),("Misses","40"),
         ("Times hit","2"),("Snowballs collected","75"),("Hit chance","54%"),
         ("Collect cooldown","30s"),("Upgrades","Bigger Pockets: Lv 1/10\nSnow Shovel: Lv 3/5\nAim Training: Lv 1/10\nWarm Mittens: Lv 0/5")]
        .into_iter().map(|(k,v)|(k.into(),v.into())).collect()
    }
    fn seeded()->Tracker {let mut t=Tracker::default();t.apply(1,1,Response::Stats(parse_stats(&fields()).unwrap())).label();t}
    #[test]fn game_channel_allowlist_is_exact(){
        assert_ne!(GAME_CHANNELS[0],GAME_CHANNELS[1]);
        assert!(game_channel(Some(1575194420809048094)));
        assert!(game_channel(Some(1578079430520209449)));
        for id in [None,Some(0),Some(1575194420809048093),Some(1578079430520209450),Some(u64::MAX)]{
            assert!(!game_channel(id));
        }
    }
    // Synthetic routing fixture: the real host uses the same allowlist before
    // the existing author, caller, message and response validation.
    fn route_game(t:&mut Tracker,channel:u64,id:u64,key:u64,r:Response)->&'static str{
        if !game_channel(Some(channel)){return "ignored channel";}
        t.apply(id,key,r).label()
    }
    #[test]fn alternating_channels_share_one_tracker_and_dedup(){
        let [a,b]=GAME_CHANNELS;let mut t=Tracker::default();
        let initial=parse_stats(&fields()).unwrap();
        assert_eq!(route_game(&mut t,a,1,1,Response::Stats(initial.clone())),"stats accepted");
        let r=Response::Collect{gained:4,left:6,capacity:8};
        assert_eq!(route_game(&mut t,b,2,2,r.clone()),"event accepted");
        assert_eq!(route_game(&mut t,b,2,2,r.clone()),"duplicate");
        assert_eq!(route_game(&mut t,a,2,2,r),"duplicate");
        assert_eq!(route_game(&mut t,a,3,3,Response::Throw{hit:true,reward:10,left:5}),"event accepted");
        let state=t.state.clone().unwrap();
        assert_eq!((state.balls,state.coins,state.hits,state.collected),(5,264,37,79));
        assert_eq!(route_game(&mut t,42,99,99,Response::Invalid("unrelated")),"ignored channel");
        assert_eq!(route_game(&mut t,b,4,4,Response::Stats(state.clone())),"stats accepted");
        assert_eq!(t.state,Some(state));assert!(t.stale.is_none());
        assert_eq!(t.segment,1);assert_eq!(t.duplicates,2);
        assert_eq!((t.review.collections,t.review.collected,t.review.throws(),t.review.coins),(1,4,1,10));
    }
    #[test]fn cross_channel_late_response_keeps_conservative_recovery(){
        let [a,b]=GAME_CHANNELS;let mut t=seeded();
        assert_eq!(route_game(&mut t,b,3,3,Response::Throw{hit:true,reward:10,left:1}),"event accepted");
        let state=t.state.clone().unwrap();
        assert_eq!(route_game(&mut t,a,2,2,Response::Throw{hit:false,reward:3,left:0}),"out of order; refresh stats");
        assert_eq!(t.state,Some(state.clone()));assert!(t.stale.is_some());
        assert_eq!(t.review.throws(),1);
        assert_eq!(route_game(&mut t,a,4,4,Response::Stats(state)),"stats accepted");
        assert!(t.stale.is_none());assert_eq!(t.reconciliation,"recovered from stale");
    }
    #[test]fn observed_refusal_grammar(){
        assert_eq!(parse_content("throw","You *could* throw a snowball at yourself, but that’s just sad. ☃️"),Response::SelfTarget);
        assert_eq!(parse_content("throw","You could throw a snowball at yourself, but that's just sad. ⛄"),Response::SelfTarget);
        assert_eq!(parse_content("throw","You _could_ throw a snowball at yourself, but that’s just sad. ☃️"),Response::SelfTarget);
        assert_eq!(parse_content("throw","Bots are immune to snowballs. 🤖"),Response::ImmuneTarget);
        assert_eq!(parse_content("collect","🎒 Your pockets are full (20/20). Go `/throw` some, or upgrade **Bigger Pockets**."),Response::InventoryFull{balls:20,capacity:20});
        assert_eq!(parse_content("upgrade","🪣 **Snow Shovel** is already maxed out! ✨"),Response::UpgradeMaxed{index:1});
        assert_eq!(parse_content("upgrade","🎯 **Aim Training** costs **419** 🪙. You have 318, so you need 101 more. Go hit someone!"),Response::InsufficientCoins{index:2,cost:419,balance:318,missing:101});
    }
    #[test]fn refusal_grammar_rejects_malformed_or_wrong_command(){
        for (command,body) in [
            ("throw","Bots are immune to snowballs. 🤖 extra"),
            ("throw","Bots are immune to snowballs. ☃️"),
            ("collect","Bots are immune to snowballs. 🤖"),
            ("throw","You could throw a snowball at yourself, but that's just sad. extra"),
            ("collect","Your pockets are full (19/20). Go /throw some, or upgrade Bigger Pockets."),
            ("collect","Your pockets are full (0/0). Go /throw some, or upgrade Bigger Pockets."),
            ("collect","Your pockets are full (20/20)."),
            ("upgrade","not Snow Shovel is already maxed out! ✨"),
            ("upgrade","Aim Training costs 419 🪙. You have 318, so you need 100 more. Go hit someone!"),
            ("upgrade","Aim Training costs 318 🪙. You have 318, so you need 0 more. Go hit someone!"),
            ("upgrade","Aim Training costs 2 🪙. You have 318, so you need 316 more. Go hit someone!"),
            ("upgrade","Unknown costs 419 🪙. You have 318, so you need 101 more. Go hit someone!"),
        ]{assert!(matches!(parse_content(command,body),Response::Invalid(_)),"{command}: {body}");}
    }
    fn refusal_tracker()->Tracker{
        let mut t=Tracker::default();
        let mut s=parse_stats(&fields()).unwrap();
        s.balls=20;s.capacity=20;s.coins=318;s.chance=74;s.cooldown=18;
        s.upgrades=[(5,10),(5,5),(6,10),(3,5)];
        t.apply(1,1,Response::Stats(s)).label();t
    }
    #[test]fn known_refusals_preserve_state_and_deduplicate(){
        let mut t=refusal_tracker();
        let before=t.state.clone();
        let cases=[
            (Response::SelfTarget,"self target; unchanged"),
            (Response::ImmuneTarget,"immune target; unchanged"),
            (Response::InventoryFull{balls:20,capacity:20},"inventory full; unchanged"),
            (Response::UpgradeMaxed{index:1},"upgrade maxed; unchanged"),
            (Response::InsufficientCoins{index:2,cost:419,balance:318,missing:101},"insufficient coins; unchanged"),
        ];
        for (i,(r,expected)) in cases.into_iter().enumerate(){
            let id=i as u64+2;
            assert_eq!(t.apply(id,id,r.clone()).label(),expected);
            assert_eq!(t.apply(id,id,r).label(),"duplicate");
            assert_eq!(t.state,before);
            assert!(t.stale.is_none());
            assert_eq!((t.accepted,t.rejected,t.cooldowns,t.segment),(1,0,0,1));
            assert_eq!((t.review.throws(),t.review.coins,t.review.spent,t.review.collections,t.review.purchases),(0,0,0,0,0));
        }
        assert_eq!(t.duplicates,5);
        assert_eq!(t.apply(7,7,Response::Throw{hit:true,reward:10,left:19}).label(),"event accepted");
        assert_eq!(t.state.as_ref().unwrap().coins,328);
        assert_eq!(t.review.throws(),1);
    }
    #[test]fn contradictory_refusals_preserve_counters_but_mark_stale(){
        for r in [Response::InventoryFull{balls:19,capacity:19},Response::InventoryFull{balls:19,capacity:20},
            Response::UpgradeMaxed{index:0},Response::UpgradeMaxed{index:99},
            Response::InsufficientCoins{index:2,cost:419,balance:317,missing:102},
            Response::InsufficientCoins{index:2,cost:419,balance:318,missing:100},
            Response::InsufficientCoins{index:1,cost:419,balance:318,missing:101}]{
            let mut t=refusal_tracker();let before=t.state.clone();
            t.apply(2,2,r).label();
            assert_eq!(t.state,before);assert!(t.stale.is_some());assert_eq!(t.rejected,1);
            assert_eq!(t.accepted,1);
        }
    }
    #[test]fn insufficient_coins_checks_compatible_shop_quote(){
        use crate::economy::{Shop,Offer};
        let mut t=refusal_tracker();let s=t.state.as_ref().unwrap();
        let mut q=Shop{coins:s.coins,levels:s.upgrades,current:[20,6,74,18],offers:vec![Offer{index:2,value:78,cost:419}]};
        let r=Response::InsufficientCoins{index:2,cost:419,balance:318,missing:101};
        assert_eq!(t.apply_with_shop(2,2,r.clone(),Some(&q)).label(),"insufficient coins; unchanged");
        q.offers[0].cost=420;
        assert_eq!(t.apply_with_shop(3,3,r,Some(&q)).label(),"insufficient coins quote mismatch; refresh stats and shop");
        assert!(t.stale.is_some());
    }
    #[test]fn refusals_do_not_recover_stale_or_hide_changed_responses(){
        let mut t=Tracker::default();
        assert_eq!(t.apply(1,1,Response::SelfTarget).label(),"waiting for fresh stats");
        assert!(t.state.is_none());
        let mut t=refusal_tracker();
        t.apply(2,2,Response::Invalid("unknown")).label();
        assert_eq!(t.apply(3,3,Response::ImmuneTarget).label(),"waiting for fresh stats");
        assert!(t.stale.is_some());
        let mut t=refusal_tracker();
        t.apply(2,2,Response::SelfTarget).label();
        assert_eq!(t.apply(2,2,Response::Throw{hit:true,reward:10,left:19}).label(),"changed response; refresh stats");
        assert!(t.stale.is_some());assert_eq!(t.state.as_ref().unwrap().balls,20);
    }
    #[test]fn view_is_independent_and_bounded(){
        let mut t=seeded();
        for i in 2..=4096 {t.apply(i,i,Response::Shop).label();}
        let v=t.view();
        assert_eq!(v.seen_len(),4096);
        assert_eq!(v.state,t.state);
        assert_eq!(v.reconciliation,t.reconciliation);
        assert_eq!(v.accepted,t.accepted);
        assert_eq!(v.duplicates,t.duplicates);
        assert_eq!(v.rejected,t.rejected);
        assert_eq!(v.cooldowns,t.cooldowns);
        assert_eq!(v.review.coins,t.review.coins);
        assert!(std::mem::size_of::<TrackerView>()<256);
        t.apply(4097,4097,Response::Shop).label();
        assert!(t.stale.is_some());assert!(v.stale.is_none());
        t.apply(4098,4098,Response::Stats(parse_stats(&fields()).unwrap())).label();
        assert_eq!(t.view().seen_len(),1);assert_eq!(v.seen_len(),4096);
    }
    #[test]fn stats_valid(){let s=parse_stats(&fields()).unwrap();assert_eq!((s.coins,s.balls,s.chance),(254,2,54));}
    #[test]fn bad_stats(){let mut f=fields();f[0].1="9/8".into();assert!(parse_stats(&f).is_err());f=fields();f[6].1="101%".into();assert!(parse_stats(&f).is_err());}
    #[test]fn replay_known_session(){
        let mut t=seeded();
        let events=[("collect","❄️ You scooped up 4 snowballs! You now have **6/8**."),
        ("throw","# 💨 Miss...\n-# +3 🪙 coins · 5 snowballs left"),
        ("throw","Still winding up"),("throw","# 💨 Miss…\n-# +3 🪙 coins · 4 snowballs left"),
        ("throw","# 💨️ Miss...\n-# +3 🪙 coins · 3 snowballs left"),
        ("collect","You scooped up 4 snowballs! You now have 7/8."),
        ("throw","# 💨 Miss...\n-# +3 🪙 coins · 6 snowballs left"),
        ("throw","# 💨 Miss...\n-# +3 🪙 coins · 5 snowballs left"),
        ("throw","# 🎯 HIT!\n-# +10 🪙 coins · 4 snowballs left"),
        ("throw","# 🎯 HIT!\n-# +10 🪙 coins · 3 snowballs left")];
        for (i,(c,b)) in events.into_iter().enumerate(){t.apply(i as u64+2,i as u64+2,parse_content(c,b)).label();assert!(t.stale.is_none());}
        let s=t.state.clone().unwrap();assert_eq!((s.balls,s.coins,s.hits,s.misses,s.collected),(3,289,38,45,83));
        assert_eq!((t.review.hits,t.review.misses,t.review.coins,t.cooldowns),(2,5,35,1));
        t.apply(12,12,Response::Stats(s)).label();assert_eq!(t.reconciliation,"matched");
    }
    #[test]fn typed_outcomes_distinguish_rejected_text_from_control_states(){
        let mut t=seeded();
        assert_eq!(t.apply(2,2,Response::Invalid("event accepted")),Outcome::Rejected("event accepted"));
        assert!(!Outcome::Rejected("event accepted").accepted());
        assert!(!Outcome::Rejected("cooldown; unchanged").journal_candidate());
    }
    #[test]fn duplicates_and_edits(){let mut t=seeded();let r=Response::Throw{hit:true,reward:10,left:1};t.apply(2,2,r.clone()).label();t.apply(2,2,r).label();assert_eq!(t.state.as_ref().unwrap().coins,264);assert_eq!(t.duplicates,1);t.apply(2,2,Response::Cooldown).label();assert!(t.stale.is_some());}
    #[test]fn mismatch_recovery(){let mut t=seeded();t.apply(2,2,Response::Throw{hit:true,reward:3,left:1}).label();assert_eq!(t.state.as_ref().unwrap().coins,254);assert!(t.stale.is_some());t.apply(3,3,Response::Stats(parse_stats(&fields()).unwrap())).label();assert!(t.stale.is_none());assert_eq!(t.reconciliation,"recovered from stale");}
    #[test]fn malformed(){assert!(matches!(parse_content("throw","# 🎯 HIT!\n-# +10 🪙 coins / 4 snowballs left"),Response::Invalid(_)));assert!(matches!(parse_content("collect","unknown"),Response::Invalid(_)));}
    #[test]fn bounded(){let mut t=seeded();for i in 2..=4096{t.apply(i,i,Response::Shop).label();}assert_eq!(t.seen_len(),4096);t.apply(4097,4097,Response::Shop).label();assert!(t.stale.is_some());t.apply(4098,4098,Response::Stats(parse_stats(&fields()).unwrap())).label();assert_eq!(t.seen_len(),1);assert!(t.stale.is_none());t.apply(2,2,Response::Shop).label();assert_eq!(t.seen_len(),1);}
    fn full_window()->Tracker{
        let mut t=seeded();
        for id in 2..=MAX_SEEN as u64{assert_eq!(t.apply(id,id,Response::Shop).label(),"shop observed; not imported");}
        assert_eq!(t.seen_len(),MAX_SEEN);t
    }
    #[test]fn full_window_recovery_must_follow_rejected_observation(){
        let mut t=full_window();let n=MAX_SEEN as u64;let before=t.state.clone().unwrap();
        assert_eq!(t.apply(n+3,n+3,Response::Throw{hit:true,reward:10,left:1}).label(),"window full; refresh stats");
        assert_eq!(t.apply(n+2,n+2,Response::Stats(before.clone())).label(),"out of order; refresh stats");
        assert_eq!(t.state,Some(before.clone()));assert!(t.stale.is_some());
        assert_eq!(t.seen_len(),MAX_SEEN);assert_eq!(t.review.coins,0);
        let mut fresh=before;fresh.balls=1;fresh.hits+=1;fresh.coins+=10;
        assert_eq!(t.apply(n+4,n+4,Response::Stats(fresh.clone())).label(),"stats accepted");
        assert_eq!(t.state,Some(fresh));assert_eq!(t.seen_len(),1);assert!(t.stale.is_none());
        assert_eq!(t.reconciliation,"recovered from stale");assert_eq!(t.review.coins,0);
    }
    #[test]fn retired_window_cannot_reapply_known_or_overflowed_keys(){
        for old_key in [2,MAX_SEEN as u64+1]{
            let mut t=full_window();let n=MAX_SEEN as u64;
            let fresh=t.state.clone().unwrap();
            assert_eq!(t.apply(n+1,n+1,Response::Shop).label(),"window full; refresh stats");
            assert_eq!(t.apply(n+2,n+2,Response::Stats(fresh.clone())).label(),"stats accepted");
            let r=Response::Throw{hit:true,reward:10,left:1};
            assert_eq!(t.apply(2,2,r.clone()).label(),"ignored old response");assert!(t.stale.is_none());
            assert_eq!(t.apply(n+3,old_key,r).label(),"interaction key predates retired window; refresh stats");
            assert_eq!(t.state,Some(fresh.clone()));assert_eq!(t.review.coins,0);assert!(t.stale.is_some());
            assert_eq!(t.apply(n+4,n+4,Response::Stats(fresh)).label(),"stats accepted");
            assert_eq!(t.apply(n+5,n+5,Response::Throw{hit:true,reward:10,left:1}).label(),"event accepted");
            assert_eq!(t.review.coins,10);assert_eq!(t.state.as_ref().unwrap().coins,264);
        }
    }
    #[test]fn changed_key_advances_recovery_boundary(){
        let mut t=seeded();let r=Response::Throw{hit:true,reward:10,left:1};
        assert_eq!(t.apply(3,2,r.clone()).label(),"event accepted");
        assert_eq!(t.apply(6,2,r.clone()).label(),"changed response; refresh stats");
        let s=t.state.clone().unwrap();
        assert_eq!(t.apply(5,5,Response::Stats(s.clone())).label(),"out of order; refresh stats");
        assert_eq!(t.apply(3,2,r).label(),"duplicate");assert!(t.stale.is_some());
        assert_eq!(t.apply(7,7,Response::Stats(s)).label(),"stats accepted");assert!(t.stale.is_none());
        assert_eq!(t.review.coins,0);
    }
    #[test]fn normal_rotation_preserves_review_and_current_key(){
        let mut t=seeded();
        assert_eq!(t.apply(2,2,Response::Throw{hit:true,reward:10,left:1}).label(),"event accepted");
        for id in 3..=MAX_SEEN as u64{t.apply(id,id,Response::Shop).label();}
        let n=MAX_SEEN as u64;let s=t.state.clone().unwrap();
        // A delayed but unseen stats key may be below the previous maximum
        // at the moment of rotation. Its exact duplicate is still recognized.
        let key=n-1;
        // Use a gap in interaction keys by rebuilding with larger message IDs.
        let mut delayed=seeded();
        for id in 2..=n{delayed.apply(id*2,id*2,Response::Shop).label();}
        let old=delayed.state.clone().unwrap();
        assert_eq!(delayed.apply(n*2+1,n*2-1,Response::Stats(old.clone())).label(),"stats accepted");
        assert_eq!(delayed.apply(n*2+1,n*2-1,Response::Stats(old)).label(),"duplicate");
        assert_eq!(delayed.seen_len(),1);assert!(delayed.stale.is_none());
        assert_eq!(t.apply(n+1,n+1,Response::Stats(s)).label(),"stats accepted");
        assert_eq!(t.reconciliation,"matched");assert_eq!(t.review.coins,10);
        assert_eq!(t.seen_len(),1);assert!(t.stale.is_none());
        assert!(key<t.retired_key_max);
    }
    #[test]fn update_classification_requires_context_and_body(){
        use UpdateDecision::*;
        for known in [false,true]{
            assert_eq!(classify_update(known,false,false,false),Ignore);
            assert_eq!(classify_update(known,false,true,false),Ignore);
            assert_eq!(classify_update(known,true,true,true),Route);
            assert_eq!(classify_update(known,true,false,true),if known{Uncertain}else{Ignore});
            assert_eq!(classify_update(known,true,true,false),if known{Uncertain}else{Ignore});
            assert_eq!(classify_update(known,true,false,false),if known{Uncertain}else{Ignore});
        }
    }
    #[test]fn partial_known_update_preserves_accounting(){
        let mut t=seeded();
        let r=Response::Throw{hit:true,reward:10,left:1};
        assert_eq!(t.apply(3,2,r.clone()).label(),"event accepted");
        assert!(t.knows_message(3));assert!(!t.knows_message(2));
        let s=t.state.clone().unwrap();
        assert!(!t.note_partial_update(999));assert!(!t.note_partial_update(0));
        assert!(t.stale.is_none());
        assert!(t.note_partial_update(3));
        assert_eq!(t.state,Some(s.clone()));assert_eq!(t.review.coins,10);
        assert_eq!(t.accepted,2);assert_eq!(t.rejected,1);
        assert_eq!(t.apply(3,2,r).label(),"duplicate");assert!(t.stale.is_some());
        assert_eq!(t.apply(4,4,Response::Stats(s)).label(),"stats accepted");
        assert!(t.stale.is_none());assert_eq!(t.review.coins,0);
        assert_eq!(t.last_rejection,Some("incomplete update to known response; refresh stats"));
    }
    #[test]fn complete_update_is_deduplicated_and_changed_result_is_not_reapplied(){
        let mut t=seeded();
        let r=Response::Throw{hit:true,reward:10,left:1};
        assert_eq!(t.apply(3,2,r.clone()).label(),"event accepted");
        assert_eq!(t.apply(3,2,r).label(),"duplicate");
        let s=t.state.clone();
        assert_eq!(t.apply(3,2,Response::Throw{hit:false,reward:3,left:1}).label(),"changed response; refresh stats");
        assert_eq!(t.state,s);assert_eq!(t.review.coins,10);
    }
    #[test]fn retired_messages_are_not_treated_as_known_partial_updates(){
        let mut t=full_window();let n=MAX_SEEN as u64;
        let s=t.state.clone().unwrap();
        assert_eq!(t.apply(n+1,n+1,Response::Stats(s)).label(),"stats accepted");
        assert!(!t.knows_message(2));assert!(!t.note_partial_update(2));
        assert!(t.knows_message(n+1));assert!(t.stale.is_none());assert_eq!(t.rejected,0);
    }
    #[test]fn restored_boundary_uses_newer_journal(){
        let mut t=Tracker::with_saved_boundary(Some(10),Some(12));
        let s=parse_stats(&fields()).unwrap();
        assert_eq!(t.apply(11,11,Response::Stats(s.clone())).label(),"ignored old response");
        assert_eq!(t.apply(12,12,Response::Stats(s.clone())).label(),"ignored old response");
        assert!(t.state.is_none());assert_eq!(t.seen_len(),0);assert!(t.stale.is_none());
        assert_eq!(t.apply(13,13,Response::Stats(s)).label(),"stats accepted");assert_eq!(t.segment,13);
    }
    #[test]fn restored_boundary_uses_newer_archive(){
        let mut t=Tracker::with_saved_boundary(Some(20),Some(18));
        assert!(t.predates_saved(19));assert!(t.predates_saved(20));assert!(!t.predates_saved(21));
        assert_eq!(t.apply(20,20,Response::Invalid("old")).label(),"ignored old response");
        assert_eq!(t.rejected,0);assert!(t.stale.is_none());assert!(t.state.is_none());
    }
    #[test]fn restored_boundary_survives_fresh_stats(){
        let mut t=Tracker::with_saved_boundary(Some(10),Some(12));
        let s=parse_stats(&fields()).unwrap();
        assert_eq!(t.apply(13,13,Response::Stats(s.clone())).label(),"stats accepted");
        assert_eq!(t.apply(12,12,Response::Throw{hit:true,reward:10,left:1}).label(),"ignored old response");
        assert_eq!(t.state,Some(s));assert_eq!(t.accepted,1);assert_eq!(t.rejected,0);assert!(t.stale.is_none());
        assert_eq!(t.apply(14,14,Response::Throw{hit:true,reward:10,left:1}).label(),"event accepted");
    }
    #[test]fn restored_boundary_missing_store_and_account_reset(){
        for (a,j) in [(Some(8),None),(None,Some(8)),(Some(8),Some(8))]{
            let t=Tracker::with_saved_boundary(a,j);
            assert!(t.predates_saved(8));assert!(!t.predates_saved(9));assert!(!t.predates_saved(0));
        }
        let t=Tracker::with_saved_boundary(None,None);assert!(!t.predates_saved(8));assert!(t.state.is_none());
        let mut t=Tracker::with_saved_boundary(Some(u64::MAX),None);
        assert_eq!(t.apply(u64::MAX,u64::MAX,Response::Invalid("old")).label(),"ignored old response");assert_eq!(t.rejected,0);
    }
    #[test]fn stats_owner_requires_exact_subject(){
        use StatsOwner::*;
        let me=123;
        for text in ["<@123>","<@!123>","  <@123>\n"]{
            assert_eq!(stats_owner(me,Some(text),&[]),Verified);
            assert_eq!(stats_owner(me,Some(text),&[Some(me)]),Verified);
        }
        for text in ["@123","<@&123>","<@123> <@456>","For <@123>","<@0>","<@>","<@+123>","<@18446744073709551616>","<@123> extra"]{
            assert_eq!(stats_owner(me,Some(text),&[]),Unverified);
        }
        assert_eq!(stats_owner(me,None,&[Some(me)]),Unverified);
        assert_eq!(stats_owner(0,Some("<@0>"),&[]),Unverified);
    }
    #[test]fn stats_owner_checks_foreign_and_conflicting_targets(){
        use StatsOwner::*;
        assert_eq!(stats_owner(123,Some("<@456>"),&[]),Foreign);
        assert_eq!(stats_owner(123,Some("<@456>"),&[Some(123)]),Foreign);
        assert_eq!(stats_owner(123,Some("<@123>"),&[Some(123),Some(456)]),Foreign);
        assert_eq!(stats_owner(123,Some("<@123>"),&[None]),Unverified);
        assert_eq!(stats_owner(123,Some("<@123>"),&[Some(0)]),Unverified);
        assert_eq!(stats_owner(123,None,&[Some(456)]),Foreign);
    }
    #[test]fn stats_title_requires_known_format(){
        for title in ["Snowball Stats","❄ Snowball Stats","❄️ Snowball Stats"]{assert!(stats_title(title));}
        for title in ["Not Snowball Stats","Snowball Stats extras","Upgrade Shop",""]{assert!(!stats_title(title));}
    }
    #[test]fn conflicting_known_stats_owner_never_mutates_observation(){
        let mut t=seeded();
        let before=t.state.clone();let segment=t.segment;
        assert!(!t.note_stats_owner_conflict(999));
        assert!(t.stale.is_none());
        assert!(t.note_stats_owner_conflict(1));
        assert_eq!(t.state,before);assert_eq!(t.segment,segment);
        assert_eq!(t.accepted,1);assert_eq!(t.rejected,1);
        assert_eq!(t.last_rejection,Some("owner of known stats response no longer verified; refresh stats"));
        let fresh=before.unwrap();
        assert_eq!(t.apply(2,2,Response::Stats(fresh)).label(),"stats accepted");assert!(t.stale.is_none());
    }
    #[test]fn formatted_upgrades(){
        let mut f=fields();
        f[0].1="**2/20**".into();
        f[1].1="**164** 🪙".into();
        f[8].1="🎒 **Bigger Pockets:** Lv 5/10\n🪣 Snow Shovel: Lv 3/5 · 🎯 Aim Training: Lv 1/10\n- Warm Mittens: Lv 0/5".into();
        let s=parse_stats(&f).unwrap();
        assert_eq!((s.capacity,s.coins,s.upgrades[0]),(20,164,(5,10)));
    }
    fn purchase_shop(t:&Tracker)->crate::economy::Shop{
        use crate::economy::{Shop,Offer};
        let s=t.state.as_ref().unwrap();
        Shop{coins:s.coins,levels:s.upgrades,current:[s.capacity,4,s.chance,s.cooldown],
             offers:vec![Offer{index:0,value:11,cost:30},Offer{index:1,value:5,cost:175},
                         Offer{index:2,value:58,cost:40},Offer{index:3,value:26,cost:40}]}
    }
    #[test]fn purchase_grammar(){
        assert_eq!(parse_content("upgrade","🎒 **Bigger Pockets** is now level 5! 17 max snowballs → **20 max snowballs**. You have 164 🪙 left."),
            Response::Purchase(Purchase{index:0,level:5,from:17,to:20,balance:164}));
        assert_eq!(parse_content("upgrade","🧤 **Warm Mittens** is now level 1! 30s collect cooldown → **26s collect cooldown**. You have 466 🪙 left."),
            Response::Purchase(Purchase{index:3,level:1,from:30,to:26,balance:466}));
        for text in ["Aim Training is now level 2! 54% hit chance → 101% hit chance. You have 214 🪙 left.",
            "Aim Training is now level 2! 54% hit chance → 58% hit chance. You have 214 🪙 left. extra",
            "not Aim Training is now level 2! 54% hit chance → 58% hit chance. You have 214 🪙 left.",
            "Warm Mittens is now level 1! 30s collect cooldown → 35s collect cooldown. You have 214 🪙 left.",
            "You do not have enough coins."]{
            assert!(matches!(parse_content("upgrade",text),Response::Invalid(_)));
        }
    }
    #[test]fn purchases_update_each_effect_and_preserve_counts(){
        for (index,level,from,to,balance) in [(0,2,8,11,224),(1,4,4,5,79),(2,2,54,58,214),(3,1,30,26,214)]{
            let mut t=seeded();let q=purchase_shop(&t);let before=t.state.clone().unwrap();
            let r=Response::Purchase(Purchase{index,level,from,to,balance});
            assert_eq!(t.apply_with_shop(2,2,r.clone(),Some(&q)).label(),"event accepted");
            let mut expected=before.clone();expected.coins=balance;expected.upgrades[index].0=level;
            match index{0=>expected.capacity=to,2=>expected.chance=to,3=>expected.cooldown=to,_=>{}}
            assert_eq!(t.state,Some(expected.clone()));
            assert_eq!(t.review.spent,u64::from(before.coins-balance));assert_eq!(t.review.coins,0);
            assert_eq!(t.apply(2,2,r).label(),"duplicate");
            assert_eq!(t.apply(3,3,Response::Stats(expected)).label(),"stats accepted");assert_eq!(t.reconciliation,"matched");
            assert_eq!(t.review.spent,u64::from(before.coins-balance));
        }
    }
    #[test]fn purchase_rejects_missing_or_mismatched_evidence(){
        let good=Purchase{index:2,level:2,from:54,to:58,balance:214};
        for p in [Purchase{level:3,..good},Purchase{from:50,..good},Purchase{to:62,..good},
                  Purchase{balance:215,..good},Purchase{index:9,..good}]{
            let mut t=seeded();let q=purchase_shop(&t);let before=t.state.clone();
            assert_ne!(t.apply_with_shop(2,2,Response::Purchase(p),Some(&q)).label(),"event accepted");
            assert_eq!(t.state,before);assert_eq!(t.review.spent,0);assert!(t.stale.is_some());
        }
        let mut t=seeded();let before=t.state.clone();
        assert_ne!(t.apply(2,2,Response::Purchase(good)).label(),"event accepted");assert_eq!(t.state,before);
        let mut t=seeded();let q=purchase_shop(&t);t.apply(2,2,Response::Invalid("unknown")).label();
        assert_ne!(t.apply_with_shop(3,3,Response::Purchase(good),Some(&q)).label(),"event accepted");
    }
    #[test]fn purchase_balance_after_throw_and_mixed_chance(){
        let mut t=seeded();let q=purchase_shop(&t);
        assert_eq!(t.apply(2,2,Response::Throw{hit:true,reward:10,left:1}).label(),"event accepted");
        assert_eq!(t.apply_with_shop(3,3,Response::Purchase(Purchase{index:2,level:2,from:54,to:58,balance:224}),Some(&q)).label(),"event accepted");
        assert_eq!(t.apply(4,4,Response::Throw{hit:false,reward:3,left:0}).label(),"event accepted");
        assert_eq!(t.state.as_ref().unwrap().coins,227);assert_eq!(t.review.coins,13);assert_eq!(t.review.spent,40);
        assert_eq!(t.review.throw_chance,Some(54));assert!(t.review.mixed_chance);
    }
    #[test]fn segment_counts_non_throw_actions_and_flow(){
        let mut t=seeded();
        assert_eq!(t.review.opening_balance,254);
        assert_eq!(t.apply(2,2,Response::Collect{gained:4,left:6,capacity:8}).label(),"event accepted");
        assert_eq!(t.apply(3,3,Response::Cooldown).label(),"cooldown; unchanged");
        let q=purchase_shop(&t);
        let purchase=Response::Purchase(Purchase{index:2,level:2,from:54,to:58,balance:214});
        assert_eq!(t.apply_with_shop(4,4,purchase.clone(),Some(&q)).label(),"event accepted");
        assert_eq!(t.apply(4,4,purchase).label(),"duplicate");
        assert_eq!((t.review.collections,t.review.collected,t.review.purchases,t.review.throws()),(1,4,1,0));
        assert_eq!(t.review.net(),-40);assert_eq!(t.review.mean_listed_chance(),None);
        assert_eq!(i128::from(t.state.as_ref().unwrap().coins)-i128::from(t.review.opening_balance),t.review.net());
    }
    #[test]fn segment_matching_stats_preserves_counters(){
        let mut t=seeded();
        assert_eq!(t.apply(2,2,Response::Collect{gained:4,left:6,capacity:8}).label(),"event accepted");
        assert_eq!(t.apply(3,3,Response::Throw{hit:true,reward:10,left:5}).label(),"event accepted");
        let mut fresh=t.state.clone().unwrap();fresh.times_hit+=1;
        assert_eq!(t.apply(4,4,Response::Stats(fresh)).label(),"stats accepted");
        assert_eq!(t.segment,1);assert_eq!(t.review.collected,4);assert_eq!(t.review.throws(),1);
        assert_eq!(t.review.opening_balance,254);assert_eq!(t.review.net(),10);
        assert_eq!(t.review.mean_listed_chance(),Some(54.0));
    }
    #[test]fn segment_recovery_and_mismatch_reset_all_counters(){
        for stale in [false,true]{
            let mut t=seeded();
            assert_eq!(t.apply(2,2,Response::Collect{gained:4,left:6,capacity:8}).label(),"event accepted");
            let mut fresh=t.state.clone().unwrap();
            if stale{t.apply(3,3,Response::Invalid("unknown")).label();}else{fresh.coins+=1;}
            let opening=fresh.coins;
            assert_eq!(t.apply(4,4,Response::Stats(fresh)).label(),"stats accepted");
            assert_eq!(t.segment,4);assert_eq!(t.review.opening_balance,opening);
            assert_eq!((t.review.collections,t.review.collected,t.review.purchases,t.review.throws(),t.review.net()),(0,0,0,0,0));
            assert_eq!(t.review.mean_listed_chance(),None);
        }
    }
    #[test]fn segment_mean_chance_weights_actual_throws_not_upgrades(){
        let mut t=seeded();let q=purchase_shop(&t);
        assert_eq!(t.apply(2,2,Response::Throw{hit:true,reward:10,left:1}).label(),"event accepted");
        assert_eq!(t.apply_with_shop(3,3,Response::Purchase(Purchase{index:2,level:2,from:54,to:58,balance:224}),Some(&q)).label(),"event accepted");
        assert_eq!(t.review.mean_listed_chance(),Some(54.0));
        assert_eq!(t.apply(4,4,Response::Throw{hit:false,reward:3,left:0}).label(),"event accepted");
        assert_eq!(t.review.mean_listed_chance(),Some(56.0));assert!(t.review.mixed_chance);
        assert_eq!(t.review.net(),-27);assert_eq!(t.review.purchases,1);
    }
    #[test]fn last_rejection_survives_recovery(){
        let mut t=seeded();
        assert_eq!(t.last_rejection,None);
        t.apply(2,2,Response::Invalid("first rejection")).label();
        t.apply(3,3,Response::Stats(parse_stats(&fields()).unwrap())).label();
        assert!(t.stale.is_none());
        assert_eq!(t.view().last_rejection,Some("first rejection"));
        t.apply(4,4,Response::Invalid("second rejection")).label();
        assert_eq!(t.view().last_rejection,Some("second rejection"));
        assert_eq!(Tracker::default().last_rejection,None);
    }
    #[test]fn precise_field_errors(){
        let mut f=fields();f[1].1="oops".into();
        assert_eq!(parse_stats(&f),Err("Coins"));
        let mut f=fields();f[8].1=f[8].1.replace("Lv 3/5","Lv 6/5");
        assert_eq!(parse_stats(&f),Err("Snow Shovel"));
        let mut f=fields();f[8].1=f[8].1.replace("Lv 3/5","Lv 3/5.2");
        assert_eq!(parse_stats(&f),Err("Snow Shovel"));
        let mut f=fields();f.push(f[0].clone());
        assert_eq!(parse_stats(&f),Err("Snowballs"));
    }

}
