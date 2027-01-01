import { Catalogue, Keeper } from "./keeper";
import type { SpecimenId } from "./keeper";
import { beasts } from "./bestiary";
import type { MonsterName } from "./bestiary";
import { data } from "./data";

function ok(v:unknown,why:string):asserts v {if(!v)throw Error(why)}
function blocked(fn:()=>unknown){let b=false;try{fn()}catch{b=true}ok(b,"Invalid command was accepted")}
const c=new Catalogue(beasts);
const rev=new Catalogue({...beasts,chapter_power:[...beasts.chapter_power].reverse(),keeper_slot:[...beasts.keeper_slot].reverse()});
const count={Chapter:0,Proposal:0,Visit:0,Unavailable:0};
const all=beasts.monsters;
const person=new Map(data.person.map(x=>[x.class_type,x]));
for(const a of all){
  ok(person.get(a.ward_class)?.person_id===a.person_id,"Dangling class");
  for(const b of all){
    const u=c.query(a.name,b.name),v=rev.query(b.name,a.name);
    ok(JSON.stringify(u)===JSON.stringify(v),"Direction or file order changed result");
    count[u.kind]++;
  }
}
ok(count.Chapter===10&&count.Proposal===92&&count.Visit===16&&count.Unavailable===6282,"Pair coverage");
for(const x of beasts.monster_response){
  const base=31;
  ok(c.resolve(x.name,x.move_element,base)===(x.shift>0?46:x.shift<0?20:31),"Dual resolution");
}
ok(c.resolve("Fleece wolf","Fire",30)===30&&c.resolve("Fern snail","Fire",30)===45,"Field guide");
const w=new Keeper(c);
const a=w.field("Lamp louse"),b=w.field("Fern snail",1);
blocked(()=>w.field("Lantern snail"));
blocked(()=>w.field("Aster"));
blocked(()=>w.preview(a,b));
w.built=true;
blocked(()=>w.preview(a,a));
const cancel=w.preview(a,b);
w.cancel(cancel.ticket);blocked(()=>w.commit(cancel.ticket));
const t=w.preview(a,b),t2=w.preview(b,a);
w.fit(a,"lw_nella");
blocked(()=>w.commit(t.ticket));
w.fit(a,null);
blocked(()=>w.commit(t.ticket,-1,0));
blocked(()=>w.commit(t.ticket,0,5));
ok(w.get(a).name==="Lamp louse"&&w.get(b).talent==="Mend","Failed preview damaged stock");
const child=w.commit(t.ticket,0,0);
ok(child.id!==undefined&&w.get(child.id).name==="Lantern snail"&&w.get(child.id).talent==="Mend","Wrong slot");
blocked(()=>w.commit(t2.ticket));blocked(()=>w.commit(t.ticket));blocked(()=>w.get(b));
const next=w.field("Lamp louse");
const z=w.commit(w.preview(child.id,next).ticket,0,1);
ok(z.id!==undefined&&w.get(z.id).name==="Brass moth","Re-use");
ok(w.active===1&&w.discoveries===4&&w.seen("Lantern snail"),"Discovery outlasts stock");
ok(w.record(z.id)?.parents[0].id===child.id&&w.record(child.id)?.parents[0].id===a,"Parent chain lost");
blocked(()=>w.preview(w.field("Reedhopper"),w.field("Dew skimmer")));
let paths=0,draws=0;
for(const l of beasts.monster_lineage){
  const x=new Keeper(c,true); x.built=true;
  function raise(name:MonsterName):SpecimenId{
    const row=c.at(name);
    if(row.tier==="Root")return x.field(name);
    const v=beasts.monster_lineage.find(y=>y.name===name);ok(v,"Missing route");
    const first=raise(v.source_a),second=raise(v.source_b);
    const y=x.preview(first,second);
    ok(y.result.kind!=="Visit","Visitor as parent");
    const result=x.commit(y.ticket,y.result.slots.indexOf(name));
    ok(result.id!==undefined&&x.get(result.id).name===name,"Wrong route");
    return result.id;
  }
  if(l.path==="Visit"){
    const u=raise(l.source_a),v=raise(l.source_b);
    const out=x.commit(x.preview(u,v).ticket);
    ok(out.visit===l.name&&x.active===2&&x.seen(l.name),"Witnesses must remain");
    blocked(()=>x.preview(v,u));
  }else{
    const id=raise(l.name);
    ok(x.active===1&&x.get(id).name===l.name,"Unexpected final stock");
  }
  paths++;
}
for(const r of beasts.keeper_slot.filter(x=>beasts.keeper_rule.some(y=>y.source==="Chapter"&&y.parent_a===x.parent_a&&y.parent_b===x.parent_b))){
  for(const power of beasts.chapter_power.filter(p=>p.name===r.offspring)){
    const test=new Keeper(c); test.built=true;
    const specimen=(name:MonsterName)=>{
      if(name!=="Lantern snail")return test.field(name);
      const pk=test.preview(test.field("Lamp louse"),test.field("Fern snail"));
      const birth=test.commit(pk.ticket);ok(birth.id!==undefined,"No issue");return birth.id;
    };
    const offer=test.preview(specimen(r.parent_b),specimen(r.parent_a));
    const result=test.commit(offer.ticket,r.slot-1,power.slot-1);
    ok(result.id!==undefined&&test.get(result.id).name===r.offspring&&test.get(result.id).talent===power.talent,"Wrong talent");
    draws++;
  }
}
console.log("Keeper checks",count,paths,"routes",draws,"chapter slot combinations",beasts.monster_response.length,"matchups");
