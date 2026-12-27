// Data in code.js is emitted by edit/book.py from the proofed PDF layout.
// This local development plugin appends only new top-level storyboard frames.
const slug='porchlight112v1', prefix='112   /   Porchlight   /   ';
const clean=s=>s.toLowerCase().replace(/[^a-z0-9]/g,'');
const color=c=>({r:parseInt(c.slice(0,2),16)/255,g:parseInt(c.slice(2,4),16)/255,b:parseInt(c.slice(4),16)/255});
const fill=c=>[{type:'SOLID',color:color(c)}];
const step=x=>String(x<10?'0':'')+String(x);
const fmt=n=>n.id.replace(/:/g,'-');
const forms={},images={},fonts={},warnings=[],created=[];
let links=0,placed=0,copies=0,stored=0,shortcuts=0;
async function run(){
  const id=projectKey;
  if(!id)throw Error('Set ANEMOIA_FIGMA_FILE_KEY and rebuild the local plugin.');
  if(figma.fileKey&&figma.fileKey!==id)throw Error('Open the original anemoia field guides first.');
  const pg=figma.root.children.find(p=>/neighbours in the mist|monsters & creatures/i.test(p.name));
  if(!pg)throw Error('No matching field-guide volume in this file.');
  await figma.setCurrentPageAsync(pg);
  const prior=pg.children.filter(n=>n.type==='FRAME');
  const anchor=prior.find(n=>/the fern snail/i.test(n.name));
  if(!anchor||!prior.some(n=>/^01-01/.test(n.name)))throw Error('Missing entry 112 or the local library.');
  const existing=prior.filter(n=>n.name.indexOf(prefix)===0);
  if(existing.length){
     if(existing.length!==14||existing.some(n=>n.getPluginData(slug)!=='done'))throw Error('Earlier custom frames detected. Nothing was overwritten.');
     const index=existing.find(fr=>fr.name.indexOf(prefix+'02')===0);
     const cue=index.children.find(ch=>ch.type==='TEXT'&&ch.characters.indexOf('SELECT A PICTURE')>=0);
     if(cue&&typeof index.createInteractionAsync!=='function'){
        await figma.loadFontAsync(cue.fontName);
        cue.characters=cue.characters.replace('SELECT A PICTURE','SELECT A TITLE');
        cue.name=cue.characters;
     }
     const six=index.children.filter(ch=>ch.type==='TEXT'&&/^(A favour|The loan|Folded wings|A skin of dew|Follow the lamp|The kitchen)$/.test(ch.characters));
     for(const label of six){
       if(typeof index.createInteractionAsync==='function')continue;
       const h=label.getRangeHyperlink(0,label.characters.length);
       if(h&&h.type==='NODE'){await figma.loadFontAsync(label.fontName);label.textDecoration='UNDERLINE';}
     }
     figma.currentPage.selection=[existing[0]];
     figma.viewport.scrollAndZoomIntoView(existing.slice(0,2));
     figma.closePlugin('Verified the Porchlight index and preserved all 14 boards at '+fmt(existing[0]));return;
  }
  const available=(await figma.listAvailableFontsAsync()).map(x=>x.fontName)
  for(const key of Object.keys(book.fonts)){
    const a=book.fonts[key];
    const m=available.find(f=>clean(f.family)===clean(a[0])&&clean(f.style)===clean(a[1]))||available.find(f=>clean(f.family)===clean(a[0]+a[1])&&f.style==='Regular');
    if(!m)throw Error('Missing font '+a.join(' '));
    await figma.loadFontAsync(m);fonts[key]=m;
  }
  for(const k of Object.keys(book.art)) images[k]=figma.createImage(figma.base64Decode(book.art[k])).hash;
  const previousFlows=pg.flowStartingPoints.slice();
  const base=Math.round(Math.max(0,...pg.children.map(n=>n.x+n.width)))+220;
  try {
    for (const f of book.pages) {
      const frame=figma.createFrame();
      created.push(frame);forms[f.n]=frame;
      frame.name=prefix+step(f.n)+'   /   '+f.title;
      frame.x=base+((f.n-1)%4)*1540;frame.y=anchor.y+Math.floor((f.n-1)/4)*1010;
      frame.resize(1440,900);frame.fills=fill(f.bg);frame.clipsContent=true;
      frame.setPluginData(slug,'building');
      for(const o of f.nodes) {
        let n;
        if(o.t==='t'){
          n=figma.createText();frame.appendChild(n);n.fontName=fonts[o.font];
          n.fontSize=o.size;n.lineHeight={unit:'PIXELS',value:o.line};
          n.characters=(typeof frame.createInteractionAsync==="function"?o.s:o.s.replace("SELECT A PICTURE","SELECT A TITLE"));n.fills=fill(o.col);
          n.textAlignHorizontal=o.align.toUpperCase();
          n.textAutoResize='WIDTH_AND_HEIGHT';
          if(n.width>o.w+2){
            const k=Math.max(.93,(o.w-1)/n.width);
            n.fontSize=o.size*k;
            if(n.width>o.w+2)warnings.push('Page '+f.n+' width at '+o.name);
          }
          n.textAutoResize='HEIGHT';n.resize(o.w,o.h);
          if(n.height>o.h+2)warnings.push('Page '+f.n+' height at '+o.name);
          copies++;
        }else{
          n=figma.createRectangle();frame.appendChild(n);n.resize(o.w,o.h);
          if(o.t==='i'){n.fills=[{type:'IMAGE',scaleMode:'FILL',imageHash:images[o.key]}];placed++;}
          else n.fills=fill(o.col);
        }
        n.name=o.name;n.x=o.x;n.y=o.y;
      }
    }
    for(const p of book.pages)for(const l of p.links){
      const guide=typeof l.to==='string'&&l.to.indexOf('https://www.figma.com/design/')===0;
      const f=forms[p.n],ext=typeof l.to==='string'&&!guide,target=guide?anchor:(ext?null:forms[l.to]);
      if(ext&&!/^https:\/\/(www\.figma\.com|drive\.google\.com)\//.test(l.to))throw Error('Unexpected URL');
      if(!ext&&(!target||target===f))throw Error('Invalid link at '+p.n);
      if(typeof f.createInteractionAsync==='function'){
        const n=figma.createRectangle();f.appendChild(n);n.name='Go to / '+l.name;n.resize(l.w,l.h);
        n.x=l.x;n.y=l.y;n.fills=[{type:'SOLID',color:color('ffffff'),opacity:.001}];
        const action=ext?{type:'OPEN_URL',url:l.to,openInNewTab:true}:{type:'NAVIGATE_TO',destinationId:target.id,transition:{type:'DISSOLVE',easing:{type:'EASE_OUT'},duration:.16}};
        if((await n.getInteractionsAsync()).length)throw Error('Unexpected existing interaction');
        await n.createInteractionAsync({trigger:{type:'ON_CLICK'},actions:[action]});
        const q=(await n.getInteractionsAsync())[0],a=q.actions[0];
        if(q.trigger.type!=='ON_CLICK'||a.type!==action.type||(ext?a.url!==l.to:a.destinationId!==target.id))throw Error('Unverified destination on '+p.n);
        links++;
      }else{
        // Older desktop builds have text links. Keep every visible label usable.
        const labels=f.children.filter(n=>n.type==='TEXT'&&n.x+n.width/2>=l.x&&n.x+n.width/2<=l.x+l.w&&n.y+n.height/2>=l.y&&n.y+n.height/2<=l.y+l.h);
        const z=labels[labels.length-1];
        if(!z)throw Error('Missing text link at '+p.n+' / '+l.name);
        const link=ext?{type:'URL',value:l.to}:{type:'NODE',value:target.id};
        z.setRangeHyperlink(0,z.characters.length,link);
        if(p.n===2&&l.y===210)z.textDecoration="UNDERLINE";
        const test=z.getRangeHyperlink(0,z.characters.length);
        if(!test||test.value!==link.value)throw Error('Unreadable link '+l.name+' on '+p.n+' / '+(test&&test.type)+' / '+(test&&test.value));
        shortcuts++;
      }
    }
    if(links+shortcuts!==68)throw Error('Unexpected navigation count.');
    pg.flowStartingPoints=previousFlows.concat([{nodeId:forms[1].id,name:'112   /   Porchlight'}]);
    for(const l of previousFlows)if(!pg.flowStartingPoints.some(x=>x.nodeId===l.nodeId))throw Error('Legacy starting point missing');
    for(const frame of created){frame.setPluginData(slug,'done');stored++}
    figma.currentPage.selection=[forms[1]];
    figma.viewport.scrollAndZoomIntoView([forms[1],forms[2]]);
    const url='https://www.figma.com/design/'+id+'/anemoia?node-id='+fmt(forms[1]);
    const proto='https://www.figma.com/proto/'+id+'/anemoia?page-id='+fmt(pg)+'&node-id='+fmt(forms[1])+'&starting-point-node-id='+forms[1].id.replace(':','%3A')+'&scaling=scale-down&content-scaling=fixed';
    const stats=stored+' frames  ·  '+placed+' pictures  ·  '+copies+' text layers<br>'+links+' interactions  ·  '+shortcuts+' text links  ·  '+warnings.length+' warnings';
    figma.showUI('<body style="background:#102f2c;color:#fff9eb;font:15px/1.55 system-ui;padding:18px;margin:0"><div style="color:#f0c783">112 &nbsp; / &nbsp; ANEMOIA</div><h2 style="font:34px Georgia;margin:12px 0">Porchlight</h2>'+stats+'<p>Volume '+pg.id+' &nbsp; · &nbsp; Cover '+forms[1].id+' &nbsp; · &nbsp; Index '+forms[2].id+'</p><a style="color:#f0c783" href="'+url+'" target="_blank">Open design</a>'+((links+shortcuts)?' &nbsp; &nbsp; <a style="color:#f0c783" href="'+proto+'" target="_blank">Play storyboard</a>':'')+'<div style="font-size:12px;padding-top:8px">'+warnings.slice(0,4).join('<br>')+'</div></body>',{width:470,height:300,title:'Anemoia • Proof'});
  } catch(e){
    // Roll back only nodes made during this invocation.
    if(pg.flowStartingPoints.some(q=>created.some(x=>q.nodeId===x.id)))pg.flowStartingPoints=previousFlows;
    for(const f of created)if(!f.removed)f.remove();
    throw e;
  }
}
run().catch(e=>figma.closePlugin('Porchlight • '+String(e.message||e)));
