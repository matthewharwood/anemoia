// Two secret leaves for the local reader. Only visited codas and completed
// gestures live in this tab. The proposed game has a separate physical model.
const paths = [
  {id:'IX', books:[1,2,6,7],
   clues:['Follow the dancers','Look through the copper','Find the missing pupil','Listen under the fern'],
   toward:'Return to the paper star', at:'06-31', gesture:'Cover the station clock', seconds:2,
   still:'The whistle draws breath', away:'Follow the tracks to the fern', home:'01-05',
   reveal:'Look down the stair', title:'The train that came to fetch you',
   alt:'A small figure waits by a ticket barrier under the spiral roof of a snail shell.',
   prose:'The train stands quite still. It is the platform that comes curling towards you, a carriage length at a time. At the barrier a child in your old school coat holds out a dry red sock. Someone has stitched your name inside.',
   last:'I turn the label over twice. I didn’t learn to make my letters that way until I was thirty.'},
  {id:'X', books:[3,4,5,8],
   clues:['Find the chair in the rain','Listen for a second guest','Follow the little storm','Look below the waterline'],
   toward:'Return to the warm board', at:'06-42', gesture:'Set the postcard under the chair', seconds:3,
   still:'The soup is settling', away:'Follow the tide to the binder', home:'08-34',
   reveal:'Tip the paper island', title:'A plate kept warm',
   alt:'A kitchen unfolds out of wet floral paper. Buttered toast and a plate of crusts wait for two.',
   prose:'The spoon comes up. So does the tide. On the third spoonful the flowers in the wallpaper part and a little kitchen unfolds, still warm from the oven. Someone has cut the toast into soldiers. The crusts are on the other plate.',
   last:'I used to ask who ate them. This morning I remember which side of the table I sat on.'}
]
const savedKey='anemoia.reader.leaves.v1'
let leaves=new Set(),stillness
try{leaves=new Set(JSON.parse(sessionStorage.getItem(savedKey)||'[]'))}catch{}
function keep(leaf){
 leaves.add(leaf)
 try{sessionStorage.setItem(savedKey,JSON.stringify([...leaves]))}catch{}
}
function trace(f){
 clearTimeout(stillness)
 const old=document.getElementById('echo'), cue=document.createElement('button')
 cue.id='echo';cue.setAttribute('aria-live','polite')
 old.replaceWith(cue)
 const sheet=document.getElementById('return')
 if(sheet.open)sheet.close()
 const go=(text,to)=>{cue.textContent=text+'  ↗';cue.onclick=()=>{location.hash=to}}
 const ending=f.p===51
 if(ending)keep(f.b)
 for(const p of paths){
  const here=ending&&p.books.includes(f.b)
  const ready=p.books.every(b=>leaves.has(b))
  if(here && !ready){
   const i=p.books.indexOf(f.b)
   let j=(i+1)%4
   while(leaves.has(p.books[j]))j=(j+1)%4
   go(p.clues[(j+3)%4],'0'+p.books[j]+'-51')
   return
  }
  if(!ready)continue
  const done=leaves.has(p.id)
  if(here){go(done?p.away:p.toward,done?p.home:p.at);return}
  if(f.id===p.at){
   if(done){go(p.away,p.home);return}
   cue.textContent=p.gesture
   cue.onclick=()=>{
    if(cue.hasAttribute('data-waiting')){trace(f);document.getElementById('echo').focus();return}
    cue.toggleAttribute('data-waiting',true)
    cue.style.setProperty('--time',p.seconds+'s')
    cue.textContent=p.still+'…  ×'
    cue.title='Move away'
    stillness=setTimeout(()=>{
     keep(p.id);cue.removeAttribute('data-waiting');cue.title=''
     go(p.away,p.home)
    },p.seconds*1000)
   }
   return
  }
  if(f.id===p.home&&done){
   cue.textContent=p.reveal+'  +'
   cue.onclick=()=>{
    const art=sheet.querySelector('img')
    art.src='../art/'+p.id+'.png';art.alt=p.alt
    sheet.querySelector('small').textContent='AFTERIMAGE   /   '+p.id+'     ·     ON RETURN'
    sheet.querySelector('h1').textContent=p.title
    sheet.querySelector('p').textContent=p.prose
    sheet.querySelector('blockquote').textContent=p.last
    sheet.showModal()
   }
   return
  }
 }
}
