// The camera follows the film. Only four choices wait for the viewer.
// Coordinates use the finished portrait master at 1080 by 1920.
const el=id=>document.getElementById(id)
const m=el('film'), field=el('playfield'), scene=el('scene'), response=el('response')
const gates=[
 {open:111,hold:131,x:136,y:1526,action:'Take the jar'},
 {open:166,hold:189,x:307,y:1501,action:'Equip the middle pocket'},
 {open:359,hold:390,x:136,y:1526,action:'Assist the sweep'},
 {open:567,hold:600,x:136,y:1526,action:'Give Nella the jar'}
]
const labels=['offered','borrowed','equipped','catching','giving']
let beat=0, state='intro', caps=false, ready=false, drag=null, frame=0, retryTimer, lastCaption='', previous=''
function setState(next){
 state=next
 scene.dataset.state=state
 el('intro').hidden=state!=='intro'
 el('paused').hidden=state!=='paused'
 field.hidden=!['playing','waiting'].includes(state)
 el('pause').hidden=!['playing','paused'].includes(state)
 el('pause').textContent=state==='paused'?'Resume':'Pause'
 el('again').hidden=state!=='complete'
 el('assist').hidden=state!=='waiting'
 if(state==='waiting'){
  el('assist').textContent=gates[beat].action
  el('assist').setAttribute('aria-label',gates[beat].action)
 }
 if(state==='complete')scene.dataset.journal='porchlight'
 paint()
}
function paint(){
 const g=gates[beat]
 const isReady=!!g&&(state==='waiting'||(state==='playing'&&frame>=g.open))
 if(ready!==isReady||previous!==beat){
  ready=isReady;previous=beat
  field.dataset.ready=String(ready)
  field.dataset.beat=String(beat)
  if(ready){
   for(const id of ['ring','glow']){
    el(id).setAttribute('cx',g.x);el(id).setAttribute('cy',g.y)
   }
  }
 }
 el('halo').setAttribute('visibility',ready&&!drag?'visible':'hidden')
 let inventory=labels[beat]
 if(beat===3&&frame>=428)inventory='occupied'
 if(beat===4&&frame>=611)inventory='returned'
 scene.dataset.jar=inventory
 const text=caps&&!['intro','complete'].includes(state)&&subs.find(d=>frame/24>=d.a&&frame/24<d.b)
 const next=text?text.who+'  ·  '+text.words:''
 if(next!==lastCaption){el('caption').textContent=next;lastCaption=next}
 el('caption').style.bottom=(state==='waiting'||response.textContent)?'auto':''
 el('caption').style.top=(state==='waiting'||response.textContent)?'13%':''
}
function tip(s){
 clearTimeout(retryTimer)
 response.textContent=s
 // Keep the feedback between the guide and the rim, above the inventory.
 response.style.bottom=state==='waiting'?(beat===2?'48%':'56%'):''
 paint()
 if(s)retryTimer=setTimeout(()=>tip(''),2100)
}
function run(){
 setState('playing')
 m.play().catch(err=>{
  if(err.name==='AbortError')return
  if(state==='playing'){setState('paused');tip('Press Resume to continue.')}
 })
}
function draw(){
 if(state==='playing'&&!m.seeking){
  const f=Math.min(719,Math.floor(m.currentTime*24+.001))
  const g=gates[beat]
  if(g&&f>=g.hold){
   m.pause()
   frame=g.hold
   m.currentTime=(frame+.08)/24
   tip('');setState('waiting')
  }else if(f!==frame){frame=f;paint()}
 }
 requestAnimationFrame(draw)
}
function begin(){
 clearDrag();tip('')
 beat=0;frame=0;scene.dataset.journal=''
 if(m.currentTime>.001||m.ended)m.currentTime=0
 run()
}
function pause(){
 if(state==='paused'){run();return}
 if(state!=='playing')return
 m.pause();clearDrag();tip('');setState('paused')
}
function accept(){
 if(!ready||beat>=gates.length)return
 clearDrag()
 beat++
 tip('')
 if(state==='waiting')run()
 else paint()
}
function clearDrag(){
 if(drag&&field.hasPointerCapture(drag.id))field.releasePointerCapture(drag.id)
 drag=null
 el('trail').removeAttribute('d');el('tip').setAttribute('visibility','hidden')
}
function point(e){
 const r=field.getBoundingClientRect()
 return {x:(e.clientX-r.left)*1080/r.width,y:(e.clientY-r.top)*1920/r.height}
}
function inside(p,x,y,w,h){return Math.abs(p.x-x)<=w*.5&&Math.abs(p.y-y)<=h*.5}
const button=p=>inside(p,325,1520,650,265)
const onGlass=p=>inside(p,494,1300,590,825)
field.addEventListener('pointerdown',e=>{
 if(!ready||!e.isPrimary||e.button!==0||drag)return
 e.preventDefault()
 const p=point(e)
 if(beat===1){
  if(inside(p,307,1501,177,237)){accept();return}
  if(inside(p,136,1501,168,237)){tip('The viewing glass stays here. Choose the jar.');return}
  if(inside(p,476,1501,160,237)){tip('That pocket is empty. Choose the jar.');return}
  tip('Tap the jar in the middle.');return
 }
 if(beat===2){
  if(!button(p)&&!onGlass(p)){tip('Start on the jar and sweep up.');return}
  tip('')
  drag={id:e.pointerId,start:p,path:'M'+p.x+' '+p.y}
  field.setPointerCapture(e.pointerId)
  paint()
  return
 }
 if(button(p)||inside(p,555,1180,510,575)){accept();return}
 tip(beat===0?'Tap the jar on her palm.':'Tap the jar to give it back.')
})
field.addEventListener('pointermove',e=>{
 if(!drag||drag.id!==e.pointerId)return
 const p=point(e)
 drag.path+=' L'+p.x+' '+p.y
 el('trail').setAttribute('d',drag.path)
 el('tip').setAttribute('cx',p.x);el('tip').setAttribute('cy',p.y);el('tip').setAttribute('visibility','visible')
})
field.addEventListener('pointerup',e=>{
 if(!drag||drag.id!==e.pointerId)return
 const p=point(e),rise=drag.start.y-p.y,drift=Math.abs(drag.start.x-p.x)
 clearDrag()
 if(rise>=222&&drift<=rise*.86){accept();return}
 tip('The jar is still open. Try a longer upward sweep.')
})
for(const evt of ['lostpointercapture','pointercancel']){
 field.addEventListener(evt,()=>{if(drag){clearDrag();paint()}})
}
el('cc').onclick=()=>{caps=!caps;el('cc').setAttribute('aria-pressed',String(caps));paint()}
el('assist').onclick=accept
el('pause').onclick=el('resume').onclick=pause
el('enter').onclick=el('again').onclick=begin
m.onended=()=>{clearDrag();beat=4;frame=719;tip('');setState('complete')}
m.onerror=()=>{response.textContent='Open this page beside Anemoia-Porchlight.mp4.'}
document.addEventListener('visibilitychange',()=>{if(document.hidden&&state==='playing')pause()})
document.addEventListener('keydown',e=>{
 if(e.metaKey||e.ctrlKey||e.altKey||e.repeat)return
 if(e.key==='c'||e.key==='C'){el('cc').click();return}
 if(e.key!==' '&&e.key!=='Enter')return
 if(e.target.matches('a,button')&&!e.target.hidden&&e.target.getClientRects().length&&e.target.matches(':focus-visible'))return
 e.preventDefault()
 if(state==='intro'||state==='complete')begin()
 else if(state==='waiting'||(ready&&e.key==='Enter'))accept()
 else if(e.key===' '||state==='paused')pause()
})
setState('intro')
draw()
