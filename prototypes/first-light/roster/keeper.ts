/** Proposal-only ECS projection. Stable creature names and individual IDs are separate. */
import type { Bestiary, MonsterName, MonsterRow, Talent, Element, RecipeKind } from "./bestiary";
import type { PersonId } from "./types";

type Handle = number & {readonly entity: unique symbol};
export type SpecimenId = number & {readonly specimen: unique symbol};
export type Stock = Readonly<{id: SpecimenId; name: MonsterName; talent: Talent | null}>;
export type LedgerEntry = Readonly<{parents: readonly [Stock,Stock]; child: Stock}>;
export type Pair =
  | {kind:"Unavailable"}
  | {kind:"Visit"; guest:MonsterName}
  | {kind:RecipeKind; slots:readonly MonsterName[]};
type Ticket = number & {readonly offer: unique symbol};
const key=(a:MonsterName,b:MonsterName)=>[a,b].sort().join("|");
function ensure(v:unknown,why:string):asserts v {
  if(!v) throw Error(why);
}
function draw<T>(bank:readonly T[],position:number):T {
  const v=bank[position];
  if(!Number.isSafeInteger(position)||v===undefined) throw Error("No such draw slot");
  return v;
}

/** Shared content. A slot is an ordered occurrence, including duplicate species. */
export class Catalogue {
  private readonly species=new Map<MonsterName,MonsterRow>();
  private readonly pairs=new Map<string,Pair>();
  private readonly talents=new Map<MonsterName,Talent[]>();
  private readonly shifts=new Map<string,number>();
  constructor(d:Bestiary) {
    for(const x of d.monsters)this.species.set(x.name,x);
    for(const r of d.keeper_rule){
      const slots=d.keeper_slot.filter(s=>s.parent_a===r.parent_a&&s.parent_b===r.parent_b)
        .sort((a,b)=>a.slot-b.slot).map(s=>s.offspring);
      ensure(slots.length>0,"Empty draw");
      this.pairs.set(key(r.parent_a,r.parent_b),{kind:r.source,slots:Object.freeze(slots)});
    }
    for(const r of d.monster_lineage)if(r.path==="Visit"){
      const k=key(r.source_a,r.source_b);
      ensure(!this.pairs.has(k),"Visit collides with a cross");
      this.pairs.set(k,{kind:"Visit",guest:r.name});
    }
    for(const p of [...d.chapter_power].sort((a,b)=>a.slot-b.slot)){
      const v=this.talents.get(p.name)??[];
      v.push(p.talent);
      this.talents.set(p.name,v);
    }
    for(const p of d.monster_response)this.shifts.set(p.name+"|"+p.move_element,p.shift);
  }
  at(name:MonsterName):MonsterRow{
    const m=this.species.get(name); ensure(m,"No such subject"); return m;
  }
  query(a:MonsterName,b:MonsterName):Pair{
    const q=this.pairs.get(key(a,b)); return q?{...q}:{kind:"Unavailable"};
  }
  select(name:MonsterName,slot:number):Talent|null{
    const powers=this.talents.get(name);
    if(!powers){ensure(slot===0,"No chapter talent pool");return null}
    return draw(powers,slot);
  }
  resolve(name:MonsterName,move:Element,amount:number){
    ensure(Number.isSafeInteger(amount)&&amount>=0&&amount<=1_000_000,"Invalid basic damage");
    const t=this.shifts.get(name+"|"+move);ensure(t!==undefined,"No matchup");
    return t>0?Math.floor(amount*3/2):t<0?Math.floor(amount*2/3):amount;
  }
}

/** Entity handles are local. Components, specimen ancestry and permanent discoveries
 * have different lifetimes. A preview never owns or removes captures. */
export class Keeper {
  private readonly slots=new Map<SpecimenId,Handle>();
  private readonly identity=new Map<Handle,Stock>();
  private readonly fitted=new Map<Handle,PersonId>();
  private readonly archive=new Map<SpecimenId,LedgerEntry>();
  private readonly visited=new Set<MonsterName>();
  private readonly known=new Set<MonsterName>();
  private readonly offers=new Map<Ticket,readonly [SpecimenId,SpecimenId]>();
  private next=1;
  private entity=1000;
  private sequence=0;
  built=false;
  constructor(readonly book:Catalogue,readonly proposal=false){}
  get active(){return this.slots.size}
  get discoveries(){return this.known.size}
  seen(name:MonsterName){return this.known.has(name)}
  record(id:SpecimenId){return this.archive.get(id)}
  private handle(id:SpecimenId){
    const h=this.slots.get(id);ensure(h!==undefined,"Removed or unknown specimen");return h;
  }
  get(id:SpecimenId){
    const v=this.identity.get(this.handle(id));ensure(v,"Missing identity");return v;
  }
  private spawn(name:MonsterName,talent:Talent|null){
    const id=this.next++ as SpecimenId;
    const h=this.entity++ as Handle;
    this.slots.set(id,h);
    this.identity.set(h,Object.freeze({id,name,talent}));
    this.known.add(name);
    return id;
  }
  field(name:MonsterName,slot=0){
    const m=this.book.at(name);
    ensure(m.availability==="Chapter target"||(this.proposal&&m.tier==="Root"),"No field source in this model");
    return this.spawn(name,this.book.select(name,slot));
  }
  fit(id:SpecimenId,person:PersonId|null){
    const h=this.handle(id);
    if(person===null){this.fitted.delete(h);return}
    for(const [a,n] of this.fitted)if(n===person)this.fitted.delete(a);
    this.fitted.set(h,person);
  }
  private check(a:SpecimenId,b:SpecimenId){
    ensure(a!==b,"Choose two individuals");
    ensure(!this.fitted.has(this.handle(a))&&!this.fitted.has(this.handle(b)),"Remove fitted specimens");
    const q=this.book.query(this.get(a).name,this.get(b).name);
    ensure(q.kind!=="Unavailable","No recipe");
    ensure(this.proposal||q.kind==="Chapter","Proposal disabled");
    if(q.kind==="Visit")ensure(!this.visited.has(q.guest),"Already visited");
    else ensure(this.built,"Build the Keeper’s house");
    return q;
  }
  preview(a:SpecimenId,b:SpecimenId){
    const result=this.check(a,b);
    const ticket=++this.sequence as Ticket;
    this.offers.set(ticket,[a,b]);
    return {ticket,result};
  }
  cancel(ticket:Ticket){this.offers.delete(ticket)}
  commit(ticket:Ticket,speciesSlot=0,talentSlot=0){
    const pair=this.offers.get(ticket);ensure(pair,"No active preview");
    const [a,b]=pair;
    const q=this.check(a,b); // Ownership and eligibility can change after preview.
    if(q.kind==="Visit"){
      ensure(speciesSlot===0&&talentSlot===0,"A visit has no draw");
      this.visited.add(q.guest);
      this.known.add(q.guest);
      this.offers.delete(ticket);
      return {visit:q.guest} as const;
    }
    // Validate both draws before any destructive transition.
    const name=draw(q.slots,speciesSlot);
    const talent=this.book.select(name,talentSlot);
    const parents=Object.freeze([this.get(a),this.get(b)] as const);
    const id=this.spawn(name,talent);
    this.archive.set(id,Object.freeze({parents,child:this.get(id)}));
    for(const parent of pair){
      const h=this.handle(parent);
      this.slots.delete(parent);
      this.identity.delete(h);
      this.fitted.delete(h);
    }
    for(const [k,offered] of this.offers)if(offered.includes(a)||offered.includes(b))this.offers.delete(k);
    return {id} as const;
  }
}
