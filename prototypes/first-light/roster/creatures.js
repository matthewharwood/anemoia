const best=book.beasts, M=best.monsters, BK=tableBy(M,'monster_key'), NM=tableBy(M,'name');
const guideOf=m=>best.field_plate.filter(p=>p.name===m.name);
const animalLink=(m,label=m.name,cls='')=>`<a href="#monsters/${m.monster_key}" class="${cls}">${esc(label)}</a>`;
const nurseryLink=(a,b,label,cls='')=>`<a href="#keeper/${a.monster_key}/${b.monster_key}" class="${cls}">${esc(label)}</a>`;
const creatureMenu=(id,m,label)=>menu(id,[...M].sort((x,y)=>x.name.localeCompare(y.name)).map(o=>[o.monster_key,o.name]),m.monster_key,label);
const familyMatch=(a,b)=>best.keeper_odds.filter(x=>key(x.parent_a,x.parent_b)===key(a.name,b.name));
const visits=best.monsters.filter(m=>m.path==='Visit');
const visitFor=(a,b)=>visits.find(x=>key(x.source_a,x.source_b)===key(a.name,b.name));
let creatureSearch='',elementPick='All',sourcePick='All',groupBy='Element';
const plates=book.plates||{};
const statNames=['hp','attack','defense','special_attack','special_defense','speed'],statLabels=['HP','Attack','Defense','Sp. Attack','Sp. Defense','Speed'];
function barsFor(m,mini=false){
 return `<div class="bars ${mini?'smallchart':''}" aria-label="Six proposed base ratings">${statNames.map((name,i)=>`<div class="barline"><span>${statLabels[i]}</span><div class="track"><div style="width:${100*m[name]/112}%"></div></div><b>${m[name]}</b></div>`).join('')}</div>`;
}
function creatureIndex(){
 const s=best.metrics.summary;
 main.innerHTML=heading('Field index · 80 subjects','Monsters of Lantern Ward','Follow eight families from wild encounters to a visit from a dragon. The book contains 55 illustrated subjects. The 25 additional chapter species show their stat spreads in place of a plate.')+
 `<div class="controls"><label>Find a creature<input id="beastQuery" type="search" placeholder="Name, class or location" value="${esc(creatureSearch)}"></label>
 ${menu('typePicker',['All',...best.element.map(e=>e.element)],elementPick,'Element')}
 ${menu('sourcePick',['All','First Light','Expedition','Book I','Book V','Book VI'],sourcePick,'Source')}
 ${menu('groupPick',['Element','Reading group'],groupBy,'Group by')}
 <button id="clearBest">Clear</button><button class="push" id="saveBeasts">Save CSV ↓</button></div>
 <div class="row"><div id="howMany" role="status"></div><a href="#keeper/louse/snail" class="btn primary">Try the Keeper</a></div>
 <div id="collection"></div>
 ${fold('How different are the members of a family?',`<p>Body, habits, tactics and base stats get equal votes. Names, primary elements and stories are excluded. The combined view adds the elemental grouping. For the design rationale see the monster research in Studies.</p>`+grid(['Family','Pairs','Closest subjects','Draft minimum','Final minimum','Median','Combined median'],s.map(r=>[esc(r.family),r.pairs,animalLink(NM.get(r.a))+' / '+animalLink(NM.get(r.b)),fmt(r.draft_min),fmt(r.final_min),fmt(r.median),fmt(r.combined_median)]),'Element comparison'),'3,160 pairs')}
 ${fold('What the sources cover',`<p>Books I, V and VI supply 120 entries. One louse returns as the house guest, and 64 entries describe parts of a larger encounter. Four of the 55 distinct leads also appear in First Light. The eight Expedition guardians match Book V. Copper butterfly stays with First Catch. Practice opponents are kept in a separate label register.</p><p>All six-rating spreads, elemental rules, Ward class links and field actions are proposals. The 29 First Light species retain their separate encounter data. Reading groups are collections of ten, not spawn sites.</p>`)}
 `;
 function draw(){
  const filtered=M.filter(m=>(elementPick==='All'||m.element===elementPick)&&(sourcePick==='All'||m.origin.split(' · ').includes(sourcePick))&&
    [m.name,m.ward_class,m.form,m.role,m.specialist,m.move,m.tier,m.place,m.theme,m.game_place||'',m.title||'',...guideOf(m).map(e=>e.title)].some(v=>clean(v).includes(clean(creatureSearch))));
  $('#howMany').textContent=filtered.length+' of 80 subjects';
  $('#saveBeasts').disabled=filtered.length===0;
  $('#saveBeasts').onclick=()=>save('Monsters.csv',toCSV(best.monster_dictionary,filtered),'text/csv');
  if(!filtered.length){$('#collection').innerHTML='<p class="pane">No matches. Clear the filters or try part of a name.</p>';return}
  const families=groupBy==='Element'?best.element.map(e=>e.element):best.expedition.map(e=>e.place);
  $('#collection').innerHTML=families.map(f=>{
    const rr=filtered.filter(m=>(groupBy==='Element'?m.element:m.theme)===f);
    if(!rr.length)return '';
    const e=best.element.find(v=>v.element===f);
    return `<section class="m-family"><h2>${esc(f)} <small>${rr.length}</small></h2>
    <p class="note">${e?esc(e.keyword)+' · '+esc(e.family_rule):'Reading group · proposed field connections'}</p>
    <div class="m-index">${rr.map(m=>`<a class="m-card" href="#monsters/${m.monster_key}">
    <div class="m-pic">${plates[m.plate]?`<img src="${plates[m.plate]}" alt="" loading="lazy">`:barsFor(m,true)}</div>
    <div class="m-meta"><div class="eyebrow">${m.element} / ${m.secondary}</div><h3>${esc(m.name)}</h3>
    <span>${m.tier} · ${m.role}</span></div></a>`).join('')}</div></section>`;
  }).join('');
 }
 draw();
 action('beastQuery',e=>{creatureSearch=e.target.value;draw()},'input');
 action('typePicker',e=>{elementPick=e.target.value;draw()},'change');
 action('sourcePick',e=>{sourcePick=e.target.value;draw()},'change');
 action('groupPick',e=>{groupBy=e.target.value;draw()},'change');
 action('clearBest',()=>{creatureSearch='';elementPick=sourcePick='All';groupBy='Element';creatureIndex();$('#beastQuery').focus()});
}

function ancestorMap(m){
  const height=66, width=208, col=246;
  let leaves=0, links=[],nodes=[];
  function walk(x){
    const left=12+col*x.depth;
    let top;
    if(x.depth){
      const a=walk(NM.get(x.source_a)),b=walk(NM.get(x.source_b));
      top=(a.y+b.y)/2;
      for(const start of [a,b])links.push(`<path d="M${start.x} ${start.y} H${left-19} V${top} H${left}" fill="none" stroke="${x.path==='Visit'?'#9b5429':'#61918a'}" stroke-width="1.6" ${x.path==='Visit'?'stroke-dasharray="5 3"':''}/>`);
    }else top=39+leaves++*height;
    const text=x.depth?(x.path==='Visit'?'VISIT · KEEP BOTH':(x.path==='Chapter'?'CHAPTER':'PROPOSED')+' · '+x.odds.toUpperCase()):'ROOT · '+x.element.toUpperCase();
    nodes.push(`<a href="#monsters/${x.monster_key}" aria-label="Read about ${esc(x.name)}"><rect x="${left}" y="${top-25}" width="${width}" height="50" rx="5" fill="${x===m?'#174b47':x.path==='Chapter'?'#f9ebdc':'#eaf1ec'}" stroke="#99b7ab"/>
    <text x="${left+11}" y="${top-4}" font-weight="600" font-size="${x.name.length>=20?13:14}" fill="${x===m?'#fffdf5':'#113b39'}">${esc(x.name)}</text>
    <text x="${left+11}" y="${top+13}" font-size="11" fill="${x===m?'#fff2c9':'#4c635c'}">${esc(text)}</text></a>`);
    return {x:left+width,y:top};
  }
  walk(m);
  const pixels=24+width+m.depth*col;
  return svg('Featured ancestry for '+m.name,pixels,leaves*height+12,links.join('')+nodes.join('')).replace('<svg ',`<svg style="min-width:${pixels}px;max-width:${pixels}px;margin:auto" `);
}
function showPlates(m){
  const info=guideOf(m);
  if(!info.length)return '';
  return `<section class="pane plate-detail"><div class="row"><h2>From the field guides</h2><span class="caption">${info.length} ${info.length===1?'plate':'plates'} · proposed scenes</span></div>
  <div class="plate-tabs">${info.map((p,i)=>`<button data-plate="${p.plate}" aria-pressed="${i===0}">${p.plate} · ${esc(p.part)}</button>`).join('')}</div>
  <div id="sourcePlate"></div></section>`;
}
function drawPlate(p){
  $('#sourcePlate').innerHTML=`<div class="plate-layout">
    ${plates[p.plate]?`<img class="original" src="${plates[p.plate]}" alt="${esc(p.title)}">`:''}
    <div><div class="eyebrow">${esc(p.book)} · ${p.page} / 51</div>
    <h3>${esc(p.title)}</h3><p>${esc(p.story)}</p><blockquote>${esc(p.memory)}</blockquote>
    <p><b>Action</b> · ${esc(p.play)}</p>${p.annotation?`<p><b>Encounter note</b> · ${esc(p.annotation)}</p>`:''}
    <p>${outbound(p.link,'Open plate '+p.plate+' in Figma')}</p></div></div>
    ${fold('Reveal the discovery',`<p>${esc(p.reveal)}</p>`)}
    ${fold('Original model brief',`<p>${esc(p.model)}</p>`,esc(p.classification))}`;
   all('[data-plate]').forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.plate===p.plate)));
}
const offspringText=(p)=>animalLink(NM.get(p.offspring))+' · '+p.weight+'/'+p.total+' ('+Number((100*p.probability).toFixed(2))+'%)';
function crossings(m){
 const avail=M.filter(o=>familyMatch(m,o).length||visitFor(m,o));
 return avail.length?grid(['Partner','Status','All possible results','Inspect'],avail.map(o=>{
    const guests=visitFor(m,o),pool=familyMatch(m,o);
    return [animalLink(o),guests?'Visit':pool[0].source,guests?animalLink(guests)+' · keep both':pool.map(offspringText).join('<br>'),nurseryLink(m,o,'Preview')];
 }),'Available partners'):'<p class="note">A named dragon visits once. It cannot enter the Keeper’s pool.</p>';
}
function monsterView(){
 const m=BK.get(location.hash.slice(1).split('/')[1]);
 if(!m){creatureIndex();return}
 const kin=NM.get(m.neighbour),colleague=ids.get(m.person_id),f=best.element.find(e=>e.element===m.element);
 const a=NM.get(m.source_a),b=NM.get(m.source_b),i=M.indexOf(m),p=guideOf(m)[0];
 const roads=best.monster_road.filter(r=>r.name===m.name);
 const chart=best.monster_response.filter(r=>r.name===m.name);
 main.innerHTML=`<div class="row m-nav"><a class="btn" href="#monsters">← All creatures</a>
    ${creatureMenu('oneMonster',m,'Read another')}
    <div>${animalLink(M[(i+79)%80],'← Previous','btn')} ${animalLink(M[(i+1)%80],'Next →','btn')}</div></div>
  <div class="monster-head pane">
   ${plates[m.plate]?`<img class="original" src="${plates[m.plate]}" alt="${esc(m.title)}">`:`<div class="m-quote"><div class="eyebrow">First Light · ${m.species}</div><h3>${esc(m.hint)}</h3><small>${esc(m.game_place)}</small></div>`}
   <article><div class="eyebrow">${pad(i+1)} / 80 &nbsp; · &nbsp; ${m.kind} &nbsp; · &nbsp; ${m.tier}</div>
   <h1>${esc(m.name)}</h1><p class="sub">${m.element} / ${m.secondary} &nbsp; · &nbsp; ${m.role} &nbsp; · &nbsp; ${m.range} range</p>
   <p class="intro">${esc(m.tell)}</p><p>${esc(m.place)} · ${m.activity}</p><p><b>Field lure</b> · ${esc(m.lure)}</p>
   <p class="note">Ward study · ${lnk('people',colleague,m.specialist+' · '+m.ward_class)}<br>${esc(m.origin)} · ${m.availability}</p></article>
   <div class="m-spread"><div class="eyebrow">Proposed spread · 420</div>${barsFor(m)}<p class="note">Weak to ${m.weak_to}<br>Resists ${m.resists}</p></div>
  </div>
  <div class="twos"><div class="pane"><div class="eyebrow">Proposed action</div><h2>${esc(m.move)}</h2>
   <p>${esc(m.effect)}</p><p class="note"><b>Counterplay</b> · ${esc(m.answer)}</p></div>
   <div class="pane"><div class="eyebrow">${m.element} · shared family trait</div><h2>${esc(m.keyword)}</h2><p>${esc(m.family_rule)}</p><p class="note">${esc(f.cost)}</p></div></div>
  <div class="pane"><div class="row"><h2>${a?m.path==='Visit'?'Two witnesses':'Featured lineage':'Founding species'}</h2>
   ${a?download('ancestry','Save lineage'):''}</div>
   ${a?`<p>${esc(m.insight)}</p><p class="note">${animalLink(a)} · ${esc(m.from_a)} &nbsp; / &nbsp; ${animalLink(b)} · ${esc(m.from_b)}</p>
     ${frame('ancestry',ancestorMap(m),'Breeding and witness path')}<div class="action">${nurseryLink(a,b,m.path==='Visit'?'Preview the visit':'Check all outcomes','btn primary')}</div>
     <p class="note">Scroll across the diagram to follow a branch. A repeated name means a separate specimen. Dashed links denote a visit. Chapter branches can have other results.</p>`:
   '<p>This subject starts a line. A Keeper recipe can also lead back to an established species.</p>'}
   <h3 class="m-next">Available partners</h3>${crossings(m)}</div>
  ${showPlates(m)}
  <div class="twos"><section class="pane"><div class="eyebrow">First Light · actual record</div><h3>${esc(m.availability)}</h3>
    ${m.species?`<p><b>${m.fl_hp} HP &nbsp; / &nbsp; ${m.fl_attack} attack &nbsp; / &nbsp; ${m.ticks} ticks</b></p><p>${esc(m.game_place)}</p><p>${m.trick} · ${esc(m.beats)}</p><p>${esc(m.hit_one)} / ${esc(m.hit_two)}<br>Talents · ${esc(m.powers)}</p><p class="note">${esc(m.hint)}</p>`:'<p>There is no First Light species row. The proposed ratings above are independent of the chapter.</p>'}
    ${roads.length?`<p class="note">Associated women · ${roads.map(x=>lnk('people',ids.get(x.person_id),x.specialist)).join(' · ')}</p>`:''}
    ${m.boss?`<hr><div class="eyebrow">Expedition · ${esc(m.boss)}</div><p>${esc(m.trick_boss)}</p>`:''}</section>
  <section class="pane"><div class="eyebrow">Closest relative · ${fmt(m.gap)} difference</div><h3>${animalLink(kin)}</h3>
    <p>${esc(kin.tell)}</p><p><b>${esc(kin.move)}</b> · ${esc(kin.effect)}</p>
    <p class="note">Both share ${m.keyword}. The gap is based on body, habits, tactics and six stats.</p>
    ${fold('Incoming elements',grid(['Move','Multiplier'],chart.map(d=>[d.move_element,['×⅔','×1','×1.5'][d.shift+1]]),'Damage multipliers'))}</section></div>
    ${fold('All 66 fields',grid(['Column','Value','Type','Source'],best.monster_dictionary.map(d=>[d.heading,esc(m[d.field]??'—'),esc(d.type_name)+(d.optional==='Yes'?'?':''),esc(d.owner)]),'Creature data contract'))}`;
 if(p){drawPlate(p);all('[data-plate]').forEach(el=>el.onclick=()=>drawPlate(best.field_plate.find(q=>q.plate===el.dataset.plate)))}
 action('oneMonster',e=>location.hash='monsters/'+e.target.value,'change');
}

function keeperView(){
 const parts=location.hash.split('/'),a=BK.get(parts[1])||BK.get('louse'),b=BK.get(parts[2])||BK.get('snail');
 const pool=familyMatch(a,b),visit=visitFor(a,b),both=!!visit||pool.length>0;
 const status=visit?'Dragon visit':pool.length?pool[0].source+' recipe':a===b?'No same-species recipe':[a,b].some(v=>v.path==='Visit')?'Dragons are guests':'No Keeper recipe';
 const intro=visit?'Show the Keeper these witnesses. Both stay in stock and the guest can visit once.':pool.length?'Both captured individuals leave active stock. Their IDs stay in the book. Roll for the species, then draw one talent from its own list if it has a chapter record.':'Both creatures stay with you. Check the suggested partners below.';
 main.innerHTML=heading('Compatibility · 5 chapter recipes · 46 proposed crosses · 8 visits','The Keeper’s book','Try any two names. This preview changes no stock. Chapter recipes require the Keeper’s house and two distinct owned, unfitted specimens.')+
 `<div class="controls">${creatureMenu('creatureA',a,'Partner A')}<button id="swapCreatures">Swap</button>
   ${creatureMenu('creatureB',b,'Partner B')}<button id="chapterPair">Chapter example</button><button id="dragonPair">Dragon example</button>
   <a class="btn push" href="#monsters">Browse creatures</a></div>
   <section class="pane"><div class="eyebrow">${visit||pool[0]?.source==='Proposal'?'DESIGN PROPOSAL':both?'FIRST LIGHT':'UNAVAILABLE'}</div>
   <h2>${esc(status)}</h2><p>${animalLink(a)} + ${animalLink(b)}</p>
   ${visit?`<p class="intro">${animalLink(visit)} · ${esc(visit.insight)}</p>`:
     pool.length?grid(['Offspring','Slots','Odds','Possible talent'],pool.map(r=>[animalLink(NM.get(r.offspring)),r.weight+' of '+r.total,Number((100*r.probability).toFixed(2))+'%',esc(NM.get(r.offspring).powers||'No chapter talent pool')]),'Keeper outcome distribution'):''}
    <p class="callout ${visit||!pool.length?'':'copper'}">${esc(intro)}</p></section>
    <div class="twos">${[a,b].map(m=>`<section class="pane"><div class="eyebrow">${m.element} / ${m.secondary} · ${m.tier}</div>
      <h2>${animalLink(m)}</h2><p>${esc(m.tell)}</p><h3 class="m-next">Available partners</h3>${crossings(m)}</section>`).join('')}</div>
    ${fold('All five chapter rules',grid(['Parent A','Parent B','Result pool','Odds'],best.keeper_rule.filter(r=>r.source==='Chapter').map(r=>[esc(r.parent_a),esc(r.parent_b),familyMatch(NM.get(r.parent_a),NM.get(r.parent_b)).map(offspringText).join('<br>'),nurseryLink(NM.get(r.parent_a),NM.get(r.parent_b),'Preview')]),'Existing species results'))}`;
 function update(x,y){location.hash='keeper/'+x+'/'+y}
 action('creatureA',e=>update(e.target.value,b.monster_key),'change');
 action('creatureB',e=>update(a.monster_key,e.target.value),'change');
 action('swapCreatures',()=>update(b.monster_key,a.monster_key));
 action('chapterPair',()=>update('louse','snail'));
 action('dragonPair',()=>update('581','184'));
}
