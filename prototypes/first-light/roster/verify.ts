import { Ward } from "./ecs";
import { data } from "./data";
import type { PersonId } from "./types";
const assert=(v:boolean,reason:string)=>{if(!v)throw new Error(reason)};
function forbid(op:()=>unknown) {let failed=false;try{op()}catch{failed=true}assert(failed,"Expected rejection")}
const world=new Ward(data);
const permuted=new Ward({...data,person:[...data.person].reverse(),bond:[...data.bond].reverse(),
  outcome:[...data.outcome].reverse(),class:[...data.class].reverse(),base_stats:[...data.base_stats].reverse()});
for(const p of data.person){
  const f=world.atLevel(p.person_id,13),g=permuted.atLevel(p.person_id,13);
  assert(f.who===g.who&&f.job===g.job&&f.hp===g.hp&&f.links.every((b,i)=>b===g.links[i]),"Unstable after sorting");
}
for(const [pair,outcomes] of world.pools){
  assert(JSON.stringify(outcomes)===JSON.stringify(permuted.pools.get(pair)),"Unstable pool order");
}
let paths=0;
for(const r of data.roster){
  const f=world.atLevel(r.person_id,0);
  assert(f.who.name===r.name&&f.links.length===2&&f.job.stat_id===r.stat_id&&f.d20.d20_hp===r.d20_hp,"Foreign key");
  for(let l=0;l<=60;++l){
    const v=world.atLevel(r.person_id,l);
    assert(v.hp===r.hp+l*r.gain_hp&&v.mp===r.mp+l*r.gain_mp&&v.physical===r.physical+l*r.gain_physical&&
      v.magick===r.magick+l*r.gain_magick&&v.speed===r.speed+l*r.gain_speed&&v.ticks===Math.max(48,170-5*v.speed),"Stats");
  }
  for(const t of data.roster){
    assert(world.pair(r.class_type,t.class_type)===world.pair(t.class_type,r.class_type),"Asymmetric");
    paths++;
  }
}
forbid(()=>world.atLevel("lw_nella",-1));
forbid(()=>world.atLevel("lw_venn",61));
assert(world.slots.size===36&&world.rules.size===666&&paths===1296,"Coverage");
const ready=(w:Ward,p:PersonId)=>Object.assign(w.state(p),{met:true,available:true,talks:1,trust:2,roadSaved:true,requestDone:true});
const ungated=new Ward(data);
forbid(()=>ungated.recordChapter("shared_clear"));
for(const id of ["lw_perrin","lw_rill","lw_ysra"] as const){ready(ungated,id);ungated.recruit(id)}
assert(ungated.progress().discovered===1,"Worker recruitment bypassed a chapter flag");
for(const first of ["lw_nella","lw_venn"] as const){
  const w=new Ward(data);
  const second=first==="lw_venn"?"lw_nella":"lw_venn";
  for(const p of data.person)ready(w,p.person_id);
  w.recruit(first);
  forbid(()=>w.recruit(second));
  forbid(()=>w.recruit("lw_sela"));
  forbid(()=>w.practice("Ranger"));
  w.recordChapter("shared_clear");
  forbid(()=>w.recruit("lw_sela"));
  w.practice("Ranger");
  w.recordChapter("shared_clear");
  assert(w.proficiency.get("Ranger")===1,"Proof must preserve earlier practice");
  forbid(()=>w.practice("Rogue"));
  w.recordChapter("stall_built");
  w.practice("Rogue");
  forbid(()=>w.practice("Mage"));
  w.recordChapter("dial_read");
  w.practice("Mage");
  assert(w.progress().recruits===1,"Chapter events must not recruit workers");
  for(const p of data.person)if(p.person_id!==first)w.recruit(p.person_id);
  assert(w.progress().recruits===36&&w.progress().arrivals===0&&w.progress().discovered===8,"Independent recruitment");
  forbid(()=>w.studyPair("Warrior","Cleric"));
  for(const r of data.roster){
    if(r.parent_a!==null&&r.parent_b!==null){
      assert(w.studyPair(r.parent_b,r.parent_a)===r.class_type,"Recipe");
    }
    if(!w.mastered(r.class_type))w.practice(r.class_type,true);
    if(!w.mastered(r.class_type))w.practice(r.class_type);
  }
  assert(w.progress().mastered===36&&w.equipped==="Warrior","No forced switch");
}
for(const p of ["lw_nella","lw_venn","lw_sela"] as const)ready(world,p);
world.recruit("lw_nella");
world.recordChapter("shared_clear");
world.recordChapter("stall_built");
world.recruit("lw_venn");
world.recruit("lw_sela");
world.bedroom=true;
forbid(()=>world.invite("early","lw_nella",100,"family",true));
world.state("lw_nella").trust=6;
world.state("lw_venn").trust=6;
world.state("lw_sela").trust=6;
forbid(()=>world.invite("no","lw_nella",100,"family",false));
world.invite("a","lw_nella",100,"family",true);
forbid(()=>world.invite("dup","lw_nella",101,"family",true));
forbid(()=>world.arrive("a",699,0,[1,2,3,4,5]));
forbid(()=>world.arrive("a",700,0,[1,2,3,4,101]));
assert(world.arrive("a",700,0,[1,51,76,91,99])==="Bard","First birth");
forbid(()=>world.arrive("a",700,0,[1,51,76,91,99]));
world.welcome("a");
forbid(()=>world.welcome("a"));
world.practice("Bard",true);
forbid(()=>world.switchTo("Bard"));
world.invite("b","lw_nella",701,"family",true);
world.practice("Bard");
world.switchTo("Bard");
world.invite("c","lw_venn",702,"family",true);
world.switchTo("Warrior");
assert(world.arrive("b",1301,0,[50,75,90,98,100])==="Bard"&&world.mastered("Bard"),"Repeat must preserve mastery");
assert(world.arrive("c",1302,0,[8,60,80,91,100])==="Paladin","Frozen parents");
assert(world.progress().recruits===3&&world.progress().arrivals===3&&world.progress().discovered===7,"Separate counts");
assert(world.pair("Warrior","Mage").study_result==="Spellblade"&&world.pair("Mage","Warrior").rule_kind==="Chapter","Two pathways");
world.recordChapter("dial_read");
world.practice("Mage",true);
world.practice("Mage");
world.switchTo("Mage");
world.invite("d","lw_sela",1303,"guided",true);
assert(world.arrive("d",1903,0,[1,1,1,1,1])==="Spellblade","Guided route");
console.log("ECS verified. 2,196 stat profiles, 1,296 orientations, both first recruits, 36 recruits, 36 masteries, repeated and guided arrivals.");
