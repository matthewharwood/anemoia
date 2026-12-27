const {chromium}=require('../../../../../web/node_modules/playwright')
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {pathToFileURL}=require('node:url')
const T=path.resolve(__dirname,'../../../../../tmp/passage/porch')
const url=pathToFileURL(path.resolve(__dirname,'../try.html')).href
fs.mkdirSync(T,{recursive:true})
async function test(browser,{touch=false,speed=1,keys=false,tag='desktop'}){
 const p=await browser.newPage({viewport:touch?{width:390,height:844}:{width:1440,height:900},isMobile:touch,hasTouch:touch,deviceScaleFactor:1})
 const errors=[]
 p.on('pageerror',e=>errors.push(e.message))
 p.setDefaultTimeout(13000)
 await p.goto(url)
 await p.waitForFunction(()=>document.getElementById('film').readyState>1)
 await p.evaluate(speed=>{document.querySelector('video').playbackRate=speed},speed)
 const box=await p.locator('#scene').boundingBox()
 const pt=(x,y)=>[box.x+x*box.width/1080,box.y+y*box.height/1920]
 const press=async(x,y)=>touch?await p.touchscreen.tap(...pt(x,y)):await p.mouse.click(...pt(x,y))
 const click=async id=>touch?await p.tap(id):await p.click(id)
 const screen=async name=>p.screenshot({path:path.join(T,'quest-'+tag+'-'+name+'.png')})
 const wait=async (state,jar)=>p.waitForFunction(([s,j])=>{
    const el=document.getElementById('scene');return el.dataset.state===s&&el.dataset.jar===j&&!document.getElementById('film').seeking
 },[state,jar])
 const at=async (jar,n)=>{
   await wait('waiting',jar)
   const head=await p.evaluate(()=>document.querySelector('video').currentTime*24)
   assert.ok(Math.abs(head-n)<.3,head+' while waiting '+n)
   await screen(jar)
   console.log(tag,jar,n)
 }
 const drag=async (from,to)=>{
  if(touch){
   const c=await p.context().newCDPSession(p)
   const event=async(type,[x,y])=>c.send('Input.dispatchTouchEvent',{type,touchPoints:type==='touchEnd'?[]:[{x,y}]})
   await event('touchStart',from)
   await event('touchMove',to)
   await event('touchEnd',to)
   await c.detach()
  }else{
   await p.mouse.move(...from)
   await p.mouse.down()
   await p.mouse.move(...to,{steps:7})
   await p.mouse.up()
  }
 }
 try{
  await screen('cover')
  if(!keys)await click('#cc')
  if(keys)await p.keyboard.press('Enter')
  else await click('#enter')
  await wait('playing','offered')
  await p.waitForFunction(()=>document.getElementById('film').currentTime>.33)
  if(!keys){
    await click('#pause');await wait('paused','offered')
    await click('#resume')
  }
  await at('offered',131)
  if(keys)await p.keyboard.press('Enter')
  else await press(507,1088)
  await at('borrowed',189)
  if(keys)await p.keyboard.press('Enter')
  else{
    await press(138,1510)
    assert.match(await p.locator('#response').innerText(),/viewing glass/)
    await press(481,1501)
    assert.match(await p.locator('#response').innerText(),/pocket is empty/)
    await screen('wrong')
    await press(308,1502)
  }
  await at('equipped',390)
  if(keys)await p.keyboard.press('Enter')
  else{
    await drag(pt(428,1240),pt(432,1598))
    assert.match(await p.locator('#response').innerText(),/still open/)
    await wait('waiting','equipped')
    await screen('retry')
    await drag(touch?pt(135,1522):pt(502,1280),touch?pt(156,1138):pt(405,551))
  }
  await wait('playing','occupied')
  await at('occupied',600)
  if(keys)await p.keyboard.press('Enter')
  else await press(135,1522)
  await wait('complete','returned')
  assert.equal(await p.locator('#scene').getAttribute('data-journal'),'porchlight')
  await screen('complete')
  await click('#again')
  await wait('playing','offered')
  assert.equal(await p.locator('#scene').getAttribute('data-journal'),'')
  assert.deepEqual(errors,[])
  console.log(tag,'complete, reset and error checks passed')
 }catch(e){await screen('error');throw e}finally{await p.close()}
}
async function main(){
 const b=await chromium.launch({channel:'chrome',headless:true})
 try{
  const runs=await Promise.allSettled([test(b,{tag:'desktop',speed:1}),test(b,{touch:true,tag:'touch',speed:3}),test(b,{keys:true,tag:'keyboard',speed:3})])
  runs.forEach(r=>{if(r.status==='rejected'){console.error(r.reason);process.exitCode=1}})
 }finally{await b.close()}
}
main().catch(e=>{console.error(e);process.exit(1)})
