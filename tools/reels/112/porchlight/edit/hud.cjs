const {chromium}=require('../../../../../web/node_modules/playwright')
const fs=require('fs'),path=require('path'),{once}=require('events')
const T=path.resolve(__dirname,'../../../../../tmp/passage/porch')
const F=path.join(process.env.HOME,'Library/Fonts')
const theme={wood:"PPWoodland-Regular",mono:"PPFraktionMono-Regular",sans:"PPNeueMontreal-Regular"}
const start=async()=>{
  const b=await chromium.launch({channel:"chrome",headless:true})
  try{
    const p=await b.newPage({viewport:{width:1080,height:1920}})
    await p.setContent('<style>body{margin:0}</style><canvas width="1080" height="1920"></canvas>')
    for(let k of Object.keys(theme)){
       const url='url(data:font/ttf;base64,'+fs.readFileSync(F+'/'+theme[k]+'.ttf').toString('base64')+')'
       await p.evaluate(async({k,url})=>{const face=new FontFace(k,url);await face.load();document.fonts.add(face)}, {k,url})
    }
    for(let name of ['hud','animate'])await p.addScriptTag({path:__dirname+'/'+name+'.js'})
    const render=async t=>Buffer.from(await p.evaluate(t=>{window.draw(t);return document.querySelector('canvas').toDataURL().split(',')[1]},t),'base64')
    if(process.argv[2]==='--demo'){
       for(let f of [121,181,214,272,329,386,452,527,594,689])fs.writeFileSync(T+'/ui-'+f+'.png',await render(f/24))
    }else{
       const blank=await render(0)
       for(let f=0;f<720;f++){
         const u=f<103 || (f>=628&&f<652)?blank:await render(f/24)
         if(!process.stdout.write(u))await once(process.stdout,'drain')
       }
    }
  }finally{await b.close()}
}
start().catch(err=>{console.error(err);process.exit(1)})
