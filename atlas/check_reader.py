"""Offline Chromium QA. Run python atlas/check_reader.py with Playwright and Chromium installed."""
from pathlib import Path
from urllib.parse import urlsplit
import json
import os
import sys
from playwright.sync_api import sync_playwright, TimeoutError as PWTimeout

root = Path(__file__).resolve().parent
url = (root / "reader/index.html").as_uri()
studio = '--studio' in sys.argv
if studio:
    url += '?studio'
proof = root / "proof" / "reader-audit.json"
proof.parent.mkdir(exist_ok=True)
issues = []
report = {"issues": issues}


def expect(check, label):
    if not check:
        issues.append(label)


with sync_playwright() as pw:
    path = os.getenv("CHROMIUM_BINARY")
    if not path:
        shells = sorted((Path.home() / "Library/Caches/ms-playwright").glob(
            "chromium_headless_shell-*/*/chrome-headless-shell"))
        if shells:
            path = str(shells[-1])
    browser = pw.chromium.launch(executable_path=path, headless=True)
    report['engine'] = 'Chromium ' + browser.version
    pg = browser.new_page(viewport={'width': 1512, 'height': 982})
    pg.set_default_timeout(2500)
    pg.on('pageerror', lambda err: issues.append(str(err)[:180]))
    pg.on('requestfailed', lambda req: issues.append(f'Load failed {urlsplit(req.url).path.split("/")[-1]} {req.failure}') if req.failure != 'net::ERR_ABORTED' else None)
    pg.on('request', lambda req: issues.append('External request') if req.url.startswith('http') else None)
    pg.goto(url + '#01-01')
    report['frame_count'] = pg.evaluate("atlas.frames.length")
    pg.evaluate("document.fonts.ready.then(()=>true)")
    pg.locator('main a[href="#01-03"]').first.click()
    pg.locator('main a[href="#01-04"]').first.click()
    pg.wait_for_function("current.id==='01-04'")
    pg.evaluate("document.fonts.ready.then(()=>true)")
    report['fonts'] = pg.evaluate("Array.from(document.fonts,f=>[f.family,f.status])")
    for w,h in [(1280,800),(1440,900),(1512,982),(1728,1117)]:
        pg.set_viewport_size({'width':w,'height':h})
        pg.wait_for_timeout(60)
        expect(pg.evaluate('''()=>{
          const r=document.querySelector("main").getBoundingClientRect()
          return r.x>=-1 && r.y>=47 && r.right<=innerWidth+1 && r.bottom<=innerHeight+1 &&
           [...document.querySelectorAll("nav>*")].every(el=>el.getBoundingClientRect().right<=innerWidth+1)
        }'''),f'Screen extends outside {w}x{h}')
    report['viewports'] = ['1280x800','1440x900','1512x982','1728x1117']
    pg.locator('#lensToggle').click()
    expect(pg.locator('#lens').is_visible(),'No discovery cover')
    pg.locator('#lens').click()
    expect(not pg.locator('#lens').count(),'Cover failed to clear')
    pg.keyboard.press('ArrowRight')
    pg.wait_for_function("current.id==='01-05'")
    expect(pg.locator('#lens').is_visible(),'Cover missing after navigation')
    pg.locator('#lensToggle').click()
    pg.keyboard.press('ArrowLeft')
    pg.wait_for_function("current.id==='01-04'")
    pg.go_back()
    pg.wait_for_function("current.id==='01-05'")
    pg.keyboard.press('Home')
    pg.wait_for_function("current.id==='01-01'")
    pg.keyboard.press('/')
    pg.locator('input').fill('nevermatchxyz')
    expect(not pg.locator('#items a').count(), 'Empty search')
    pg.locator('input').fill('lamp louse')
    pg.locator('#items a[href="#01-04"]').first.click()
    pg.wait_for_function("current.id==='01-04'")
    pg.locator('main a[href="#01-51"]').first.click()
    pg.locator('main a[href="#06-07"]').first.click()
    pg.wait_for_function("current.id==='06-07'")
    report['verified_controls'] = ['Hide discoveries', 'Reveal', 'Hide next', 'Show discoveries', 'ArrowRight', 'ArrowLeft', 'Back', 'Home', 'Search', 'No results', 'Open result']
    report['afterimage_path']=['01-04','01-51','06-07']
    pg.locator('#sound').click()
    try:
        pg.wait_for_function("!audio.paused && audio.currentTime > 0")
        report['audio_started'] = True
    except PWTimeout:
        issues.append('Audio did not start')
        report['audio_started'] = False
    pg.locator('#shelf').click()
    pg.wait_for_function("current.id==='06-01'")
    pg.locator('main a[href="#06-09"]').first.click()
    try:
        pg.wait_for_function("audio.src.endsWith('2.mp3') && !audio.paused && audio.currentTime>0")
        report['audio_changed'] = True
    except PWTimeout:
        report['audio_changed'] = False
        issues.append('Audio did not change')
    if pg.locator('#sound').get_attribute('aria-pressed')=='true':
        pg.locator('#sound').click()
    expect(pg.evaluate("audio.paused && !on"), 'Audio pause')
    pg.locator('#shelf').click()
    pg.wait_for_function("current.id==='06-01'")
    report['navigation'] = pg.evaluate('''async()=>{
      let n=0,visited=0,blocked=[]
      async function go(a,id) {
        if (!a) throw Error('No destination '+id)
        const r=a.getBoundingClientRect()
        if(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)!==a)blocked.push(current.id+" to "+id)
        const changed=new Promise(resolve=>addEventListener('hashchange',resolve,{once:true}))
        a.click()
        await changed
        if(current.id!==id) throw Error("Wrong destination "+current.id+" expected "+id)
        n++
      }
      const link=id=>document.querySelector('main a[href="#'+id+'"]')
      for (let b=1;b<=8;b++) for(let ch=0;ch<8;ch++) {
         const id=p=>'0'+b+'-'+String(p).padStart(2,'0')
         const p=3+ch*6
         await go(link(id(p)),id(p))
         await go(link(id(p+1)),id(p+1))
         await go(link(id(1)),id(1))
         visited++
      }
      return {actions:n,chapters:visited,blocked}
    }''')
    expect(not report['navigation']['blocked'], 'Blocked links')
    report['layout']=pg.evaluate('''async()=>{
       const frames=atlas.frames
       const ids=new Set(frames.map(f=>f.id))
       const broken=[],overflow=[],edge=[],images=new Set(),blocked=[]
       const textStyles={}
       let links=0
       for (const f of frames) {
         history.replaceState(null,'','#'+f.id)
         draw()
         for (const l of f.links) {links++; if (!ids.has(l.to))broken.push([f.id,l.to])}
         const main=document.querySelector('main'),mr=main.getBoundingClientRect()
         for (const a of main.querySelectorAll('a')) {
           const r=a.getBoundingClientRect()
           if(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)?.getAttribute('href')!==a.getAttribute('href'))blocked.push([f.id,a.title])
         }
         const children=[...main.children]
         for(let i=0;i<f.nodes.length;i++) {
            const n=f.nodes[i],el=children[i]
            if (n.t==='i') images.add(el.src)
            if (n.t!=='t')continue
            const sw=el.scrollWidth-el.clientWidth,sh=el.scrollHeight-el.clientHeight
            if(sw>2||sh>2) {
              overflow.push([f.id,n.name,sw,sh])
              textStyles[n.name]=(textStyles[n.name]||0)+1
            }
            const rng=document.createRange()
            rng.selectNodeContents(el)
            const r=rng.getBoundingClientRect()
            if (r.left<mr.left-1||r.top<mr.top-1||r.right>mr.right+1||r.bottom>mr.bottom+1)edge.push([f.id,n.name])
         }
       }
       const missing=[]
       await Promise.all([...images].map(async src=>{
          const i=new Image();i.src=src
          try{await i.decode()}catch(e){missing.push(src.split('/').pop())}
       }))
       return {links,broken,blockedCount:blocked.length,blockedSamples:blocked.slice(0,10),images:images.size,missing,overflowCount:overflow.length,textStyles,overflowSamples:overflow.slice(0,10),edge:edge.slice(0,10)}
    }''')
    for key in ('broken','missing','edge','blockedCount'):
        expect(not report['layout'][key],key)
    expect(not report['layout']['overflowCount'],'Declared text box overrun')
    report['extras'] = {str(f.name):f.exists() for f in [root/'model/compare.html',root.parent/'output/pdf/Anemoia.pdf']}
    expect(pg.locator('[data-studio]:visible').count() == (3 if studio else 0), 'Unexpected studio links')
    if studio:
        expect(all(report['extras'].values()), 'Missing 3D study or PDF')
    pg.set_default_timeout(5800)
    report['secret_leaves']=[]
    for i,(first,route,stop,home) in enumerate([
            ('01-51',['02-51','06-51','07-51'],'06-31','01-05'),
            ('03-51',['04-51','05-51','08-51'],'06-42','08-34')]):
        pg.evaluate("sessionStorage.clear()")
        pg.goto('about:blank')
        pg.goto(url+'#'+first)
        pg.reload()
        pg.set_viewport_size({'width':1280,'height':800})
        pg.wait_for_function('id=>current.id===id',arg=first)
        for dest in route+[stop]:
            pg.locator('#echo').click()
            pg.wait_for_function('id=>current.id===id',arg=dest)
        pg.locator('#echo').click()
        pg.locator('#echo[data-waiting]').click()
        expect(not pg.locator('#echo[data-waiting]').count(), 'Could not cancel')
        pg.locator('#echo').click()
        pg.wait_for_function("document.querySelector('#echo').textContent.includes('↗')")
        pg.locator('#echo').click()
        pg.wait_for_function('id=>current.id===id',arg=home)
        pg.reload()
        pg.locator('#echo').click()
        pg.locator('#return[open]').wait_for()
        pg.locator('#return img').evaluate("i=>i.decode()")
        pg.evaluate("document.fonts.ready.then(()=>true)")
        expect(pg.evaluate("""()=>{
          const d=document.querySelector('#return'),r=d.getBoundingClientRect()
          return r.x>=0 && r.y>=0 && r.right<=innerWidth+1 && r.bottom<=innerHeight+1 &&
             d.clientHeight>=d.scrollHeight-1 && document.querySelector('nav').scrollWidth<=innerWidth
          }"""),'Blocked end sheet '+home)
        pg.screenshot(path=str(root/'proof'/f'return-{9+i}.png'))
        report['secret_leaves'].append({'path':[first]+route+[stop,home],'title':pg.locator('#lostTitle').text_content()})
        pg.keyboard.press('Escape')
        expect(not pg.locator('#return[open]').count(),'Did not close end sheet')
    report['issues'] = issues[:15]
    browser.close()
proof.write_text(json.dumps(report, ensure_ascii=False,indent=2)+'\n')
print(json.dumps(report,ensure_ascii=False))
if issues:
    raise SystemExit(1)
