/* Read-only inspection of the generated reference. No runtime saves. */
const path=require("node:path");
const root=path.resolve(process.argv[2]||"edition","ecs","compiled");
const {Ward}=require(path.join(root,"ecs.js"));
const {data}=require(path.join(root,"data.js"));
const assert=require('node:assert/strict');
const ready=(w,id)=>Object.assign(w.state(id),{available:true,met:true,talks:1,trust:2,roadSaved:true,requestDone:true});
const join=(w,id)=>{ready(w,id);w.recruit(id)};
const flags={shared_clear:'Ranger',stall_built:'Rogue',dial_read:'Mage'};
const people=['lw_perrin','lw_rill','lw_ysra'];
const perm=xs=>xs.length?xs.flatMap(x=>perm(xs.filter(y=>y!==x)).map(t=>[x,...t])):[[]];
const trace={histories:0,chapterEvents:0,practiceBeforeRejected:0,practiceAfterAccepted:0,replayedEvents:0,noRecruitSideEffects:0,SelaBlocked:0,SelaRecruited:0};
assert.throws(()=>new Ward(data).recordChapter('shared_clear'),/first companion/);
for(const starter of ['lw_venn','lw_nella'])for(const order of perm(Object.keys(flags)))for(let mask=0;mask<8;mask++){
 const w=new Ward(data);join(w,starter);
 for(const [i,id] of people.entries())if(mask&(1<<i)) join(w,id);
 ready(w,'lw_sela');const done=new Set();
 for(const e of order){
  const j=flags[e];const n=w.progress().recruits;
  assert.equal(w.proficiency.has(j),false);
  assert.throws(()=>w.practice(j),/Discover before/);trace.practiceBeforeRejected++;
  w.recordChapter(e);done.add(e);trace.chapterEvents++;
  assert.equal(w.proficiency.get(j),0);w.practice(j);assert.equal(w.proficiency.get(j),1);trace.practiceAfterAccepted++;
  w.recordChapter(e);assert.equal(w.proficiency.get(j),1);trace.replayedEvents++;
  assert.equal(n,w.progress().recruits);trace.noRecruitSideEffects++;
  if(!done.has('shared_clear')||!done.has('stall_built')){assert.throws(()=>w.recruit('lw_sela'));trace.SelaBlocked++}
 }
 w.recruit('lw_sela');assert(w.state('lw_sela').joined);trace.SelaRecruited++;
 trace.histories++;
}
assert.equal(trace.histories,96);
for (const k of ["chapterEvents","practiceBeforeRejected","practiceAfterAccepted","replayedEvents","noRecruitSideEffects"])
  assert.equal(trace[k],288);
assert.equal(trace.SelaRecruited,96);
assert.equal(trace.SelaBlocked,160);
console.log("Recruitment checks",JSON.stringify(trace));
