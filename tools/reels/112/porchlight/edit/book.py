"""One layout for the PDF and the editable Figma storyboard. No image processing."""
from pathlib import Path
import os,json,math,subprocess as sp,base64
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor
from pypdf import PdfReader
D=Path(__file__).resolve().parent.parent
root=D.parents[3]
os.chdir(D)
scratch=root/'tmp/pdfs/porchlight'
scratch.mkdir(exist_ok=True,parents=True)
dest=root/'output/pdf/Anemoia-Porchlight.pdf'
review=os.environ["ANEMOIA_PORCHLIGHT_REVIEW"]
figma=os.environ["ANEMOIA_PORCHLIGHT_FIGMA"]
shots=json.loads(Path('edit/sequence.json').read_text())
F={'w':['PP Woodland','Regular'],'b':['PP Woodland','Bold'],'e':['PP Eiko','Regular'],'i':['PP Editorial New','Italic'],'s':['PP Neue Montreal','Regular'],'m':['PP Fraktion Mono','Regular']}
for key,(family,style) in F.items():
    pdfmetrics.registerFont(TTFont(key,str(Path.home()/'Library/Fonts'/(family.replace(' ','')+'-'+style+'.ttf'))))
cream='FCF7EA';pine='102F2C';pine2='143A33';paper='FEF9EE';gold='F0C783';gold2='77512C';rose='F0C5BB';sage='C7D9C7';faint='CFD6C6';dim='8BADA2';green='235344';fog='EAF0E3';plum='41283D'
pages=[];art={};errors=[]
def new(name,section,dark=False,bg=None):
    global page,P,C,K,M,G,R
    C=paper if dark else pine
    K=gold if dark else gold2
    M=sage if dark else green
    G='426459' if dark else faint
    R=rose if dark else plum
    page=dict(n=len(pages)+1,title=name,bg=bg or (pine if dark else cream),nodes=[],links=[])
    P=page['nodes'];pages.append(page)
    tx(62,33,830,'ANEMOIA     /     112     +     PORCHLIGHT','m',17,25,K)
    tx(936,33,440,section.upper(),'m',17,25,M,'right')
    box(62,76,1316,1,G)
def box(x,y,w,h,col,title='Rule'):
    P.append(dict(t='r',x=x,y=y,w=w,h=h,col=col,name=title))
def width(s,font,size):return pdfmetrics.stringWidth(s,font,size)
def wrap(s,font,size,w):
    lines=[]
    for p in s.split('\n'):
        row=''
        for word in p.split(' '):
            temp=(row+' '+word) if row else word
            if row and width(temp,font,size)>.978*w:lines.append(row);row=word
            else:row=temp
        lines.append(row or ' ')
    return lines
def tx(x,y,w,s,font='s',size=23,line=31,col=None,align='left',height=None,tag=None):
    rows=s.split('\n') if font=='m' else wrap(s,font,size,w)
    h=line*len(rows)
    if max(width(a,font,size) for a in rows)>w+1 or (height and h>height) or x+w>1441 or y+h>901:errors.append((page['n'],s[:44],h,height,max(width(a,font,size) for a in rows),w))
    P.append(dict(t='t',x=x,y=y,w=w,h=h,col=col or C,font=font,size=size,line=line,align=align,s='\n'.join(rows),name=tag or s[:38]))
    return y+h
def label(x,y,w,s):return tx(x,y,w,s,'m',17,24,K)
def title(x,y,w,s,size=60):return tx(x,y,w,s,'w',size,size+15,C,height=size+15)
def link(x,y,w,h,to,name):page['links'].append(dict(x=x,y=y,w=w,h=h,to=to,name=name))
def marked(x,y,w,s,to):
    tx(x,y,w,s,'m',18,27,K);box(x,y+32,width(s,'m',18),1,K)
    link(x-3,y-3,w,41,to,s)
def bottom():
    n=page['n'];box(62,833,1316,1,G)
    tx(62,850,340,'SHOT INDEX' if n!=2 else 'BACK TO COVER','m',17,24,K)
    link(60,843,190,36,2 if n!=2 else 1,'Index')
    if n!=1:
        tx(344,850,223,'PREVIOUS','m',17,24,M);link(330,843,190,36,n-1,'Previous')
    tx(625,850,200,'WATCH FILM','m',17,24,K,'center');link(625,843,200,36,review,'Film')
    tx(941,850,229,'NEXT' if n!=14 else 'COVER','m',17,24,M,'right')
    link(1015,843,175,36,n+1 if n<14 else 1,'Next')
    tx(1218,850,160,'%02d  /  14'%n,'m',17,24,K,'right')
def image(src,x,y,w,h,title=None):
    f=Path(src)
    assert f.is_file(),f
    key=f.parent.name+'-'+f.stem;file=scratch/(key+'.jpg')
    if key not in art:
        if not file.exists() or file.stat().st_mtime<f.stat().st_mtime:
            sp.run(['ffmpeg','-v','error','-i',str(f),'-frames:v','1','-q:v','2','-pix_fmt','yuvj444p','-y',str(file)],check=True)
        art[key]=file
    P.append(dict(t='i',name=title or f.stem,key=key,x=x,y=y,w=w,h=h))
def ref(a,x,y,w,h):
    image(next(Path('references/film').glob('%03d-*'%a)),x,y,w,h)
def play(a,x,y,w,h):image('references/play/%d.png'%a,x,y,w,h)
def plate(a,x,y,w,h):image('boards/'+a+'.png',x,y,w,h)
def time(f):return '%02d:%02d:%02d'%(f//1440,(f//24)%60,f%24)
def prose(x,y,w,s,cap=115):return tx(x,y,w,s,'s',23,30,C,height=cap)
def row(y,a,b,c,line=88):
    box(62,y,1316,1,G)
    tx(62,y+18,272,a,'w',29,39,C,height=40)
    tx(344,y+19,478,b,'s',22,29,C,height=line-18)
    tx(857,y+19,516,c,'s',22,29,M,height=line-18)
bounds=[0,124,242,358,474,596,720]
# 01
new('Porchlight','I   /   Neighbours in the Mist',True)
plate('01-loan',605,104,382,680);plate('03-wait',1001,104,377,680)
label(62,145,480,'THE GROVE     /     A FAVOUR')
title(60,202,530,'Porchlight',91)
tx(65,361,475,'A butterfly lights the window of a kitchen both travellers remember. Neither has ever lived there.','e',31,43,paper,height=220)
marked(65,634,398,'PLAY THE FILM',review)
tx(65,711,492,'30 seconds   /   Six shots   /   First person','s',21,31,M)
tx(65,752,476,'1080 × 1920      24 FPS      STEREO','m',17,24,K)
bottom()
# 02
new('Six shots, one errand','The cut  /  Select a picture')
title(62,102,970,'Six shots, one errand')
tx(981,130,395,'TIME    /    MIN : SEC : FRAME','m',16,24,M,'right')
for j,(s,f) in enumerate(zip(shots,[108,221,345,428,575,716])):
    x=62+j*222
    ref(f,x,215,206,367)
    label(x,606,205,('%02d   '%(j+1))+time(bounds[j]))
    tx(x,648,211,s['title'],'w',25,35,C,height=36)
    link(x,210,208,490,j+3,s['title'])
box(62,718,1316,1,G)
for x,name,num in [(62,'INVENTORY',9),(345,'GESTURE',10),(603,'RECOVERY',11),(862,'CAST',12),(1102,'LIGHT & COLOUR',13)]:
    marked(x,757,243,name,num)
bottom()
# 03-08
visuals=[(0,121),(155,181),(296,340),(395,470),(537,589),(608,716)]
labels=[('The last stop','An open palm'),('One hand at a time','The middle pocket'),('Follow the eyespot','Wait for stillness'),('One upward gesture','A film of dew'),('Find the porch lamp','Offer the same jar'),('Nella takes the weight','Two places set')]
quotes=[
    '“That butterfly led you here.\nBring her back to us?”\\n“Here. Take my jar.”',
    'A brass click answers the tap. The viewing glass stays in the first pocket.',
    '“There, on the fern. Wait for her wings to close.”',
    '“Now. Sweep up!”',
    '“There you are.”',
    '“That’s our kitchen.”   “We never lived there.”\\n“I know.”']
voices=['VENN   /   NELLA','POCKETS','NELLA   /   BEHIND US','VENN   /   OFF SCREEN','NELLA   /   NEAR THE LAMP','NELLA   /   VENN   /   NELLA']
for j,s in enumerate(shots):
    new(s['title'],'Shot   %02d  /  06'%(j+1),j in (0,3,5))
    for k,n in enumerate(visuals[j]):
        x=62+365*k
        if n in [121,181,340,395,589]:play(n,x,123,349,620)
        else:ref(n,x,123,349,620)
        tx(x,759,349,labels[j][k],'s',20,28,M,height=29)
    x=818;w=560
    label(x,110,w,time(bounds[j])+'   /   '+time(bounds[j+1])+'     '+str(bounds[j+1]-bounds[j])+' FRAMES')
    title(x,150,w,s['title'],54)
    y=prose(x,239,w,s['action'],104)
    y=tx(x,y+18,w,s['camera'],'s',21,28,M,height=88)
    box(x,y+22,w,1,G)
    y=label(x,y+42,w,voices[j])
    y=tx(x,y+11,w,quotes[j].replace('\\n','\n'),'i',28,36,C,height=112)
    if j!=1:y=tx(x,y+14,w,s['sound'],'s',20,26,M,height=82)
    if y>689:errors.append((j+3,'column height',y))
    box(x,698,w,1,G)
    label(x,714,w,'BEVY   /   TECHNIQUES TO MATCH')
    tx(x,752,w,'   ·   '.join(s['tech'][:2])+'\n'+'   ·   '.join(s['tech'][2:]),'s',20,26,M,height=55)
    bottom()

# 09
new('A pocket on loan','Inventory   /   One borrowed object')
title(62,108,800,'A pocket on loan')
plate('jar-study',62,228,738,415)
tx(62,685,704,'Nella needs the jar back. What you keep is the view from someone else’s window.','i',31,39,C,height=90)
for i,(tag,txt) in enumerate([
('01   /   OFFERED','The jar stays with Nella until you accept. Let the player finish looking at the room first.'),
('02   /   BORROWED','A loan opens a temporary middle pocket. The lens keeps its place. A gold rim marks the active tool.'),
('03   /   EQUIPPED','Tap the jar. The tray folds away. The same bow stays visible on the icon and under your thumb.'),
('04   /   OCCUPIED','The wing appears inside that outline. The butterfly never takes a second pocket. A sealed jar cannot swing again.'),
('05   /   GIVEN BACK','Release the loan at hand contact. Restore the earlier tool and add one lit window to the journal.')]):
    y=108+144*i
    label(845,y,529,tag)
    tx(845,y+34,523,txt,'s',22,29,C,height=88)
    if i<4:box(845,y+128,529,1,G)
bottom()
# 10
new('One upward sweep','Input   /   Proposed play rules',True)
title(62,106,1038,'One upward sweep')
for j,f in enumerate([340,395,451]):
    x=62+279*j
    play(f,x,239,263,468)
    label(x,728,264,['01    WAIT','02    SWIPE','03    CONFIRM'][j])
for i,(tag,txt) in enumerate([
('Read the wings','When her wings fold, show the arrow. Allow the player to start the sweep for 2.6 seconds, through her first flutter.'),
('Make one motion','Start on the jar or its icon. Drag up through the guide. Only the open rim can catch her. Hold the camera steady during the drag.'),
('Offer a second route','Press the action key or tap once in assisted mode. Play the same arc. Echo the seal with a low pulse and a changed silhouette.')]):
    y=223+i*190
    tx(939,y,431,tag,'w',31,40,C,height=42)
    tx(939,y+53,431,txt,'s',21,28,M,height=117)
bottom()
# 11
new('A second chance','Persistence   /   Proposed play rules')
title(62,106,900,'A second chance')
tx(65,193,1288,'You can miss the butterfly, leave the Grove or arrive with every pocket full. The favour stays open.','e',24,35,M,height=38)
label(62,274,250,'WHEN');label(344,274,484,'WHAT THE PLAYER SEES');label(857,274,500,'WHAT THE GAME KEEPS')
rows=[
('Pockets full','The borrowed jar slips into a temporary pocket beside the viewing glass.','Pin the loan beside normal tools. Keep the previous tool and its position.'),
('Swiped too soon','She circles the fern and lands again. No failure screen interrupts the walk.','Keep the empty jar. Re-arm after release. Count a single crossing per gesture.'),
('Lost the trail','An eyespot glints above the nearest fern. After capture the porch lamp answers instead.','Keep one guide in one place. Restore the fern or the jar from the last saved state.'),
('Walked away','The women wait. A sealed jar stays lit if you change tools or close the game.','Persist the loan, contents and active tool. Block dropping, sale and crafting.'),
('Gave it back','The butterfly steps onto the lip. The window glows once. The journal remembers.','Commit the handoff and journal entry together. Loading or tapping twice grants nothing extra.')]
for i,r in enumerate(rows):row(309+i*101,*r,line=107)
bottom()
# 12
new('Venn and Nella','Art direction   /   214 + 814',True)
title(62,112,850,'Venn and Nella')
plate('cast-study',62,228,880,495)
tx(62,752,870,'Costume study    /    Front and reverse views for the next modeling pass','s',20,27,M,height=30)
for i,(name,tag,txt) in enumerate([
('Venn','214    /    THE THRESHOLD','Dark leather, a brass key and the weight of a door on her back. She asks the favour. When she recognizes the room, she looks straight at the chairs.'),
('Nella','814    /    THE GRINDER','Pink glass, a ribbon and a tiny pale pin. The warm metal of her goggles catches the porch light. The bow ties the jar to her before she ever speaks.')]):
    y=137+315*i
    tx(988,y,387,name,'w',45,57,C)
    label(988,y+68,389,tag)
    tx(988,y+111,387,txt,'s',22,29,M,height=184)
bottom()
# 13
new('The light in the glass','The Grove   /   Display colour')
plate('plate-dew',62,113,383,681)
title(504,111,874,'The light in the glass',54)
tx(507,203,865,'The trees supply cool shade. Let the door lamp survive in three places, first behind the travellers, then on the jar rim and finally above the kitchen table.','e',24,34,C,height=112)
for i,(hexcode,name) in enumerate([('193C28','Moss'),('717044','Olive'),('E7C6DA','Mist'),('C17877','Ribbon'),('E8B369','Brass')]):
    x=507+i*175
    box(x,349,160,62,hexcode,name)
    tx(x,421,160,name,'s',19,26,M)
    tx(x,451,160,'#'+hexcode,'m',15,23,K)
box(507,499,871,1,G)
label(507,526,872,'REFERENCE   /   DISPLAY SPACE')
tx(507,565,858,'Contrast -20    ·    Highlights -30    ·    Shadows +35    ·    Whites +8    ·    Blacks +22\nTemperature -21    ·    Tint -38    ·    Saturation +31    ·    Clarity -18    ·    Texture -8\nDehaze -8    ·    Vignette +5    ·    Test global hue at -39.5° and 0°.','s',21,29,C,height=118)
label(507,687,872,'FILM   /   REC. 709')
tx(507,722,863,'A 24% blend at 0° protects the amber. The olive and moss range gets a separate hue adjustment. Correct the HSL branch order before matching in Bevy.','s',22,29,M,height=90)
bottom()
# 14
new('Two places set','Closing image   /   112 + 614',True)
ref(470,62,104,395,702)
ref(716,470,104,395,702)
tx(922,152,444,'Two places set','w',57,69,C,height=72)
tx(925,273,433,'“That’s our kitchen.”\n“We never lived there.”\n“I know.”','i',35,51,R,height=156)
tx(925,507,427,'The light in the jar comes from the same scalloped lamp you saw through the shell. Who left it on?','e',23,34,C,height=145)
marked(925,704,392,'RETURN TO THE GUIDES',figma)
bottom()
assert len(pages)==14
if errors:
    for e in errors: print(e)
    raise SystemExit(2)
c=canvas.Canvas(str(dest),pagesize=(1008,630),pageCompression=1)
c.setAuthor('Anemoia')
c.setTitle('Porchlight  /  The Grove • Storyboard and interaction design')
for pg in pages:
    c.bookmarkPage('p'+str(pg['n']))
    c.addOutlineEntry('%02d    %s'%(pg['n'],pg['title']),'p'+str(pg['n']))
    c.scale(.7,.7)
    c.setFillColor(HexColor('#'+pg['bg']));c.rect(0,0,1440,900,fill=1,stroke=0)
    for n in pg['nodes']:
        x,y,w,h=[n[k] for k in ('x','y','w','h')]
        if n['t']=='i':c.drawImage(str(art[n['key']]),x,900-y-h,w,h)
        else:
            c.setFillColor(HexColor('#'+n['col']))
            if n['t']=='r':c.rect(x,900-y-h,w,h,fill=1,stroke=0)
            else:
                font,size=n['font'],n['size']
                c.setFont(font,size)
                for j,s in enumerate(n['s'].split('\n')):
                    yy=900-y-j*n['line']-(n['line']+size*.69)*.5
                    fn,offset={'right':(c.drawRightString,w),'left':(c.drawString,0),'center':(c.drawCentredString,w*.5)}[n['align']]
                    fn(x+offset,yy,s)
    for item in pg['links']:
        x,y,w,h,to=[item[k] for k in ('x','y','w','h','to')]
        area=(x,900-y-h,x+w,900-y)
        if type(to)==str:c.linkURL(to,area,relative=1,thickness=0)
        else:c.linkRect('', 'p'+str(to), area,relative=1,thickness=0)
    c.showPage()
c.save()
pdf=PdfReader(str(dest))
assert len(pdf.pages)==14
for i,p in enumerate(pdf.pages):
    assert 'PORCHLIGHT' in p.extract_text() and len(p['/Annots'])>=3,(i,p.extract_text()[:40])
print(dest,len(pages),'boards,',sum(len(p['links']) for p in pages),'links,',len(art),'pictures')
layout={'pages':pages,'fonts':F}
Path('figma/layout.json').write_text(json.dumps(layout,ensure_ascii=False,indent=1))
layout['art']={k:base64.b64encode(f.read_bytes()).decode('ascii') for k,f in art.items()}
if Path('figma/import.js').exists():
    key = os.getenv('ANEMOIA_FIGMA_FILE_KEY', '')
    Path('figma/code.js').write_text('const projectKey='+json.dumps(key)+';\nconst book='+json.dumps(layout,ensure_ascii=False,separators=(',',':'))+';\n'+Path('figma/import.js').read_text())
