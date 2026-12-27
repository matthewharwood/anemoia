// Local Figma development plugin. Never edits an existing populated, unrelated page.
const key="anemoiaFieldGuideV1";
const origin='https://www.figma.com/proto/'+projectKey+'/anemoia';
const pages=[], frames={}, styles={}, art={}, current={}, issues=[], links=[];
const rgb=s=>({r:parseInt(s.slice(0,2),16)/255,g:parseInt(s.slice(2,4),16)/255,b:parseInt(s.slice(4,6),16)/255});
const solid=s=>[{type:'SOLID',color:rgb(s)}];
const slug=s=>s.replace(/:/g,'-');
const clean=s=>s.replace(/[\s-]/g,'').toLowerCase();
function status(s){figma.ui.postMessage(s)}
function msg(s){return (s && s.message)||String(s)}
async function wire(n,to,external,root){
 const url=origin+'?page-id='+slug(to.parent.id)+'&node-id='+slug(to.id)+'&starting-point-node-id='+slug(root.id)+'&scaling=scale-down&content-scaling=fixed';
 if(typeof n.createInteractionAsync==='function'){
  const action=external?{type:'OPEN_URL',url,openInNewTab:false}:{type:'NAVIGATE_TO',destinationId:to.id,transition:{type:'DISSOLVE',easing:{type:'EASE_OUT'},duration:.16}};
  await n.createInteractionAsync({trigger:{type:'ON_CLICK'},actions:[action]});
  const read=await n.getInteractionsAsync();
  const a=read[0] && read[0].actions[0];
  if(!a||read[0].trigger.type!=='ON_CLICK'||(external?a.url!==url:a.destinationId!==to.id))throw Error('Interaction not saved at '+n.id);
 }else{
  const a=external?{type:'URL',url,openInNewTab:false}:{type:'NODE',navigation:'NAVIGATE',destinationId:to.id,transition:{type:'DISSOLVE',easing:{type:'EASE_OUT'},duration:.16}};
  await n.setReactionsAsync([{trigger:{type:'ON_CLICK'},actions:[a]}]);
  const read=n.reactions[0];const saved=read&&read.actions&&read.actions[0];
  if(!saved||read.trigger.type!=='ON_CLICK'||(external?saved.url!==url:saved.destinationId!==to.id))throw Error('Reaction missing '+n.id);
 }
}
async function bind(){
 figma.showUI('<style>body{background:#102F2C;color:#fff7e0;padding:12px;font:15px/1.55 system-ui;white-space:pre-wrap}b{font:24px Georgia;color:#efcf96}</style><b>Anemoia</b><div id="s">Preparing the eight books…</div><script>onmessage=e=>{document.getElementById("s").textContent=e.data.pluginMessage}</script>',{width:430,height:348,title:'Bind the field guides'});
 if(figma.root.name.toLowerCase().trim()!=='anemoia')throw Error('Open the anemoia document first.');
 if(!projectKey)throw Error('Set ANEMOIA_FIGMA_FILE_KEY and rebuild the local plugin.');
 if(figma.fileKey && figma.fileKey!==projectKey)throw Error('Incorrect file key.');
 await figma.loadAllPagesAsync();
 const available=(await figma.listAvailableFontsAsync()).map(x=>x.fontName);
 const fontMap={};
 for(const k of Object.keys(atlas.fonts)){
  const pair=atlas.fonts[k];
  const f=available.find(a=>clean(a.family)===clean(pair[0])&&clean(a.style)===clean(pair[1]))||available.find(a=>clean(a.family)===clean(pair.join(' '))&&a.style==='Regular');
  if(!f)throw Error('Missing '+pair.join(' ')+' in Figma');
  await figma.loadFontAsync(f);fontMap[k]=f
 }
 const existing=await figma.getLocalTextStylesAsync();
 for(const name in atlas.styles){
  const s=atlas.styles[name], token='Anemoia / '+name;
  let a=existing.find(x=>x.name===token&&x.getPluginData(key)===name);
  if(!a){a=figma.createTextStyle();a.name=token;a.setPluginData(key,name);
   a.fontName=fontMap[s[0]];a.fontSize=s[1];a.lineHeight={unit:'PIXELS',value:s[2]};a.description='Provisional family. Change this style to switch every '+name.toLowerCase()+' setting.'}
  styles[name]=a;
 }
 const prev=figma.root.children;
 for(let i=0;i<8;i++){
  let pg=prev.find(a=>a.getPluginData(key)==='volume'+i);
  if(!pg){
   if(i===0&&prev.length===1&&!prev[0].children.length&&prev[0].name==='Page 1')pg=prev[0];else pg=figma.createPage();
   pg.name=atlas.volumes[i];pg.setPluginData(key,'volume'+i);
  }
  await figma.setCurrentPageAsync(pg);pages.push(pg);
  const old={};for(const n of pg.children)if(n.type==='FRAME'&&n.getPluginData(key))old[n.getPluginData(key)]=n;
  for(const f of atlas.frames.filter(x=>x.b===i+1)){
   const n=old[f.id]||figma.createFrame();frames[f.id]=n;
   if(old[f.id])continue;
   n.setPluginData(key,f.id);n.name=f.id+'  /  '+f.title;n.resize(1440,900);n.clipsContent=true;
   n.x=(f.p<3?f.p-1:f.p===51?2:(f.p-3)%6)*1540;
   n.y=f.p<3||f.p===51?0:(1+Math.floor((f.p-3)/6))*1010;
   n.fills=solid(f.bg);
  }
  const first=frames[atlas.frames[i*51].id];
  pg.flowStartingPoints=[{nodeId:first.id,name:'Library · '+atlas.volumes[i]}]
 }
 let same=0,external=0,copy=0,paint=0,restored=0,verified=0;
 const updates=[];
 for(const f of atlas.frames){
  const fr=frames[f.id];
  if(fr.getPluginData('bound')!=='yes'||fr.getPluginData('plateV2')==='yes')continue;
  const item=f.nodes.find(x=>x.t==='i'&&atlas.revised.includes(x.k));
  if(!item)continue;
  const plate=fr.children.find(x=>x.name===item.name&&x.type==='RECTANGLE'&&x.getPluginData(key)==='partial');
  if(!plate || plate.fills.length!==1 || plate.fills[0].type!=='IMAGE')throw Error('Check plate '+f.id);
  updates.push([fr,plate,item]);
 }
 if(updates.length){
  for(const [fr,plate,item] of updates){
   const h=figma.createImage(figma.base64Decode(encoded[item.k])).hash;
   plate.fills=[{type:'IMAGE',imageHash:h,scaleMode:'FIT'}];
   if(plate.fills[0].imageHash!==h)throw Error('Missing plate on '+fr.name);
   fr.setPluginData('plateV2','yes');restored++
  }
  figma.commitUndo()
 }

 for(const page of pages){
  await figma.setCurrentPageAsync(page);
  for(const f of atlas.frames.filter(a=>a.b===pages.indexOf(page)+1)){
   const n=frames[f.id];
   if(n.getPluginData('bound')==='yes'){
     const hot=n.children.filter(x=>x.name.indexOf('Go to / ')===0);
     if(hot.length!==f.links.length)throw Error('Link count changed on '+f.id);
     for(const button of hot){
      const read=typeof button.getInteractionsAsync==='function'?await button.getInteractionsAsync():button.reactions;
      if(!read[0]||!read[0].actions[0])throw Error('Unbound link on '+f.id);
      verified++
     }
     continue;
   }
   status('Binding '+page.name+'\n'+f.id+'  /  '+f.title+'\n'+(same+external)+' verified connections');
   for(const child of n.children.slice())if(child.getPluginData(key)==='partial')child.remove();
   for(const item of f.nodes){
    let o=item.t==='t'?figma.createText():figma.createRectangle();
    n.appendChild(o);o.setPluginData(key,'partial');o.name=item.name;o.x=item.x;o.y=item.y;
    if(item.t==='t'){
     const s=atlas.styles[item.style];o.fontName=fontMap[s[0]];await o.setTextStyleIdAsync(styles[item.style].id);
     o.textAutoResize='WIDTH_AND_HEIGHT';o.characters=item.s;
     if(o.width>item.w+2)issues.push(f.id+' '+item.name+' '+Math.round(o.width)+'/'+item.w);
     o.textAutoResize='NONE';o.resize(item.w,item.h);o.textAlignHorizontal=item.align.toUpperCase();o.fills=solid(item.c);copy++
    }else{
     o.resize(item.w,item.h);
     if(item.t==='r')o.fills=solid(item.c);
     else{
      if(!art[item.k])art[item.k]=figma.createImage(figma.base64Decode(encoded[item.k])).hash;
      o.fills=[{type:'IMAGE',imageHash:art[item.k],scaleMode:item.k[0]==='S'?'FIT':'FILL'}];paint++
     }
    }
   }
   for(const l of f.links){
    const target=frames[l.to];if(!target||target===n)throw Error('Unresolved '+l.to);
    const a=figma.createRectangle();n.appendChild(a);a.setPluginData(key,'partial');a.name='Go to / '+l.name;
    a.resize(l.w,l.h);a.x=l.x;a.y=l.y;a.fills=[{type:'SOLID',color:rgb('ffffff'),opacity:0.001}];
    const other=target.parent.id!==page.id;
    await wire(a,target,other,frames[l.to.slice(0,2)+'-01']);
    if(other)external++;else same++
   }
   n.setPluginData('plateV2','yes');n.setPluginData('bound','yes')
  }
  figma.commitUndo()
 }
 await figma.setCurrentPageAsync(pages[0]);figma.currentPage.selection=[frames['01-01']];figma.viewport.scrollAndZoomIntoView([frames['01-01']]);
 const counts=pages.map(p=>p.children.filter(n=>n.getPluginData('bound')==='yes').length);
 const report=verified?counts.join(' / ')+' frames\n'+restored+' illustrations revised\n'+verified+' links read back\nLibrary '+frames['01-01'].id:counts.join(' / ')+' frames\n'+copy+' text layers • '+paint+' image layers\n'+Object.keys(styles).length+' styles • '+Object.keys(art).length+' images\n'+same+' local links • '+external+' cross-book links\n'+issues.length+' text width warnings\n'+issues.slice(0,2).join('\n')+'\nLibrary '+pages[0].id+' → '+frames['01-01'].id+'\n'+pages.map((p,i)=>p.id+' / '+frames[atlas.frames[51*i+1].id].id).join('    ');
 status(report);figma.root.setPluginData(key,report)
}
bind().catch(e=>status('Stopped safely. '+msg(e)+'\n'+(e.stack||'').slice(0,400)));
