"""One editorial source, three editions. Run from any directory on the design Mac."""
import json,base64,os,csv,sys,math
from pathlib import Path
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics as metrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor
from PIL import Image
from functools import lru_cache
root=Path(__file__).resolve().parent
os.chdir(root)
draft='--proof' in sys.argv
def read(p):return json.loads(Path(p).read_text())
books=[read(f'books/{i}.json') for i in range(1,9)]
arc=read('arc.json')
cats=['Monsters & Creatures','Warriors & Weapons','Dungeons & Tombs','Wizards & Spells','Beasts & Behemoths','Dragons & Treasures','Places & Portals','Artificers & Alchemy']
live=[0,3,5,3,0,0,5,3]
R='I II III IV V VI VII VIII'.split()
forest='102F2C';ink='162F2A';gold='EBC789';reed='765328';paper='FBF8EE';mist='C0D5C4';sage='C6C7A9';green='236756';sky='E6F2E5';bark='213B34';pale='F2EBDD'
palette=['22583F','3C504E','3D3C59','563E5C','38533F','764837','22525B','51472C']
fonts={'wood':['PP Woodland','Regular'],'text':['PP Eiko','Regular'],'note':['PP Editorial New','Italic'],'sans':['PP Neue Montreal','Regular'],'mono':['PP Fraktion Mono','Regular']}
for font,(fam,style) in fonts.items():
    fpath=Path.home()/'Library/Fonts'/(fam.replace(' ','')+'-'+style+'.ttf')
    metrics.registerFont(TTFont(font,str(fpath)))
styles={'Display':('wood',82,94),'Title':('wood',60,68),'Heading':('wood',47,54),'Section':('wood',35,42),'Item':('wood',29,36),'Story':('text',23,33),'Essay':('text',21,31),'Quote':('note',30,37),'Copy':('sans',21,27),'Brief':('sans',19,25),'Small':('sans',17,22),'Index':('mono',15,20),'Label':('mono',16,23),'Folio':('mono',18,25)}
@lru_cache(None)
def width(style,s):return metrics.stringWidth(s,styles[style][0],styles[style][1])
def wrap(style,s,w):
    lines=[]
    for p in s.split('\n'):
        a=''
        for t in p.split():
            test=(a+' '+t).strip()
            if width(style,test)>w*.976 and a:lines.append(a);a=t
            else:a=test
        lines.append(a)
    return lines
def label(s):return str(s).zfill(2)
def idof(b,p):return f'{b:02}-{p:02}'
def novel(b,c):return idof(b,3+(c-1)*6)
def asset(s):
    if (Path('reader/img')/(s+'.jpg')).exists():return s
    if draft:return 'movie-000'
    raise ValueError(s)
def pic(x,y,w,h,k,name='Chapter painting'):
    f['nodes'].append(dict(t='i',name=name,x=x,y=y,w=w,h=h,k=asset(k)))
def rect(x,y,w,h,c,name='Rule'):
    f['nodes'].append(dict(t='r',x=x,y=y,w=w,h=h,c=c,name=name))
def hit(x,y,w,h,to,name):
    if f['id']!=to:f['links'].append(dict(x=x,y=y,w=w,h=h,to=to,name=name))
def txt(x,y,w,s,style='Label',c=ink,align='left',limit=1000,role=None):
    lines=wrap(style,s,w); rows=len(lines); h=rows*styles[style][2]
    long=max(width(style,l) for l in lines)
    if h>limit or long>w+1 or y+h>901 or x+w>1441:errors.append((f['id'],role or style,round(long),w,h,limit,s[:32]))
    f['nodes'].append(dict(t='t',x=x,y=y,w=w,h=h,s='\n'.join(lines),style=style,c=c,align=align,name=role or style))
    return y+h
def face(x,y,w,s,ss,col,align='left',role='Title'):
    key=next((z for z in ss if width(z,s)<=w*.97),ss[-1]);return txt(x,y,w,s,key,col,align,styles[key][2],role)
def new(b,p,name,bg,chapter=0):
    global f
    f=dict(b=b,p=p,id=idof(b,p),chapter=chapter,title=name,bg=bg,nodes=[],links=[]);frames.append(f)
def footer(b,p,ch=0,dark=False):
    col=paper if dark else ink; alt=gold if dark else reed
    rect(48,821,1344,1,'62786A' if dark else sage)
    txt(48,849,156,'ALL BOOKS','Label',alt);hit(34,832,158,52,idof(b,1),'All eight books')
    txt(203,849,134,'CONTENTS','Label',alt);hit(189,832,139,52,idof(b,2),'This volume')
    if ch and p!=51:
        txt(345,849,148,'CHAPTER '+label(ch),'Label',alt);hit(330,832,150,52,novel(b,ch),'Chapter index')
    else:
        txt(344,849,160,'AFTERIMAGE','Label',alt);hit(329,832,165,52,idof(b,51),'Hidden connections')
    for i in range(8):
        x=523+i*50
        if i+1==ch:rect(x,880,34,3,alt)
        txt(x,849,34,label(i+1),'Label',col if i+1!=ch else alt,'center')
        hit(x-6,832,46,52,novel(b,i+1),'Open '+arc[i][0])
    txt(1000,849,108,'PREV','Label',alt,'center');hit(995,832,116,52,idof(b,p-1),'Previous page')
    txt(1114,849,109,label(p)+' / 51','Label',col,'center')
    if p<51:link=idof(b,p+1);n='NEXT  +'
    else:link=idof(b%8+1,2);n='NEXT BOOK  +'
    txt(1230,849,162,n,'Label',alt,'right');hit(1230,832,175,52,link,n)
def shelf(b):
    new(b,1,'The eight books',forest)
    txt(48,24,490,'Anemoia','Display',paper)
    txt(53,123,530,'FIELD GUIDES    /    A LIFE YOU NEVER LIVED','Label',gold)
    txt(585,43,810,'Open a book by title or choose a place in its journey.','Item',paper,'right',42)
    txt(585,96,808,'CITY    +    THE TOWER     /     08 VOLUMES     /     320 ENTRIES','Index',mist,'right')
    rect(48,166,1344,1,'637B69')
    for i,stage in enumerate(arc):
        x=508+i*111
        txt(x,182,105,stage[4].upper(),'Index',gold,'center',21)
    for j,book in enumerate(books,1):
        y=220+(j-1)*75
        if j==b:rect(40,y-4,452,73,'23473D','Current volume')
        txt(54,y+16,44,R[j-1],'Label',gold)
        face(107,y,381,book['title'],['Item','Copy'],paper)
        txt(107,y+40,378,cats[j-1],'Small',mist)
        hit(42,y-2,454,70,idof(j,2),book['title'])
        for z,chapter in enumerate(book['chapters'],1):
            x=508+(z-1)*111
            pic(x,y,105,65,f'B{j}{z}',chapter['name'])
            hit(x,y,105,65,novel(j,z),book['title']+' / '+chapter['name'])
    txt(50,848,850,'A GUIDE TO THE PLAYABLE OPENING AND A PROPOSED ASCENT','Index',mist)
    txt(930,845,462,'OPEN VOLUME '+R[b-1]+'   +','Folio',gold,'right');hit(918,828,485,60,idof(b,2),'Open this volume')
def contents(b,book):
    new(b,2,book['title'],forest)
    pic(0,0,611,790,'movie-000' if b==1 else f'B{b}{[1,4,2,5,7,1,6,6][b-1]}','Frontispiece')
    rect(620,0,2,790,gold)
    x=670
    txt(x,41,725,'VOLUME  '+R[b-1]+'     /     '+cats[b-1].upper(),'Label',gold)
    face(x,87,726,book['title'],['Title','Heading','Section'],paper)
    txt(x,174,713,book['intro'],'Essay',sky,limit=155)
    for i,ch in enumerate(book['chapters']):
        y=339+57*i
        rect(x,y-5,716,1,'527060')
        txt(x,y+10,50,label(i+1),'Label',gold)
        face(x+60,y+4,438,ch['name'],['Item','Copy'],paper)
        txt(x+490,y+11,224,arc[i][1],'Label',mist,'right')
        hit(x,y-4,719,55,novel(b,i+1),ch['name'])
    footer(b,2,dark=True)
def chapter(b,c,ch):
    p=3+(c-1)*6;st=arc[c-1];new(b,p,ch['name'],forest,c)
    pic(44,45,605,605,f'B{b}{c}')
    rect(44,668,605,2,gold)
    txt(46,690,599,st[2],'Story',paper,limit=120,role='Journey')
    x=703
    txt(x,48,684,'VOL. '+R[b-1]+'   /   '+st[0].upper()+'   /   '+st[1],'Label',gold)
    face(x,98,683,ch['name'],['Title','Heading','Section'],paper)
    txt(x,184,679,ch['lead'],'Essay',sky,limit=155,role='Arrival')
    for j,e in enumerate(ch['entries']):
        y=340+58*j;rect(x,y,685,1,'53695D')
        txt(x,y+17,48,label(j+1),'Label',gold)
        face(x+65,y+9,537,e['name'],['Item','Copy'],paper)
        txt(x+600,y+17,84,'p. '+label(p+j+1),'Label',gold,'right')
        hit(x,y+1,685,56,idof(b,p+j+1),e['name'])
    rect(x,631,685,1,'53695D')
    txt(x,655,685,'ON RETURN    /    PROPOSED CHOICE','Index',gold)
    txt(x,694,680,st[6],'Brief',paper,limit=106,role='Social consequence')
    txt(1212,46,177,'AFTERIMAGE','Index',gold,'right');hit(1210,30,180,53,idof(b,51),'Hidden connections')
    footer(b,p,c,True)
def entry(b,c,j,e):
    p=3+(c-1)*6+j;st=arc[c-1];new(b,p,e['name'],paper,c)
    base=c==1 and j<=live[b-1]
    art=f'B{b}{c}'
    if base:art={2:['route-lens','route-threshold','movie-212'],3:['route-lens','movie-000','route-moon','route-return','route-sun'],4:['route-lens','route-ascent','route-sun'],7:['route-city','route-threshold','movie-000','route-ascent','route-moon'],8:['route-lens','route-city','route-sun']}[b][j-1]
    accent=palette[b-1]
    key=str(b)+str(c)+str(j)
    legend={'112':'E1','253':'E2','364':'E3','424':'E4','673':'E5','614':'E6','724':'E7','882':'E8'}
    if key in legend:art=legend[key]
    focus=['','31324331','41111111','11141114','41111111','11111111','11111111','11211121','13345151'][b]
    is_plate=not (base or j==int(focus[c-1]) or key in legend)
    rect(0,0,636,805,forest,'Plate ground')
    if is_plate:
        rect(0,0,636,585,pale,'Study paper')
        rect(30,27,576,530,paper,'Inlay')
        txt(50,44,545,'PLATE    '+R[b-1]+'   /   '+label(c)+'   /   '+label(j),'Index',reed,'center')
        pic(104,89,428,402,'S'+key,'Study / '+e['name'])
        for a in range(1,6):
            xx=192+(a-1)*54
            txt(xx,510,36,label(a),'Index',accent,'center')
            if a==j:rect(xx,536,36,2,accent)
            else:hit(xx-5,496,46,48,idof(b,p-j+a),'Study '+str(a))
    else:
        pic(0,0,636,585,art,'Bevy capture' if base else 'World / '+st[0])
    rect(0,585,636,3,gold)
    txt(43,614,559,'ANEMOIA    /    '+st[0].upper(),'Index',gold)
    txt(42,657,555,e.get('memory','The avenue still smells like my father’s school coat.'),'Quote',paper,limit=148,role='Impossible memory')
    x=684
    linked=next((i for i,row in enumerate(echoes,1) if key in row[3] and i==b),None) or next((i for i,row in enumerate(echoes,1) if key in row[3]),b)
    txt(1230,38,158,'AFTERIMAGE '+R[linked-1],'Index',reed,'right');hit(1226,23,176,54,idof(linked,51),'Hidden connections')
    txt(x,38,550,'VOL. '+R[b-1]+'     /     '+cats[b-1].upper()+'     /     '+label(c)+'.'+label(j),'Label',accent)
    rect(x,80,706,1,sage)
    face(x,102,710,e['name'],['Title','Heading','Section'],ink)
    txt(x,182,706,e['kind'].upper()+'    /    '+st[1],'Label',reed,limit=24)
    txt(x,232,701,e['story'],'Story',ink,limit=198,role='Field notes')
    rect(x,443,706,1,sage)
    txt(x,461,698,'IN PLAY    /    '+('PLAYABLE OPENING' if base else 'PROPOSED'),'Index',accent)
    txt(x,492,701,e['play'],'Copy',ink,limit=85,role='Action and result')
    rect(x,593,706,1,sage)
    txt(x,610,514,'LOOK AGAIN    /    PROPOSED','Index',accent)
    txt(x,638,491,e.get('reveal','Reach through the alcove to find a tiny, lamp-lit duplicate of the room inside the frame.'),'Brief',ink,limit=80,role='Spatial discovery')
    txt(x,721,508,'MODEL STUDY','Index',reed)
    txt(x,746,507,e['model'],'Small',bark,limit=68,role='Asset brief')
    pic(1206,611,188,188,art if is_plate else 'S'+key,'Setting' if is_plate else 'Study / '+e['name'])
    hit(1206,611,188,188,novel(b,c),'Chapter and related subjects')
    footer(b,p,c)
echoes=read('echoes.json')
def echo(b):
    title,law,normal,keys,bend,after=echoes[b-1]
    new(b,51,title,forest)
    pic(44,43,614,614,'E'+str(b),'The exception')
    txt(46,680,610,normal,'Quote',paper,limit=148)
    x=710
    txt(x,45,679,'AFTERIMAGE    /    '+R[b-1]+'    /    OPTIONAL DESIGN','Label',gold)
    face(x,97,679,title,['Title','Heading','Section'],paper)
    txt(x,172,681,law.upper(),'Label',mist)
    for j,key in enumerate(keys):
        v,c,e=map(int,key);y=230+j*63
        name=books[v-1]['chapters'][c-1]['entries'][e-1]['name']
        rect(x,y,679,1,'597569')
        txt(x,y+21,112,'VOL. '+R[v-1],'Index',gold)
        face(x+114,y+13,464,name,['Item','Copy'],paper)
        txt(x+572,y+21,103,label(c)+'.'+label(e)+'  +','Index',gold,'right')
        hit(x,y+2,679,59,idof(v,3+(c-1)*6+e),name)
    rect(x,420,679,1,'597569')
    txt(x,452,680,'THE RULE BREAKS','Index',gold)
    txt(x,489,680,bend,'Essay',paper,limit=155)
    txt(x,655,680,'WHAT STAYS BEHIND','Index',gold)
    txt(x,691,678,after,'Copy',paper,limit=110)
    footer(b,51,dark=True)
errors=[];frames=[]
for b,book in enumerate(books,1):
    assert len(book['chapters'])==8
    shelf(b);contents(b,book)
    for c,ch in enumerate(book['chapters'],1):
        assert len(ch['entries'])==5
        chapter(b,c,ch)
        for j,e in enumerate(ch['entries'],1):
            if not draft:assert all(e.get(k) for k in ('name','kind','story','play','model','reveal','memory'))
            entry(b,c,j,e)
    echo(b)
if errors:
    print(len(errors),'overflow(s)',errors[:15])
    if not draft:sys.exit(1)
ids={f['id'] for f in frames}
assert len(ids)==408 and all(l['to'] in ids for f in frames for l in f['links'])
def compact(d):return json.dumps(d,ensure_ascii=False,separators=(',',':'))
data=dict(frames=frames,fonts=fonts,styles=styles,revised=read('art/revised.json'),volumes=[R[i]+' · '+cats[i] for i in range(8)])
Path('reader/catalog.js').write_text('const atlas='+compact(data)+';\n')
art={n['k'] for frame in frames for n in frame['nodes'] if n['t']=='i'}
print(len(frames),'pages',len(art),'art assets',sum(len(f['links']) for f in frames),'links')
def pdf(dest,items):
    out=canvas.Canvas(str(dest),pagesize=(864,540),pageCompression=1)
    out.setTitle('Anemoia  /  '+('The eight field guides' if len(items)>51 else books[items[0]['b']-1]['title']))
    out.setAuthor('Anemoia')
    local={fr['id'] for fr in items}
    for fr in items:
        out.bookmarkPage(fr['id'])
        if fr['p']==1:out.addOutlineEntry(data['volumes'][fr['b']-1],fr['id'],0,closed=True)
        elif fr['p']==2 or (fr['p']-3)%6==0:out.addOutlineEntry(fr['title'],fr['id'],1)
        else:out.addOutlineEntry(fr['title'],fr['id'],2)
        out.saveState();out.scale(.6,.6)
        def fill(x,y,w,h,c):
            out.setFillColor(HexColor('#'+c));out.rect(x,900-y-h,w,h,fill=1,stroke=0)
        fill(0,0,1440,900,fr['bg'])
        for n in fr['nodes']:
            x,y,w,h=(n[k] for k in ('x','y','w','h'))
            if n['t']=='r':fill(x,y,w,h,n['c'])
            elif n['t']=='i':
                img='reader/img/'+n['k']+'.jpg'
                with Image.open(img) as source:iw,ih=source.size
                ratio=(min if n['k'].startswith('S') else max)(w/iw,h/ih)
                out.saveState();clip=out.beginPath();clip.rect(x,900-y-h,w,h);out.clipPath(clip,stroke=0)
                out.drawImage(img,x+(w-iw*ratio)/2,900-y-h+(h-ih*ratio)/2,iw*ratio,ih*ratio)
                out.restoreState()
            else:
                ff,sz,lh=styles[n['style']]
                out.setFillColor(HexColor('#'+n['c']));out.setFont(ff,sz)
                for li,line in enumerate(n['s'].split('\n')):
                    dx={'center':.5,'right':1,'left':0}[n['align']]*(w-width(n['style'],line))
                    base=y+li*lh+(lh-sz)/2+sz*.80
                    out.drawString(x+dx,900-base,line)
        out.restoreState()
        for l in fr['links']:
            x,y,w,h=(l[k] for k in ('x','y','w','h'))
            box=(x*.6,(900-y-h)*.6,(x+w)*.6,(900-y)*.6)
            if l['to'] in local:out.linkRect(l['name'],l['to'],box,relative=0,thickness=0)
            else:
                vol=int(l['to'][:2]);p=int(l['to'][-2:])
                out.linkURL('Anemoia-'+label(vol)+'.pdf#page='+str(p),box,relative=0,thickness=0)
        out.showPage()
    out.save()
folder=root.parent/'output/pdf'
folder.mkdir(parents=True,exist_ok=True)
if draft:
    pdf(root/'proof/test.pdf',frames[:51])
else:
    pdf(folder/'Anemoia.pdf',frames)
    for i in range(8):pdf(folder/('Anemoia-'+label(i+1)+'.pdf'),frames[i*51:i*51+51])
    table=Path('features.csv')
    with table.open('w',newline='',encoding='utf-8-sig') as fp:
        writer=csv.writer(fp)
        fields=['name','kind','memory','play','reveal','model','story']
        writer.writerow(['key','volume','chapter','stage','tower band','stage outcome','subject status','reveal status','page','art','linked mysteries']+fields)
        for b,book in enumerate(books,1):
            for c,ch in enumerate(book['chapters'],1):
                for j,e in enumerate(ch['entries'],1):
                    key=f'{b}{c}{j}';pg=3+(c-1)*6+j
                    writer.writerow([key,cats[b-1],ch['name'],arc[c-1][0],arc[c-1][1],arc[c-1][3],'Opening' if c==1 and j<=live[b-1] else 'Proposed','Proposed',pg,'reader/img/S'+key+'.jpg',' | '.join(q[0] for q in echoes if key in q[3])]+[e[k] for k in fields])
    images={k:base64.b64encode(Path('reader/img',k+'.jpg').read_bytes()).decode() for k in sorted(art)}
    config=Path('plugin/project.local.json')
    file_key=os.getenv('ANEMOIA_FIGMA_FILE_KEY') or (read(config)['fileKey'] if config.exists() else '')
    if file_key and not (file_key.isascii() and file_key.isalnum()):
        raise ValueError('Expected a Figma file key, not a URL')
    Path('plugin/code.js').write_text('const projectKey='+compact(file_key)+';\n'+'const atlas='+compact(data)+';\nconst encoded='+compact(images)+';\n'+Path('plugin/import.js').read_text())
