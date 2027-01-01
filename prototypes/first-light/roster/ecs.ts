/** Small, executable reference model. Stable save keys are deliberately distinct from slots. */
import type { ClassType, PersonId, StatId, FlatRow, BaseStats, Person, Story, DailyLife,
  DesignCues, Adventurer, ClassRow, Study, Bond, PairRule, Outcome } from "./types";

type Entity = number & { readonly slot: unique symbol };
export type Tables = {
  person: readonly Person[], story: readonly Story[], daily_life: readonly DailyLife[],
  design_cues: readonly DesignCues[], adventurer: readonly Adventurer[], class: readonly ClassRow[],
  base_stats: readonly BaseStats[], study: readonly Study[], bond: readonly Bond[],
  pair_rule: readonly PairRule[], outcome: readonly Outcome[], roster: readonly FlatRow[]
};
export type Flags = { met: boolean, joined: boolean, talks: number, trust: number,
  requestDone: boolean, available: boolean, roadSaved: boolean };
export type Rolls = readonly [number,number,number,number,number];
type Arrival = { id: string, specialist: PersonId, equipped: ClassType, partner: ClassType,
  due: number, choices: readonly ClassType[], result?: ClassType, rolls?: Rolls, welcomed: boolean };
type Source = "family" | "guided";
function need<T>(value:T|undefined, msg:string):T {
  if(value===undefined) throw new Error(msg);
  return value;
}
function requireState(ok:boolean, msg:string): void {
  if (!ok) throw new Error(msg);
}
const key=(a:ClassType,b:ClassType)=>a<=b?a+"|"+b:b+"|"+a;
export class Ward {
  readonly slots = new Map<PersonId,Entity>();
  readonly identity = new Map<Entity,Person>();
  readonly story = new Map<Entity,Story>();
  readonly life = new Map<Entity,DailyLife>();
  readonly cues = new Map<Entity,DesignCues>();
  readonly d20 = new Map<Entity,Adventurer>();
  readonly bonds = new Map<Entity,Bond[]>();
  readonly social = new Map<Entity,Flags>();
  readonly jobs = new Map<ClassType,ClassRow>();
  readonly training = new Map<ClassType,Study>();
  readonly stats = new Map<StatId,BaseStats>();
  readonly rules = new Map<string,PairRule>();
  readonly pools = new Map<string,ClassType[]>();
  readonly proficiency = new Map<ClassType,number>([["Warrior",3]]);
  readonly arrivals = new Map<string,Arrival>();
  equipped:ClassType="Warrior";
  first?:PersonId;
  private proof=false;
  private stall=false;
  /** The campaign adapter reports only confirmed changes. Repeat notifications are safe. */
  recordChapter(event: "shared_clear" | "stall_built" | "dial_read"){
    switch(event){
      case "shared_clear":
        requireState(this.first!==undefined,"No first companion");
        this.proof=true;
        this.discover("Ranger");
        break;
      case "stall_built":
        this.stall=true;
        this.discover("Rogue");
        break;
      case "dial_read":
        this.discover("Mage");
        break;
    }
  }
  bedroom=false;
  constructor(data:Tables){
    for(const p of data.person) {
      requireState(!this.slots.has(p.person_id),"Duplicate person");
      const e=this.slots.size as Entity;
      this.slots.set(p.person_id,e);
      this.identity.set(e,p);
      this.social.set(e,{available:false,roadSaved:false,requestDone:false,joined:false,met:false,trust:0,talks:0});
      this.bonds.set(e,[]);
    }
    for(const c of data.story)this.story.set(this.entity(c.person_id),c);
    for(const c of data.daily_life)this.life.set(this.entity(c.person_id),c);
    for(const c of data.design_cues)this.cues.set(this.entity(c.person_id),c);
    for(const c of data.adventurer)this.d20.set(this.entity(c.person_id),c);
    for(const c of data.bond){
      this.entity(c.target_id);
      this.bonds.get(this.entity(c.source_id))!.push(c);
    }
    for(const links of this.bonds.values()){
      links.sort((a,b)=>a.slot-b.slot);
      requireState(links.length===2&&links[0]?.slot===1&&links[1]?.slot===2,"Expected both story slots");
    }
    for(const j of data.class)this.jobs.set(j.class_type,j);
    for(const j of data.study)this.training.set(j.class_type,j);
    for(const s of data.base_stats)this.stats.set(s.stat_id,s);
    for(const p of data.pair_rule)this.rules.set(key(p.class_a,p.class_b),p);
    for(const p of [...data.outcome].sort((a,b)=>a.ordinal-b.ordinal)){
      const k=key(p.class_a,p.class_b);
      const values=this.pools.get(k)??[];
      requireState(p.ordinal===values.length+1&&p.weight===1,"This edition uses ordered, equal weights");
      values.push(p.result_class);
      this.pools.set(k,values);
    }
  }
  entity(id:PersonId):Entity {return need(this.slots.get(id),"Unknown person")}
  state(id:PersonId):Flags {return this.social.get(this.entity(id))!}
  jobOf(id:PersonId):ClassType {return this.identity.get(this.entity(id))!.class_type}
  pair(a:ClassType,b:ClassType):PairRule {return need(this.rules.get(key(a,b)),"Unknown pair")}
  /** Example query joining a person, shared class and stats. No progression writes. */
  atLevel(id:PersonId,level:number) {
    requireState(Number.isInteger(level)&&level>=0&&level<=60,"Level outside 0–60");
    const e=this.entity(id);
    const job=this.jobs.get(this.jobOf(id))!;
    const s=this.stats.get(job.stat_id)!;
    const speed=s.speed+level*s.gain_speed;
    return {who:this.identity.get(e)!,job,hp:s.hp+level*s.gain_hp,mp:s.mp+level*s.gain_mp,
      speed,physical:s.physical+level*s.gain_physical,magick:s.magick+level*s.gain_magick,
      ticks:Math.max(48,170-5*speed),d20:this.d20.get(e)!,links:this.bonds.get(e)!};
  }
  private discover(k:ClassType) {if(!this.proficiency.has(k))this.proficiency.set(k,0)}
  mastered(k:ClassType){return this.proficiency.get(k)===3}
  studyPair(a:ClassType,b:ClassType){
    requireState(this.mastered(a)&&this.mastered(b),"Master both disciplines first");
    const result=this.pair(a,b).study_result;
    if(result!==null)this.discover(result);
    return result;
  }
  practice(k:ClassType,counter=false){
    const n=need(this.proficiency.get(k),"Discover before studying");
    requireState(n<3,"Already mastered");
    this.proficiency.set(k,Math.min(3,n+(counter?2:1)));
  }
  switchTo(k:ClassType){
    requireState(this.mastered(k),"Practice before switching");
    this.equipped=k;
  }
  recruit(id:PersonId){
    const f=this.state(id),p=this.identity.get(this.entity(id))!;
    requireState(f.available&&f.met&&f.talks>=1&&f.trust>=2&&!f.joined,"Check availability, talk and trust");
    if(p.origin==="Resident"){
      if(id==="lw_sela")requireState(this.stall,"Build the stall first");
      if(id==="lw_sela"||this.first!==undefined)requireState(this.proof,"Clear floor one together");
      if(!this.first)this.first=id;
      this.discover(p.class_type);
    }else{
      requireState(f.requestDone&&f.roadSaved,"Complete request on a saved road");
      // The two new root teachers finish their personal lessons at recruitment.
      if(p.class_type==="Monk"||p.class_type==="Druid")this.discover(p.class_type);
    }
    f.joined=true;
  }
  /** The caller supplies confirmed consent and a monotone clock in seconds. */
  invite(id:string,partner:PersonId,now:number,mode:Source,consent:boolean){
    const f=this.state(partner),a=this.equipped,b=this.jobOf(partner);
    requireState(consent&&this.bedroom&&f.available&&f.met&&f.joined&&f.trust===6,"Family conditions unmet");
    requireState(!this.arrivals.has(id)&&![...this.arrivals.values()].some(x=>x.specialist===partner&&!x.welcomed),"Outstanding arrival or duplicate ID");
    let choices=[...this.pools.get(key(a,b))!];
    if(mode==="guided"){
      const s=this.pair(a,b).guided_result;
      if(!s||!this.mastered(a)||!this.mastered(b))throw new Error("No mastered signature");
      choices=[s];
    }
    this.arrivals.set(id,{id,specialist:partner,equipped:a,partner:b,due:now+600,choices,welcomed:false});
  }
  /** Inject the pool index and five independent percentile draws, generated by a caller. */
  arrive(id:string,now:number,pick:number,rolls:Rolls){
    const a=need(this.arrivals.get(id),"No invitation");
    requireState(!a.result&&now>=a.due,"Premature or repeated settlement");
    requireState(Number.isInteger(pick)&&pick>=0&&pick<a.choices.length&&rolls.length===5&&
      rolls.every(t=>Number.isInteger(t)&&t>=1&&t<=100),"Invalid draw");
    a.result=a.choices[pick]!;
    a.rolls=[...rolls];
    this.discover(a.result);
    return a.result;
  }
  welcome(id:string){
    const a=need(this.arrivals.get(id),"No invitation");
    requireState(!!a.result&&!a.welcomed,"No pending welcome");
    a.welcomed=true;
  }
  progress(){
    return {recruits:[...this.social.values()].filter(s=>s.joined).length,discovered:this.proficiency.size,
      mastered:[...this.proficiency.values()].filter(n=>n===3).length,arrivals:[...this.arrivals.values()].filter(a=>a.result).length};
  }
}
