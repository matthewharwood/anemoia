"""Exercise the reader links, both reference views, assets and controls offline."""
import json,os
from pathlib import Path
from playwright.sync_api import sync_playwright
root=Path(__file__).resolve().parents[1]
with sync_playwright() as pw:
    path=os.getenv('CHROMIUM_BINARY')
    if not path:
        choices=sorted((Path.home()/'Library/Caches/ms-playwright').glob('chromium_headless_shell-*/*/chrome-headless-shell'))
        if choices:path=str(choices[-1])
    browser=pw.chromium.launch(executable_path=path,headless=True)
    pg=browser.new_page(viewport={'width':1280,'height':800})
    pg.set_default_timeout(4800)
    errors=[]
    pg.on('pageerror',lambda e:errors.append(str(e)))
    pg.on('request',lambda r: errors.append(r.url) if r.url.startswith('http') else None)
    pg.goto((root/'reader/index.html').as_uri()+'?studio#01-05')
    refs=pg.evaluate("""()=>{
       const pairs={}
       for(const f of frames){
         const study=f.nodes.find(n=>n.t==='i'&&n.k.startsWith('S'))
         if(!study)continue
         history.replaceState(null,'','#'+f.id)
         draw()
         pairs[f.id]=document.querySelector('#muse').href.split('#')[1]
         if(pairs[f.id]!==study.k.slice(1))throw Error(f.id)
       }
       history.replaceState(null,'','#01-05');draw()
       return pairs
    }""")
    assert len(refs)==320
    pg.click('#muse')
    pg.wait_for_function("document.querySelector('h1').textContent==='The fern snail'")
    assert pg.url.endswith('index.html#112')
    pg.evaluate('document.fonts.ready.then(()=>true)')
    pg.screenshot(path=str(root/'proof/muse.png'))
    results=pg.evaluate("""async pairs=>{
       const warnings=[]
       const resources=new Set()
       for(const s of shots){
          history.replaceState(null,'','#'+s.key);render()
          if(pairs[s.frame]!==s.key || !find('#reference').href.endsWith('#'+s.frame))throw Error(s.key)
          for(const sel of ['#study','#context']){
            const a=find(sel)
            if(a.firstChild.src!==a.href || !a.download.startsWith(s.take))throw Error(sel+s.key)
            resources.add(a.href)
          }
          for(const kind of ['pose','reveal']){
            find('#'+kind).click()
            if(find('#prompt').textContent+(kind==='pose'?' '+find('#keep').textContent:'')!==s[kind])throw Error(s.key)
            if(document.documentElement.scrollWidth>innerWidth)warnings.push(s.key)
          }
       }
       for(const url of resources){let img=new Image();img.src=url;await img.decode()}
       return {warnings,resources:resources.size,entries:shots.length}
    }""",refs)
    pg.select_option('select','634')
    pg.wait_for_function("document.querySelector('#keep').textContent.includes('Exactly four holes')")
    pg.click('#prev')
    pg.wait_for_url('**index.html#633')
    pg.click('#next')
    pg.wait_for_url('**index.html#634')
    pg.wait_for_function("document.getElementById('reference').href.endsWith('reader/index.html#06-19')")
    pg.click('#reference')
    pg.wait_for_url('**reader/index.html#06-19')
    pg.wait_for_function("typeof current!=='undefined'&&current.title.includes('mother-of-pearl')")
    results['return']=pg.url.split('#')[1]
    results['errors']=errors
    assert not errors and not results['warnings'],results
    print(results)
    (root/'proof/muse.json').write_text(json.dumps(results,indent=2)+'\n')
    browser.close()
