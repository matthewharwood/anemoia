'use strict';
const book=JSON.parse(document.getElementById('archive').textContent);
const {roster:R,dictionary:D,symbol:icons,ties:B,comparisons:C,pair_index:pairs,report}=book;
const $=s=>document.querySelector(s), all=s=>[...document.querySelectorAll(s)];
const esc=v=>String(v??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const tableBy=(data,f)=>new Map(data.map(x=>[x[f],x]));
const ids=tableBy(R,'person_id'),jobs=tableBy(R,'class_type'),names=tableBy(R,'name'),fields=tableBy(D,'field'),marks=tableBy(icons,'class_type');
const clean=t=>String(t).toLowerCase().normalize('NFKD').replace(/[\u0300-\u036f]/g,'').trim();
const pad=i=>String(i).padStart(2,'0'),number=p=>pad(R.indexOf(p)+1),fmt=n=>n.toFixed(3),signed=n=>n>0?'+'+n:String(n);
const key=(a,b)=>[a,b].sort().join('|');
const byPair=new Map(pairs.map(x=>[key(x.class_a,x.class_b),x])),byPeople=new Map(C.map(x=>[key(x.first,x.second),x]));
const allTiers=['Root','Hybrid','Advanced','Endgame'];
const groups=Object.keys(C[0]).slice(8),sectionNames=[...new Set(D.map(d=>d.section))];
const main=$('#entry'), announce=t=>$('#announcement').textContent=t;
const tabs={people:'People',table:'Table',monsters:'Monsters',keeper:'Keeper',routes:'Class map',pair:'Pairs',ties:'Bonds',compare:'Distance',model:'Data model',sources:'Studies'};
let who=R[0],compareA=R[1],compareB=R[2],mode='people',first=true,pairA=R[2],pairB=R[0],focusOnly=false,level=0,search='',catalog='',sortBy='',asc=true,section='All',query='',tier='All',compareMetric='distance',cut='enamel',priorListPosition=0;
const lnk=(m,p,label,cls='',other)=>`<a class="${cls}" href="#${m}/${p.person_id}${other?'/'+other.person_id:''}">${esc(label)}</a>`;
const btn=(m,p,label,other)=>lnk(m,p,label,'btn',other);
const outbound=(url,label)=>`<a target="_blank" rel="noopener noreferrer" href="${esc(url)}">${esc(label)} ↗</a>`;
const heading=(k,t,p)=>`<div class="hd"><div class="eyebrow">${esc(k)}</div><h1>${esc(t)}</h1><p>${esc(p)}</p></div>`;
const mark=p=>marks.get(p.class_type);
function icon(p,d=36,face=cut){
 const u=book.art?.[mark(p).symbol_key]?.[face];
 return u?`<span class="icon" style="--sz:${d}px"><img width="${d}" height="${d}" src="${u}" alt=""></span>`:`<span class="index">${number(p)}</span>`;
}
const menu=(id,choices,s,tag='')=>`<label>${esc(tag)}<select id="${id}">${choices.map(item=>{let [k,v]=Array.isArray(item)?item:[item,item];return `<option value="${esc(k)}"${k===s?' selected':''}>${esc(v)}</option>`}).join('')}</select></label>`;
const choose=(id,p,tag,job=false)=>menu(id,R.map(x=>[x.person_id,job?x.class_type+' · '+x.name:x.name+' · '+x.class_type]),p.person_id,tag);
const facts=(p,keys,cl='facts')=>`<dl class="${cl}">${keys.split(' ').map(k=>`<div><dt>${esc(fields.get(k).heading)}</dt><dd>${esc(p[k]??'—')}</dd></div>`).join('')}</dl>`;
const fold=(title,inner,small='')=>`<details><summary>${esc(title)}<span>${esc(small)}</span></summary>${inner}</details>`;
const grid=(head,rows,caption='Values')=>`<div class="scroll" role="region" aria-label="${esc(caption)}" tabindex="0"><table><thead><tr>${head.map(v=>`<th scope="col">${esc(v)}</th>`).join('')}</tr></thead><tbody>${rows.map(a=>`<tr>${a.map(v=>`<td>${v}</td>`).join('')}</tr>`).join('')}</tbody></table></div>`;
const runs=new Map(book.rich_run.map(x=>[x.class_type+'/'+x.field,x]));
function rich(p,k){
 const r=runs.get(p.class_type+'/'+k),v=p[k];
 if(!r)return esc(v);
 let tag=r.style==='Bold'?'strong':'em';
 return esc(v.slice(0,r.start_index))+'<'+tag+'>'+esc(v.slice(r.start_index,r.end_index))+'</'+tag+'>'+esc(v.slice(r.end_index));
}
function action(id,fn,event='click'){
 const node=document.getElementById(id);
 if(node)node.addEventListener(event,fn);
}
function navigate(m,p=who,other){
 const next='#'+m+'/'+p.person_id+(other?'/'+other.person_id:'');
 if(location.hash!==next)location.hash=next;else render();
}
const noNew='No new study';
function save(name,content,type='text/plain'){
 const a=document.createElement('a'),url=URL.createObjectURL(new Blob([content],{type}));a.href=url;a.download=name;document.body.appendChild(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(url),2000);
}
function toCSV(cols,rows){
 const cell=x=>'"'+String(x??'').replace(/"/g,'""')+'"';
 return '\uFEFF'+[cols.map(d=>cell(d.field)).join(','),...rows.map(p=>cols.map(d=>cell(p[d.field])).join(','))].join('\r\n')+'\r\n';
}
const download=(id,title='Save diagram')=>`<button type="button" data-svg="${id}">${esc(title)} ↓</button>`;
function svg(label,w,h,body){
 return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" aria-label="${esc(label)}" role="group" font-family="Segoe UI,Arial,sans-serif" fill="#173b3b"><title>${esc(label)}</title><rect width="100%" height="100%" fill="#fffefa"/>${body}</svg>`
}
const frame=(id,value,label)=>`<div class="diagram" tabindex="0" id="${id}" role="region" aria-label="${esc(label)}">${value}</div>`;
function orrery(p){
 const theta=2*Math.PI*(p.day_of_year-1)/365-Math.PI/2;
 const point=(r,t)=>[100+r*Math.cos(t),100+r*Math.sin(t)].map(x=>+x.toFixed(2));
 const ticks=R.map(v=>{let a=(v.day_of_year-1)/365*Math.PI*2-Math.PI/2,[x,y]=point(82,a),[x2,y2]=point(88,a);return `<path d="M${x} ${y} L${x2} ${y2}" stroke="${v.planet===p.planet?'#954425':'#8da29c'}" stroke-width="${v===p?4:1.4}"/>`}).join('');
 const rings=book.orrery.map((body,j)=>{let r=15+8.4*j,[x,y]=point(r,theta+j*2.13);return `<circle cx="100" cy="100" r="${r}" fill="none" stroke="${body.planet===p.planet?'#976032':'#bbcfc5'}" stroke-width=".95"/><circle cx="${x}" cy="${y}" r="${body.planet===p.planet?5.5:2.5}" fill="${body.planet===p.planet?'#984723':'#4a7871'}"/>`}).join('');
 const [x,y]=point(80,theta);
 return `<svg viewBox="0 0 200 200" role="img" aria-label="${p.planet}, birthday on day ${p.day_of_year} of 365">${ticks}${rings}<path d="M100 100L${x} ${y}" fill="none" stroke="#a94d27" stroke-dasharray="2 3"/><circle cx="${x}" cy="${y}" r="3.5" fill="#984723"/><path d="M100 87L103 97L113 100L103 103L100 113L97 103L87 100L97 97Z" fill="#ba712e"/></svg>`;
}

function sidebarList(){
 const found=R.filter(p=>[p.name,p.class_type,p.occupation,p.ancestry,p.road_title,p.planet,p.role].some(k=>clean(k).includes(clean(search))));
 $('#count').textContent=found.length+' / 36';
 $('#peopleList').innerHTML=allTiers.map(t=>{
  const rows=found.filter(p=>p.tier===t);
  return !rows.length?'':`<div class="strip">${t}<span>${rows.length}</span></div>`+rows.map(p=>`<a class="person${p===who?' current':''}" href="#people/${p.person_id}" ${p===who?'aria-current="true"':''}>${icon(p,23,'gilt')}<b>${esc(p.name)}</b><small>${esc(p.class_type)}</small></a>`).join('');
 }).join('')||'<div class="note">No matches. Try a name, a road or an ancestry.</div>';
}
const attr='strength dexterity constitution intelligence wisdom charisma'.split(' ');
const stats='hp mp speed physical magick'.split(' ');
const skillNames=book.d20.slice(book.d20.indexOf('athletics'),book.d20.indexOf('persuasion')+1);
function tabletop(p){
 const abilities=attr.map(f=>[esc(fields.get(f).heading),p['raw_'+f],signed(p['bonus_'+f]),'<b>'+p[f]+'</b>',signed(p['mod_'+f]),signed(p['save_'+f])]);
 const skills=skillNames.map(f=>[fields.get(f).heading,signed(p[f]),clean(p.trained_skills).split(', ').includes(clean(fields.get(f).heading))?'Trained':'Base']);
 return `<p class="note">Level one, using a D&D analogue. Background, pace and technique checks are local design choices. No gear or class features are applied.</p>
 ${facts(p,'analogue d20_hp unarmored_ac proficiency initiative focus die pace_ft carry_lb')}
 <div class="break">${grid(['Ability','Base','Bonus','Score','Mod','Save'],abilities,'Starting abilities and saves')}</div>
 ${facts(p,'trained_saves trained_skills passive_perception passive_insight passive_investigation technique_attack technique_dc','list wide')}
 <div class="twos">${[0,9].map(i=>grid(['Skill','Total','Training'],skills.slice(i,i+9),'Skill modifiers')).join('')}</div>`;
}
function statPanel(p){
 let s=stats.map(k=>p[k]+level*p['gain_'+k]),ticks=Math.max(48,170-5*s[2]);
 return `<div class="statline">${[...stats,'interval_ticks'].map((f,i)=>`<div><dt>${esc(fields.get(f).heading)}</dt><b>${i===5?ticks:s[i]}</b><small>${i===5?(ticks/60).toFixed(2)+' sec':p[f]+' + '+p['gain_'+f]+' / level'}</small></div>`).join('')}</div>
 <p class="note">Base damage ${s[3]+Math.floor(s[4]/2)} · Initial Guard ${p.start_guard} · Defense ${p.armor} · MP covers up to ${Math.floor(s[1]/p.cost)} activations. Trigger limits still apply.</p>`;
}
function profile(){
 const p=who,i=R.indexOf(p),sig=mark(p),vis=book.road.find(v=>v.road===p.road);
 const choice=book.design_trials.find(v=>v.class_type===p.class_type);
 const related=C.find(t=>[t.first,t.second].includes(p.name)),other=names.get(related.first===p.name?related.second:related.first);
 main.innerHTML=`<div class="layout"><aside><h2>The roster <small id="count"></small></h2>
 <input type="search" aria-label="Filter people by name, role or place" id="personQuery" value="${esc(search)}" placeholder="Find a name, class or road"><div id="peopleList"></div></aside>
 <article><div class="mobile">${choose('quickPerson',p,'Choose a woman')}</div>
 <div class="cover"><div class="bio">
 <div class="eyebrow">Profile ${number(p)} / 36 &nbsp; &nbsp; ${p.tier} · ${p.origin==='Resident'?'Current recruit':p.origin==='New'?'Proposed woman':'Current worker'}</div>
 <div class="profiletitle"><h1>${esc(p.name)}</h1>${lnk('routes',p,p.class_type,'job')}</div>
 <div class="sub">${[p.occupation,p.ancestry,p.age+' years',p.district+' district'].map(esc).join(' &nbsp; · &nbsp; ')}</div>
 <p class="intro">${esc(p.portrait)}</p><p>${esc(p.appearance)}</p><blockquote>${esc(p.line)}<small>${esc(p.voice)}</small></blockquote></div>
 <div class="seal">${orrery(p)}<div class="eyebrow">${p.planet} &nbsp; / &nbsp; ${p.birthday}</div><h3>${esc(p.planet_name)}</h3><p>${esc(p.planet_custom)}</p><small>${esc(p.birthday_rite)}</small></div></div>
 ${facts(p,'flower gem birthplace keepsake')}
 <div class="action">${lnk('routes',p,'Trace '+p.class_type,'btn primary')}${btn('ties',p,'Follow her ties')}${btn('compare',p,'Compare with '+other.name,other)}${btn('model',p,'See her data')}</div>
 <div class="section"><div class="twos"><div><div class="eyebrow">Meeting place · Window Road ${pad(p.crossing)} &nbsp; / &nbsp; ${esc(p.road_title)}</div>
 <h2>${esc(p.anchor)}</h2><p>${esc(p.recruit)}</p><p class="note">${esc(p.evidence)} Road resident · ${animalLink(BK.get(vis.existing_creature))}. Proposed field studies · ${M.filter(m=>m.person_id===p.person_id).map(v=>animalLink(v)).join(' · ')}.</p></div>
 <div><div class="eyebrow">A personal request</div><p class="line">${esc(p.request)}</p><p class="note">On the next visit</p><p>${esc(p.return_scene)}</p></div></div></div>
 <div class="pane"><div class="row"><div class="itemTitle">${icon(p,54,'enamel')}<div><div class="eyebrow">${p.role} · ${p.rank_pref} · ${p.cost} MP</div><h2>${esc(p.special)}</h2></div></div>
 <label class="meter">Level <input id="level" type="range" min="0" max="60" step="1" value="${level}"><output id="levelText" for="level">${level}</output></label></div>
 <div id="stats">${statPanel(p)}</div><hr>
 <div class="twos"><div><div class="eyebrow">${esc(p.weapon)} · ${esc(p.basic)}</div><p>${esc(p.rule)}</p><p class="note">${esc(p.weakness)}</p></div>
 <div><div class="eyebrow">Out of combat</div><p>${esc(p.field_move)}</p><p class="note">Stats join &nbsp; <code>${p.stat_id}</code> &nbsp; · &nbsp; 60 ticks per second</p></div></div></div>
 ${fold('The life she leads',facts(p,'ideal motive temper fault under_pressure social_ritual kindness boundary trade_sign first_memory room rain_habit off_duty heirloom wish fear lucky_sign pet_peeve','list wide'),'Beliefs, memories and habits')}
 ${fold('At her table',facts(p,'meal drink pastime instrument scent languages tool work_hours household spending','list wide'),'Food, work and music')}
 ${fold('A writer’s confidence',`<p class="callout copper">${esc(p.secret)}</p><p class="note">Author only. The player needs to witness the story before this truth appears.</p>`,'Contains a story secret')}
 ${fold('Tabletop sheet',tabletop(p),p.analogue+' · 6 saves and 18 skills')}
 ${fold('Why this class',`<p><b>${esc(choice.alternative)}</b> · ${esc(choice.alternative_hook)}</p><p>${esc(choice.reason)}</p><hr><p>${esc(choice.test_case)}</p><p class="note">Predicted result &nbsp; ${esc(choice.expected)}</p>`,'Alternative and proposed test')}
 ${fold('Symbol study',`<div class="itemTitle">${icon(p,80,'enamel')}<div><h3>${outbound(sig.figma_url,sig.symbol_name)}</h3><p>${esc(sig.mnemonic)}</p><p class="note">Original use · ${esc(sig.original_use)}</p></div></div>`,sig.symbol_name)}
 ${fold('Every typed field',grid(['Field','Value','Type','Source'],D.map(d=>[d.letter+' · '+esc(d.heading),p[d.field]==null?'<i>Null</i>':rich(p,d.field),d.type_name+(d.optional==='Yes'?'?':''),'<code>'+d.owner+'.'+d.field+'</code>']),'All fields'),'181 fields')}
 <div class="footlinks">${lnk('people',R[(i+35)%36],'← '+R[(i+35)%36].name)}<span class="caption">${number(p)} of 36</span>${lnk('people',R[(i+1)%36],R[(i+1)%36].name+' →')}</div>
 </article></div>`;
 sidebarList();$('#peopleList').scrollTop=priorListPosition;
 const selected=$('.person.current'),list=$('#peopleList');
 if(selected&&list.clientHeight){let y=selected.getBoundingClientRect(),l=list.getBoundingClientRect();if(y.top<l.top||y.bottom>l.bottom)list.scrollTop+=y.top-l.top-list.clientHeight/3}
 action('personQuery',e=>{search=e.target.value;sidebarList()},'input');
 action('quickPerson',e=>navigate('people',ids.get(e.target.value)),'change');
 action('level',e=>{level=+e.target.value;$('#levelText').textContent=level;$('#stats').innerHTML=statPanel(p)},'input');
}

function flat(){
 main.innerHTML=heading('Flat view · 181 fields','The register','Filter across all 181 fields, then choose the columns you want to read. Click a heading to sort. The first two columns identify each woman.')+
 `<div class="controls"><label>Search all values<input type="search" id="query" value="${esc(query)}" placeholder="e.g. roof or Saturn"></label>
 ${menu('section',['All',...sectionNames],section,'Show fields')}${menu('tier',['All',...allTiers],tier,'Class tier')}<button id="resetTable">Clear</button><button id="csv" class="push primary">Save visible CSV ↓</button></div>
 <div class="row break"><b id="results" aria-live="polite"></b><small>Choose a class for its route or a name for her story.</small></div><div id="grid" class="scroll ledger" tabindex="0" role="region" aria-label="Filtered register"></div>
 <p class="note">A dash represents an intentional null. The original CSV carries plain values. Rich text offsets and declared types travel in separate tables.</p>`;
 let shown,cols;
 function update(){
  cols=D.filter(d=>d.position<3||section==='All'||d.section===section);
  shown=R.filter(p=>(tier==='All'||p.tier===tier)&&(!query||Object.values(p).some(x=>x!=null&&clean(x).includes(clean(query)))));
  if(sortBy)shown.sort((a,b)=>{let x=a[sortBy],y=b[sortBy];return (asc?1:-1)*(typeof x==='number'?x-y:String(x??'').localeCompare(String(y??'')))});
  const head=cols.map(d=>`<th scope="col" title="${esc(d.meaning)}"${sortBy===d.field?' aria-sort="'+(asc?'ascending':'descending')+'"':''}><button data-field="${d.field}">${esc(d.heading)} ${sortBy===d.field?(asc?'↑':'↓'):''}<small>${d.letter} · ${d.type_name}${d.optional==='Yes'?'?':''}</small></button></th>`).join('');
  const rows=shown.map(p=>`<tr>${cols.map(d=>{
   const f=d.field,v=p[f],style=d.type_name==='RichText'||String(v).length>72?'long':typeof v==='number'?'num':'';
   return `<td class="${style}">${v==null?'—':f==='name'?lnk('people',p,v):f==='class_type'?lnk('routes',p,v):f==='stat_id'?lnk('model',p,v):['friend_a','friend_b'].includes(f)?lnk('ties',names.get(v),v):rich(p,f)}</td>`}).join('')}</tr>`).join('');
  $('#grid').innerHTML=`<table><thead><tr>${head}</tr></thead><tbody>${rows}</tbody></table>`+(shown.length?'':'<p class="pane">No matching women. Try a shorter search or clear the filters.</p>');
  $('#results').textContent=shown.length+' women · '+cols.length+' columns';$('#csv').disabled=!shown.length;
  all('#grid [data-field]').forEach(b=>b.onclick=()=>{asc=sortBy===b.dataset.field?!asc:true;sortBy=b.dataset.field;update();$('#grid [data-field="'+sortBy+'"]').focus({preventScroll:true})});
 }
 action('query',e=>{query=e.target.value;update()},'input');
 action('section',e=>{section=e.target.value;sortBy='';update();$('#grid').scrollLeft=0},'change');
 action('tier',e=>{tier=e.target.value;update()},'change');
 action('resetTable',()=>{query=sortBy='';tier='All';section='All';flat();$('#query').focus()});
 action('csv',()=>save('Ward-'+section+'.csv',toCSV(cols,shown),'text/csv;charset=utf-8'));update();
}
const parents=p=>[jobs.get(p.parent_a),jobs.get(p.parent_b)].filter(Boolean);
const children=p=>R.filter(q=>parents(q).includes(p));
function closure(p,relation,result=new Set()){
 for(let node of relation(p)){if(result.has(node))continue;result.add(node);closure(node,relation,result)}
 return result;
}
function classMap(p){
 const before=closure(p,parents),after=closure(p,children);
 const pos=new Map(),x=[18,313,608,903],bw=211,h=44;
 const visible=focusOnly?new Set([p,...before]):new Set(R);
 if(focusOnly&&!p.depth)for(const q of children(p)){
   visible.add(q);for(const k of closure(q,parents))visible.add(k);
 }
 const lanes=[0,1,2,3].map(d=>R.filter(q=>visible.has(q)&&q.depth===d));
 const maxN=Math.max(...lanes.map(v=>v.length)),colN=lanes.filter(v=>v.length).length;
 const height=focusOnly?Math.max(204,maxN*76):896,H=height+64,W=x[colN-1]+bw+18;
 let body='',lines=[],nodes=[];
 for(let d=0;d<colN;d++){
  const rr=lanes[d];
  let step=height/rr.length;
  body+=`<text x="${x[d]+bw/2}" y="29" text-anchor="middle" font-size="14" font-weight="700" letter-spacing="1.4">${rr.length} · ${['ROOT','HYBRID','ADVANCED','ENDGAME'][d]}${rr.length>1&&d<2?'S':''}</text>`;
  rr.forEach((q,i)=>pos.set(q,[x[d],49+step*(i+.5)]));
 }
 for(const q of R.filter(r=>visible.has(r))){
  const [a,b]=pos.get(q),active=q===p,up=before.has(q),down=after.has(q);
  for(const [j,from] of parents(q).entries()){
   let [u,v]=pos.get(from);u+=bw;
   const pre=up||active,next=down&&(from===p||after.has(from)),isOn=pre||next;
   if(focusOnly&&p.depth&&!isOn)continue;
   const y=b+(j===0?-7:7);
   let path=`M${u} ${v} C${u+44} ${v},${a-44} ${y},${a} ${y}`;
   if(q.depth-from.depth>1){
    const gap=height/lanes[1].length,skip=49+Math.round((b-49)/gap)*gap,via=u+45,lane=a-40;
    path=`M${u} ${v} C${via} ${v},${via-15} ${skip},${via+10} ${skip} H${lane-12} Q${lane} ${skip},${lane} ${y} H${a}`;
   }
   let color=pre?'#156459':next?'#a54f20':'#c8cecc';
   let line=`<path d="${path}" fill="none" stroke="${color}" stroke-width="${isOn?2.6:1.1}" ${next?'stroke-dasharray="5 3"':''}/><path fill="${color}" d="M${a-7} ${y-4}l7 4 -7 4z"/>`;
   if(isOn)lines.push(line);else lines.unshift(line);
  }
  // A focused root still shows the second source required by each immediate combination.
  const bg=active?'#153e40':up?'#e7f1eb':down?'#f9ecdd':'#fffefa';
  const fg=active?'white':up?'#155f55':down?'#894421':'#354d50';
  const art=book.art?.[mark(q).symbol_key]?.gilt;
  nodes.push(`<a href="#routes/${q.person_id}" aria-label="${esc(q.class_type)} · ${esc(q.name)}"><title>${esc(q.lesson)}</title>
  <rect x="${a}" y="${b-h/2}" rx="6" width="${bw}" height="${h}" fill="${bg}" stroke="${up||down||active?fg:'#c7d0ca'}" stroke-width="${up||down||active?1.6:1}"/>
  <rect x="${a+6}" y="${b-16}" rx="4" width="32" height="32" fill="#173d40"/>
  ${art?`<image x="${a+10}" y="${b-12}" width="24" height="24" href="${art}"/>`:`<text x="${a+22}" y="${b+5}" fill="white" text-anchor="middle">${number(q)}</text>`}
  <text x="${a+48}" y="${b-2}" fill="${fg}" font-size="16" font-weight="700">${esc(q.class_type)}</text>
  <text x="${a+48}" y="${b+14}" fill="${fg}" font-size="13">${esc(q.name)}</text></a>`);
 }
 return svg('Class hierarchy. Every arrow runs from a prerequisite to its result. Selected class '+p.class_type,W,H,body+lines.join('')+nodes.join(''));
}
function routes(){
 const p=who,route=closure(p,parents),sources=parents(p),out=children(p);
 const link=x=>lnk('routes',x,x.class_type);
 let steps=R.filter(q=>q.depth&&(route.has(q)||q===p)).map(q=>`<li>${parents(q).map(link).join(' + ')} → <b>${esc(q.class_type)}</b></li>`).join('');
 main.innerHTML=heading('8 roots · 16 hybrids · 8 advanced · 4 endgame','Class routes','Follow arrows from left to right. Both contributing classes must be mastered. Select any class to see what it takes and where it leads.')+
 `<div class="controls">${choose('pickClass',p,'Focus a class',true)}<button id="focusToggle" aria-pressed="${focusOnly}">${focusOnly?'Show all 36':p.depth?'Isolate this route':'Show first branches'}</button>
 ${btn('routes',jobs.get('Paladin'),'Trace Paladin')}${btn('routes',jobs.get('Chronomancer'),'Trace Chronomancer')}${download('routeGraph')}</div>
 <div class="key"><span><i></i>Required disciplines</span><span><i class="amber"></i>Dashed paths lead onward</span><span><i class="gray"></i>Other combinations</span></div>
 <div class="plot">${frame('routeGraph',classMap(p),'Interactive class hierarchy')}
 <section class="explain pane"><div><div class="eyebrow">${p.tier} · ${number(p)}</div><h2>${p.class_type}</h2><p>${lnk('people',p,p.name)} · ${p.role}</p><hr>
 ${sources.length?sources.map((v,i)=>`<p>${link(v)}<br>${esc(i?p.inherit_b:p.inherit_a)}</p>`).join(''):`<p>${esc(p.lesson)}</p>`}
 ${sources.length?btn('pair',sources[0],'See family outcomes',sources[1]):btn('pair',p,'Try this pair',p===R[0]?R[2]:R[0])}</div><hr>
 <div>${steps?`<h3>Required steps</h3><ol>${steps}</ol>`:''}
 ${out.length?`<h3>Next classes</h3><ul>${out.map(q=>`<li>With ${link(parents(q).find(x=>x!==p))} → ${link(q)}</li>`).join('')}</ul>`:'<p class="note">This branch ends here. Its specialist remains useful after mastery.</p>'}
 <p class="note">Mastery takes three practice credits. Discoveries preserve previous progress. Joining the roster has its own story gate.</p></div>
 </section></div>`+
 fold('All 28 recipes in order',grid(['Source A','Source B','Result','Woman','What each contributes'],R.filter(p=>p.depth).map(q=>[...parents(q).map(link),link(q),lnk('people',q,q.name),esc(q.inherit_a)+' / '+esc(q.inherit_b)]),'Class combinations'));
 action('pickClass',e=>navigate('routes',ids.get(e.target.value)),'change');
 action('focusToggle',()=>{focusOnly=!focusOnly;routes();$('#focusToggle').focus({preventScroll:true})});
}

function pairView(){
 const a=pairA,b=pairB,v=byPair.get(key(a.class_type,b.class_type)),z=jobs.get(v.study_result),pool=v.pool.split(' / '),diff=z&&!pool.includes(v.study_result);
 const example=(i,j,t)=>btn('pair',jobs.get(i),t,jobs.get(j));
 const rows=pairs.filter(v=>v.study_result&&!v.pool.split(' / ').includes(v.study_result));
 main.innerHTML=heading('666 unordered pairs · both input orders','Combine two classes','The hero’s equipped class and an eligible partner’s class determine the ordinary family pool. Practice can also open a new class without a family invitation.')+
 `<div class="controls">${choose('hero',a,'Hero class',true)}<strong>+</strong>${choose('partner',b,'Partner class',true)}<button id="swap">Reverse</button>
 ${example('Cleric','Warrior','Bard') }${example('Bard','Knight','Paladin')}${example('Mage','Warrior','Two outcomes')}</div>
 <div class="threes cards"><section class="pane"><div class="eyebrow">Class study</div><h2>${z?lnk('routes',z,z.class_type):noNew}</h2>
 ${z?`<p>${lnk('routes',jobs.get(z.parent_a),z.parent_a)} · ${esc(z.inherit_a)}</p><p>${lnk('routes',jobs.get(z.parent_b),z.parent_b)} · ${esc(z.inherit_b)}</p><p class="note">Master both sources, then practice ${z.class_type} for three credits.</p>`:'<p>No designated route for these two. Their family pool is still defined.</p>'}</section>
 <section class="pane"><div class="eyebrow">Ordinary family · ${v.rule_kind==='Chapter'?'Chapter rule':'Proposed rule'}</div>
 <h2>${pool.map(k=>lnk('routes',jobs.get(k),k)).join(' / ')}</h2><p>${pool.length===1?'One possible class.':pool.length+' equally weighted outcomes. Each has '+(100/pool.length).toFixed(1).replace('.0','')+'% probability.'} The child receives her own record and five growth rolls.</p>
 <p class="note">${v.guided_result?'Proposed guided option after mastery · '+v.guided_result:'This pair has no guided option.'}</p></section>
 <section class="pane"><div class="eyebrow">Featured adult</div><h2>${z?lnk('people',z,z.name):'Independent'}</h2><p>${z?esc(z.recruit):'There is no study lead for this combination. Seek each adult through her own meeting and invitation.'}</p>${z?btn('people',z,'Visit '+z.name):''}</section></div>
 <div class="callout ${diff?'copper':''} break">${diff?'The chapter already assigns '+esc(v.pool)+' to this pairing. Preserve that family outcome. The proposed study and optional guided route lead to '+v.study_result+'.':z?'The study and ordinary pool agree here. The named adult still needs to accept her own invitation.':'A repeated outcome preserves mastery and never adds a second copy of an adult.'}</div>
 <div class="twos"><div class="pane"><h2>What an invitation records</h2>
 <p>Meet the adult, recruit her, reach six trust and prepare a bedroom. An explicit yes is required for each invitation. Welcome an earlier arrival with that partner first.</p><p>At acceptance, save both classes and the selected pool. After 600 seconds, settle one arrival. Changing the hero’s class while waiting leaves the saved result pool intact.</p>
 <p class="note">All 36 women and classes can be collected through meetings and study. A child is never one of these named adults.</p></div>
 <div class="pane"><h2>Five independent growth rolls</h2>${grid(['Grade','Roll','Chance','Gain / level'],book.arrival_growth.map(r=>[r.grade,r.roll_min+'–'+r.roll_max,(r.roll_max-r.roll_min+1)+'%','+'+(r.bonus_hundredths/100).toFixed(2)]),'Growth probabilities')}<p class="note">One percentile roll per attribute. Store the gain in hundredths to keep the five values separate.</p></div></div>
 ${fold('Where study and family diverge',grid(['Source A','Source B','Ordinary family','New study','Try'],rows.map(r=>[r.class_a,r.class_b,r.pool,r.study_result,lnk('pair',jobs.get(r.class_a),'Select','',jobs.get(r.class_b))]),'Diverging family and study outcomes'),'8 preserved pools')}
 ${fold('Start from a result',`<p>Which study or ordinary family pool can give this class?</p><div class="controls">${choose('reverse',z||jobs.get(pool[0]),'Desired class',true)}</div><div id="parents"></div>`,'Reverse lookup')}`;
 const refresh=()=>{
   const desired=ids.get($('#reverse').value).class_type,found=pairs.filter(t=>t.study_result===desired||t.pool.split(' / ').includes(desired));
   $('#parents').innerHTML=grid(['Source A','Source B','Study','Family','Rule','Try'],found.map(t=>[t.class_a,t.class_b,t.study_result||'—',t.pool,t.rule_kind,lnk('pair',jobs.get(t.class_a),'Select','',jobs.get(t.class_b))]),'Pairs for '+desired)
 };
 action('reverse',refresh,'change');refresh();
 action('hero',e=>navigate('pair',ids.get(e.target.value),b),'change');
 action('partner',e=>navigate('pair',a,ids.get(e.target.value)),'change');action('swap',()=>navigate('pair',b,a));
}
function bondMap(p){
 let scene=`<defs><marker id="tip" markerWidth="7" markerHeight="7" refX="6" refY="3.5" orient="auto"><path d="M0 0L7 3.5L0 7Z" fill="#477b74"/></marker></defs>`;
 let nodes='',yMid=200;
 for(let i=0;i<2;i++){
  const list=B.filter(v=>v[i?'source_id':'target_id']===p.person_id),x=i?712:18;
  scene+=`<text x="${x+126}" y="30" text-anchor="middle" font-size="13" font-weight="700" letter-spacing="1.5">${i?'FROM '+esc(p.name.toUpperCase()):'TO '+esc(p.name.toUpperCase())}</text>`;
  for(const [j,v]of list.entries()){
   const q=ids.get(i?v.target_id:v.source_id),y=44+318/list.length*(j+.5),u=i?604:280,a=i?707:378;
   scene+=`<path d="M${u} ${i?yMid:y} C${u+50} ${i?yMid:y},${a-50} ${i?y:yMid},${a} ${i?y:yMid}" stroke="#477b74" stroke-width="2" fill="none" marker-end="url(#tip)"/>`;
   nodes+=`<a href="#ties/${q.person_id}" aria-label="Follow ${esc(q.name)}"><title>${esc(v.shared_object)}</title><rect x="${x}" y="${y-42}" width="257" height="84" rx="6" fill="${i?'#e5efe9':'#f8ede1'}" stroke="#acbdb7"/>
   <text x="${x+17}" y="${y-12}" font-size="20" font-weight="650">${esc(q.name)}</text><text x="${x+17}" y="${y+9}" font-size="15">${esc(q.class_type)}</text><text x="${x+17}" y="${y+29}" font-size="14" fill="#863e20">${esc(v.kind)}</text></a>`
  }
 }
 return svg('Bonds to and from '+p.name,988,390,scene+nodes+`<a href="#people/${p.person_id}"><rect x="383" y="148" width="216" height="104" rx="7" fill="#163f40"/><text x="491" y="194" fill="white" text-anchor="middle" font-size="26" font-weight="600">${esc(p.name)}</text><text x="491" y="220" text-anchor="middle" fill="#f4d3a2" font-size="16">${esc(p.class_type)}</text></a>`);
}
function bonds(){
 const p=who,links=B.filter(v=>v.source_id===p.person_id||v.target_id===p.person_id);
 main.innerHTML=heading('72 written scenes · one connected cast','The things they share','Each arrow starts with the woman whose story carries the scene. Follow a name to move through the network. The shared object connects a disagreement to a visible change.')+
 `<div class="controls">${choose('whoBond',p,'Focus on')}${btn('people',p,'Read '+p.name)}${download('bondGraph')}</div>
 ${frame('bondGraph',bondMap(p),'Bond network for '+p.name)}<div class="ties">${links.map(t=>`<section class="pane"><div class="eyebrow">${esc(t.kind)}</div>
 <h2>${lnk('ties',ids.get(t.source_id),t.source)} → ${lnk('ties',ids.get(t.target_id),t.target)}</h2><div class="line">${esc(t.shared_object)}</div><p>${esc(t.tension)}</p><p class="caption"><strong>When you return</strong> · ${esc(t.after)}</p></section>`).join('')}</div>`+
 fold('All 72 connections',grid(['From','To','Relationship','Object'],B.map(t=>[lnk('ties',ids.get(t.source_id),t.source),lnk('ties',ids.get(t.target_id),t.target),esc(t.kind),esc(t.shared_object)]),'All story connections'));
 action('whoBond',e=>navigate('ties',ids.get(e.target.value)),'change');
}

const lenses={distance:'All ten groups',no_calendar:'Without calendar',no_stats:'Story and tactics',text_cosine:'Word overlap'};
const metricRows=()=>C.slice().sort((a,b)=>(compareMetric==='text_cosine'?-1:1)*(a[compareMetric]-b[compareMetric]));
function heatmap(){
 const metric=compareMetric,values=C.map(c=>c[metric]),lo=Math.min(...values),hi=Math.max(...values);
 const W=796,u=19,s=99,lex=metric==='text_cosine';
 let body='';
 for(let [i,p] of R.entries()){
  const a=s+i*u,match=p===compareA||p===compareB;
  body+=`<g fill="${match?'#8d401b':'#314a4b'}" font-size="13" font-weight="${match?750:430}"><text x="${s-7}" y="${a+14}" text-anchor="end">${p.name}</text><text transform="translate(${a+13} ${s-5}) rotate(-60)">${p.name}</text></g>`;
  for(let [j,q]of R.entries()){
   const x=s+j*u;if(i===j){body+=`<path d="M${x+4} ${a+4}l10 10" stroke="#abb7b1" stroke-width="2"/>`;continue}
   const comp=byPeople.get(key(p.name,q.name)),v=comp[metric],t=(v-lo)/(hi-lo),active=match&&(q===compareA||q===compareB);
   const level=lex?1-t:t,rgb=[243,230,200].map((n,k)=>Math.round(n+([20,90,87][k]-n)*level));
   const desc=esc(p.name+' and '+q.name+' · '+lenses[metric]+' '+fmt(v));
   body+=`<a href="#compare/${p.person_id}/${q.person_id}" tabindex="-1" aria-label="${desc}"><title>${desc}</title><rect x="${x}" y="${a}" width="18" height="18" fill="rgb(${rgb.join(',')})"${active?' stroke="#ae3711" stroke-width="3"':''}/></a>`;
  }
 }
 return svg('Distance matrix. Use the two selectors as a keyboard equivalent.',W,W,body);
}
function compare(){
 const a=compareA,b=compareB,meas=compareMetric,item=byPeople.get(key(a.name,b.name)),rank=metricRows(),closest=rank.find(x=>[x.first,x.second].includes(a.name)),other=names.get(closest.first===a.name?closest.second:closest.first);
 const lexical=meas==='text_cosine';
 const compareRows=D.filter(d=>groups.includes(d.comparison_group)).map(d=>[d.comparison_group,esc(d.heading),esc(a[d.field]),esc(b[d.field]),a[d.field]===b[d.field]?'Same':'Different']);
 const least=rank[0],median=(rank[314][meas]+rank[315][meas])/2;
 main.innerHTML=heading('630 distinct pairs · 53 structured comparisons','How far apart are they?','Use the matrix or choose two names. Ten groups have equal weight. The word check is a separate test for repeated language. A score describes these recorded choices and cannot establish what players will notice.')+
 `<div class="controls" id="compareTools">${choose('left',a,'First woman')}${choose('right',b,'Second woman')}
 ${menu('lens',Object.entries(lenses),meas,'Measure')}${btn('compare',names.get(least.first),lexical?'Most shared words':'Closest pair',names.get(least.second))}${download('heat')}</div>
 <div class="vs"><div>${frame('heat',heatmap(),'Pairwise comparison matrix')}
 <p class="note">Light sand is ${lexical?'more shared language':'less distance'}. Dark green is ${lexical?'less shared language':'more distance'}. The selected pair has two rust outlines. Each half mirrors the other. The scale runs from ${fmt(least[meas])} to ${fmt(rank.at(-1)[meas])}.</p></div>
 <div class="pane"><div class="row"><h2>${lnk('people',a,a.name)} &amp; ${lnk('people',b,b.name)}</h2><span class="value">${fmt(item[meas])}</span></div>
 <p class="note">${lenses[meas]} · ${rank.indexOf(item)+1} of 630, ${lexical?'most similar wording':'closest pairs'} first · Median ${fmt(median)}</p>
 <div class="bars">${groups.map(g=>`<div class="barline"><span>${g}</span><div class="track"><div style="width:${100*item[g]}%"></div></div><b>${fmt(item[g])}</b></div>`).join('')}</div>
 <p class="note">All ten group distances are shown even when a lens leaves some out. Zero indicates complete agreement within that group.</p>
 <hr><p><strong>Shared cues</strong> · ${esc(item.shared)}</p><p><strong>Shared words</strong> · ${esc(item.overlap)}</p>
 <p class="note">The cue summary samples 15 categories. Word overlap uses weighted terms from 38 fields. Neither list is exhaustive.</p>
 <div class="action">${btn('compare',a,a.name+'’s closest match · '+other.name,other)}</div></div></div>
 <div class="twos break">${[a,b].map(p=>`<section class="pane"><div class="eyebrow">${esc(p.name)} · ${esc(p.class_type)}</div><h3>${esc(p.ideal)}</h3><p>${esc(p.kindness)}</p><p>${esc(p.rule)}</p><blockquote>${esc(p.line)}</blockquote></section>`).join('')}</div>
 ${fold('Compare all 53 scored fields',grid(['Group','Field',a.name,b.name,'Exact match'],compareRows,'Structured comparison'),'An exact difference can still have a small numerical gap.')}
 ${fold('Ten pairs to review first',grid(['Women','Score','Shared cues'],rank.slice(0,10).map(d=>[lnk('compare',names.get(d.first),d.first+' / '+d.second,'',names.get(d.second)),fmt(d[meas]),esc(d.shared)]),'Nearest pairs'))}
 ${fold('What changed between drafts',grid(['Edition','Lens','Closest','Minimum','10th percentile','Median'],report.metrics.map(v=>[v.edition,v.lens,v.first+' / '+v.second,fmt(v.minimum),fmt(v.p10),fmt(v.median)]),'Audit checkpoints')+
 '<p class="note">The closest pair improved from 0.455 to 0.610 while the median fell from 0.705 to 0.694. Venn and Sela reach the calculated ceiling only with the specified group coding, reference profiles and top two ability priorities fixed. Identity fields add no points.</p>')}
 ${fold('How the distances work','<p>Categories score 0 for equality and 1 for difference. Numeric gaps use the cast range, or 7 for raw abilities. Skills, saves and additional languages use the fraction of the union present in only one set. Everyone shares Ward Cant. Birthdays use the shorter distance around the year divided by 182.</p><p>Each group is the mean of its terms. The main measure is the mean of the ten group scores. Story and tactics omits calendar, combat, training and abilities. The word check compares weighted word vectors independently, with larger values meaning more shared vocabulary.</p>')}
 `;
 for(const [k,sel]of [['left',b],['right',a]])action(k,e=>{
  let target=ids.get(e.target.value);
  if(target===sel)return navigate('compare',b,a);
  navigate('compare',k==='left'?target:a,k==='right'?target:b);
 },'change');
 action('lens',e=>{compareMetric=e.target.value;compare();$('#lens').focus({preventScroll:true})},'change');
}

function dataMap(p){
 const dark='#194743',sec='#56716c',gold='#995127',teal='#216963';
 let lines='',nodes='';
 const box=(x,y,title,content,primary=false)=>{
  nodes+=`<rect x="${x}" y="${y}" width="276" height="115" rx="5" fill="${primary?'#e7f0eb':'#fffdf9'}" stroke="${primary?teal:'#bac8c0'}" stroke-width="1.4"/>
  <rect x="${x}" y="${y}" width="276" height="35" rx="4" fill="${primary?dark:'#eaece5'}"/>
  <text x="${x+13}" y="${y+23}" font-size="16" fill="${primary?'white':dark}" font-weight="650">${esc(title)}</text>`+
   content.map((t,i)=>`<text x="${x+13}" y="${y+56+22*i}" font-size="14.5" fill="${i===0?gold:dark}">${esc(t)}</text>`).join('');
 };
 function arrow(x,y,u,v,label,lx,ly){
  lines+=`<path d="M${x} ${y} L${u} ${v}" stroke="${sec}" stroke-width="1.7" marker-end="url(#head)"/><text x="${lx}" y="${ly}" font-size="13.5" text-anchor="middle" fill="${dark}" font-weight="600">${label}</text>`
 }
 const x=22,y=411,z=800;
 box(x,30,'Personal components',['PK + FK   person_id','story  ·  daily_life  ·  design_cues','adventurer  ·  one of each']);
 box(y,30,'person  /  '+p.name,['PK   '+p.person_id,'FK   class_type = '+p.class_type,'FK   '+p.road+'  ·  '+p.planet],true);
 box(z,30,'road  /  orrery',['PK   road  ·  PK   planet',p.road_title,p.planet_name]);
 box(x,209,'bond  /  comparison',['FK   both IDs → person','2 outward ties  ·  35 comparisons',p.friend_a+'  /  '+p.friend_b]);
 box(y,209,'class  /  '+p.class_type,['PK   class_type','FK   stat_id = '+p.stat_id,p.tier+'  ·  '+p.role],true);
 box(z,209,'base_stats',['PK   '+p.stat_id,'Base HP '+p.hp+'   ·   gain '+p.gain_hp+' per level','MP '+p.mp+'   ·   Speed '+p.speed],true);
 box(x,388,'study',['PK + FK   class_type','FK   parent_a = '+(p.parent_a??'null'),'FK   parent_b = '+(p.parent_b??'null')]);
 box(y,388,'pair_rule',['PK   class_a + class_b','FK   both inputs and both results','666 canonical pairs']);
 box(z,388,'outcome',['PK   pair + ordinal','FK   pair → pair_rule','FK   result_class → class']);
 box(x,567,'Ensemble training',['FK   person_id → person','speaker → language','skill_training → skill']);
 box(y,567,'Class materials',['FK   class_type → class','symbol  ·  design_trials  ·  rich_run','One symbol per featured role']);
 box(z,567,'dictionary',['PK   field','181 typed roster fields','Rich spans use UTF-16 offsets']);
 arrow(298,89,408,89,'1 to 1',354,79);arrow(687,89,797,89,'place / star',743,79);
 arrow(548,145,548,206,'1 to 1',585,182);arrow(687,265,797,265,'1 to 1',743,254);
 arrow(298,251,408,129,'many to 1',351,176);
 arrow(298,438,408,300,'3 keys',349,363);arrow(550,388,550,327,'4 keys',589,362);
 arrow(800,446,690,446,'many to 1',743,436);
 arrow(687,624,797,624,'field',743,614);
 lines+=`<path d="M800 405L690 305 M411 595H365V313H408 M298 585H316V114H408" stroke="${sec}" stroke-width="1.5" stroke-dasharray="5 4" fill="none" marker-end="url(#head)"/>`;
 return svg('Relational keys and the selected character',1100,720,`<defs><marker id="head" markerWidth="7" markerHeight="7" refX="6" refY="3.5" orient="auto-start-reverse"><path d="M0 0L7 3.5L0 7Z" fill="${sec}"/></marker></defs>`+lines+nodes);
}
function model(){
 const p=who,cell=(R.indexOf(p)+2),s=p.stat_id;
 const cols=book.catalog;
 const relationships=book.foreign_keys;
 main.innerHTML=heading('SQLite · strict TypeScript · ECS','From one cell to a full profile','A class identifies a featured row. A permanent person ID identifies the woman. The stats key joins her class to a base record. Sorting, switching the hero’s job and recruiting a specialist are independent operations.')+
 `<div class="controls">${choose('pickModel',p,'Trace one record')}${btn('people',p,'Read '+p.name)}${download('modelGraph')}</div>
 <div class="callout break"><strong>Roster J${cell}</strong> in the original order contains <code>${s}</code>. The matching row in <code>base_stats</code> starts at ${p.hp} HP. At level 10 the projection is ${p.hp} + 10 × ${p.gain_hp} = <b>${p.hp+10*p.gain_hp} HP</b>. A sort changes the address and keeps the key.</div>
 ${frame('modelGraph',dataMap(p),'Class, identity and component database')}
 <p class="note">Solid lines follow direct references. Dashes show additional joins. PK means primary key, FK means foreign key. Some boxes group tables with the same parent. See the complete list below.</p>
 <div class="twos break"><section class="pane"><h2>Relational lookup</h2>
 <p>The SQL view supplies all 181 fields. This smaller query follows exactly one stat pointer.</p>
 <pre>SELECT p.name, c.class_type, s.stat_id,
       s.hp, s.hp + 10 * s.gain_hp AS hp10
FROM person AS p
JOIN class AS c USING (class_type)
JOIN base_stats AS s USING (stat_id)
WHERE p.person_id = '${p.person_id}';</pre></section>
 <section class="pane"><h2>Runtime lookup</h2><p>The ID resolves to a temporary entity slot. Identity, story, daily life, social flags, bonds and tabletop data each have a separate collection keyed by that slot.</p>
 <pre>const w = new Ward(data)
const e = w.entity("${p.person_id}")
const sheet = w.atLevel("${p.person_id}", 10)
const state = w.social.get(e)
const hp = sheet.hp // ${p.hp+10*p.gain_hp}</pre></section></div>
 <div class="pane"><h2>Read the cell contract</h2><div class="controls">${menu('pickField',D.map(d=>[d.field,d.letter+' · '+d.heading]),'portrait','Roster column')}</div><div id="fieldInfo"></div></div>
 ${fold('Every foreign key',grid(['From table','Referencing columns','To table','Referenced key'],relationships.map(t=>[t.child,t.field,t.parent,t.parent_key]),'All foreign keys'),relationships.length+' links')}
 ${fold('Tables and views',grid(['Object','Kind','Rows','Primary key or view columns'],cols.map(t=>[t.name,t.kind,t.rows,t.pk||t.width+' fields']),'Catalog'),cols.length+' objects')}
 ${fold('A system reads only the records it needs',grid(['System','Reads','Effect'],[
 ['recordChapter','Completed shared clear, built stall or read dial','Discover Ranger, Rogue or Mage at the chapter event. Preserve existing practice.'],
 ['studyPair','Mastered classes and pair_rule','Offer the specified study at zero credits. No change to a person’s trust.'],
 ['practice','Current proficiency and earned training','Add one credit or two at the counter. Stop at three.'],
 ['switchTo','One mastered class','Change only the hero’s equipped kit.'],
 ['recruit','Availability, conversations, trust and individual gates','Mark one adult as joined. Record the first companion and eligible root lessons.'],
 ['invite','Bedroom, explicit consent, eligible adult, six trust and class snapshot','Create one pending invitation for that partner.'],
 ['arrive / welcome','Due time, pool index, five rolls and pending state','Settle once, then welcome once. Keep arrivals outside specialist IDs.']
 ],'Reference systems'))}`;
 function info(){
  const f=fields.get($('#pickField').value),k=f.field;
  $('#fieldInfo').innerHTML=`<div class="callout"><div class="eyebrow">${f.letter}${cell} · ${f.type_name} · ${f.storage} · ${f.optional==='Yes'?'Nullable':'Required'}</div><p>${p[k]==null?'Null in this row':rich(p,k)}</p>
  <p><code>${f.owner}.${f.field}</code> &nbsp; ${esc(f.meaning)}</p></div><p class="note">${f.distinct_values} distinct values, ${f.populated} populated cells · ${esc(f.method)} · ${f.comparison_group}</p>`
 }
 action('pickModel',e=>navigate('model',ids.get(e.target.value)),'change');action('pickField',info,'change');info();
}

function studies(){
 main.innerHTML=heading('Research notebook · 25 sources','Where the design came from','Compare the proposed class associations with the original icon meanings. The sources below each include a design decision and a boundary on what the evidence can establish.')+
 `<div class="pane"><h2>The icon studies</h2>
 <p>A symbol is a reminder for this reading guide. The same mark can have a different job in play. Each link opens its original component set in Figma. No changes to the source designs are implied.</p>
 <div class="controls">${menu('chooseCut',[['enamel','Enamel · 96 px'],['gilt','Gilt · 24 px'],['ink','Ink · 16 px']],cut,'Study version')}<span class="caption">Choose a class below for the reason behind its association.</span></div>
 <div class="swatches" id="swatches"></div>
 <div id="iconNote" aria-live="polite"></div></div>`+
 `<section class="section break"><h2>Evidence and decisions</h2><p class="note">Published mechanics and technical references are separated from local proposals. The tactical examples are design tests to run.</p>${book.research.map(t=>fold(t.topic,`<p>${outbound(t.url,t.source)}</p><div class="twos break"><div><div class="eyebrow">Observation</div>${esc(t.observation)}</div><div><div class="eyebrow">Decision</div>${esc(t.decision)}</div></div><p class="callout">${esc(t.limit)}</p>`,t.source)).join('')}</section>`+
 fold('Creature research and plate sources',grid(['Question','Reference','Observed','Design choice','Limit'],book.beasts.monster_research.map(t=>[esc(t.topic),outbound(t.url,t.source),esc(t.observation),esc(t.decision),esc(t.limit)]),'Monster studies'),'9 sources')+
 fold('All 36 competing ideas',grid(['Selected kit','Alternative','Proposal','Why we passed'],book.design_trials.map(t=>[lnk('routes',jobs.get(t.class_type),t.class_type),t.alternative,esc(t.alternative_hook),esc(t.reason)]),'Kit design alternatives'));
 const note=p=>{
  const t=mark(p);
  $('#iconNote').innerHTML=`<div class="callout"><div class="eyebrow">${lnk('people',p,p.name)} · ${lnk('routes',p,p.class_type)}</div><p><b>${outbound(t.figma_url,t.symbol_name)}</b> · ${esc(t.mnemonic)}</p><p>Original use · ${esc(t.original_use)}</p></div>`;
  all('[data-woman]').forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.woman===p.person_id)));
 };
 const paint=()=>{
  $('#swatches').innerHTML=R.map(p=>`<button data-woman="${p.person_id}" aria-pressed="false" type="button" title="${esc(mark(p).symbol_name)}">${icon(p,{enamel:64,gilt:24,ink:16}[cut])}<span>${esc(p.class_type)}</span></button>`).join('');
  all('[data-woman]').forEach(b=>b.onclick=()=>{note(ids.get(b.dataset.woman));$('#iconNote').scrollIntoView({block:'nearest'})});note(who);
 };
 action('chooseCut',e=>{cut=e.target.value;paint()},'change');paint();
}
/*BEASTS*/
function render(){
 const a=location.hash.slice(1).split('/'),prev=mode;
 mode=Object.hasOwn(tabs,a[0])?a[0]:'people';
 if($('#peopleList'))priorListPosition=$('#peopleList').scrollTop;
 const p=ids.get(a[1]),q=ids.get(a[2]);
 if(mode==='pair'&&p&&q){pairA=p;pairB=q}
 else if(mode==='compare'&&p&&q&&p!==q){compareA=p;compareB=q}
 else if(p)who=p;
 if(!first&&mode!==prev&&mode==='people'&&who&&search){search='';priorListPosition=0}
 if(mode==='people'&&search&&![who.name,who.class_type,who.occupation,who.ancestry,who.road_title,who.planet,who.role].some(k=>clean(k).includes(clean(search))))search='';
 if(mode!=='sources')cut='enamel';
 const activeMain=['people','routes','model','ties'];
 $('nav').innerHTML=Object.entries(tabs).map(([m,t])=>`<a href="#${m}${activeMain.includes(m)?'/'+who.person_id:''}" ${m===mode?'aria-current="page"':''}>${t}</a>`).join('');
 const page={people:profile,table:flat,monsters:monsterView,keeper:keeperView,routes,pair:pairView,ties:bonds,compare,model,sources:studies};
 const st=window.scrollY,sl=main.querySelector('.diagram')?.scrollLeft||0;
 page[mode]();
 const title=tabs[mode]+(mode==='monsters'&&BK.has(a[1])?' · '+BK.get(a[1]).name:'')+(activeMain.includes(mode)?' · '+who.name:'')+' | Lantern Ward';
 document.title=title;
 all('[data-svg]').forEach(el=>el.onclick=()=>{
  const id=el.dataset.svg,s=document.querySelector('#'+id+' svg');
  const clone=s.cloneNode(true);
  for(const a of clone.querySelectorAll('a'))a.removeAttribute('href');
  save('Ward-'+id+'.svg','<?xml version="1.0" encoding="UTF-8"?>\n'+new XMLSerializer().serializeToString(clone),'image/svg+xml');
 });
 if(!first){
   const keep=prev===mode&&['routes','ties','compare','pair','model'].includes(mode);
   main.focus({preventScroll:true});window.scrollTo(0,keep?Math.min(st,240):0);
   if(keep&&main.querySelector('.diagram'))main.querySelector('.diagram').scrollLeft=sl;
 }
 first=false;announce(title);
}
$('.skip').addEventListener('click',e=>{e.preventDefault();main.focus();main.scrollIntoView()});
window.addEventListener('hashchange',render);render();
