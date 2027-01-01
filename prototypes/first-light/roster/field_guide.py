"""Typeset the Drive reading edition. ReportLab plus a local set of proof PNGs."""
import argparse, json, math
from pathlib import Path
from reportlab.pdfgen import canvas
from folio import (W,H,L,E,ink,pine,dark,paper,muted,copper,sage,fog,peach,white,gold,
                   linec,color,register_fonts,drawing,picture)

cli=argparse.ArgumentParser()
cli.add_argument('--edition',type=Path,required=True)
cli.add_argument('--icons',type=Path,required=True)
cli.add_argument('--out',type=Path,required=True)
cli.add_argument('--fonts',type=Path,default=Path('C:/Windows/Fonts'))
cli.add_argument('--sheet-url')
args=cli.parse_args()
args.out.parent.mkdir(parents=True,exist_ok=True)
data=json.loads((args.edition/'atlas.json').read_text(encoding='utf-8'))
R,B,C=data['roster'],data['ties'],data['comparisons']
P={p['name']:p for p in R}
J={p['class_type']:p for p in R}
ic={m['class_type']:m for m in data['symbol']}
pages={p['name']:9+i for i,p in enumerate(R)}
def pageof(job):return pages[J[job]['name']]
register_fonts(args.fonts)
c=canvas.Canvas(str(args.out),pagesize=(W,H),pageCompression=1,invariant=1)
c.setTitle('Women of Lantern Ward | A First Light field guide')
c.setAuthor('Anemoia design study')
c.setSubject('The 36 featured women, class routes, family pools and entity model')
pg=0
box,line,dot,text,para,tag,link,url,fontmiss=drawing(c)
def badge(x,y,size,p,cut='gilt',pad=4,back=dark):
    m=ic[p['class_type']]
    if back:box(x,y,size,size,back,r=min(7,size*.16))
    path=args.icons/(m['symbol_key']+'-'+cut+'.png')
    c.drawImage(picture(path),x+pad,H-y-size+pad,width=size-2*pad,height=size-2*pad,mask='auto',preserveAspectRatio=True,anchor='c')
def start(section,title,bookmark=None):
    global pg
    pg+=1
    c.bookmarkPage('p'+str(pg))
    c.addOutlineEntry(bookmark or title,'p'+str(pg),level=0,closed=False)
    box(0,0,W,H,paper)
    if pg==1:return
    tag(L,32,'First Light     /     Lantern Ward',col=pine)
    tag(E,32,section,col=muted,align='right')
    line(L,44,E,44)
    if title:
        text(L,95,title,34,'S',dark,E-L)
    line(L,927,E,927)
    tag(L,948,'Return to index',col=pine)
    link(35,931,110,25,1)
    if args.sheet_url:
        text(W/2,948,'Open the full register in Google Sheets',10,'R',pine,230,'center')
        url(W/2-108,931,216,25,args.sheet_url)
    text(E,948,f'{pg:02d}  /  48',10,'B',muted,75,'right')
def finish():c.showPage()
def focus_text(x,y,w,s):
    return para(x,y,w,s,15,'S',ink,20.4)
def small_head(x,y,s):
    text(x,y,s,19,'S',pine)
def label_value(x,y,w,label,val,room=78,z=11):
    text(x,y,label,9.6,'B',muted,room-4)
    text(x+room,y,val,z,'R',ink,w-room)
def guide_intro(s):
    return para(L,112,E-L,s,14,'S',muted,19,bottom=162)
def goto(x,y,job,width=90):
    text(x,y,job,10.7,'B',pine,width)
    link(x,y-12,width,17,pageof(job))

def cover():
    start('','Women of Lantern Ward')
    box(0,0,W,H,dark)
    tag(L,50,'Anemoia    /    First Light                                      Design proposal',col=gold,size=10)
    text(E,50,'FIELD GUIDE     01',10,'B',gold,150,'right')
    text(L,121,'Women of Lantern Ward',49,'S',paper,E-L)
    text(L,157,'Thirty-six women. Eight starting disciplines. One road home.',18,'SI','#DDECE5',635)
    text(L,185,'Select a symbol to open her profile. Use the guide below to explore the systems.',11.6,'R','#CDDFD9',641)
    cell=(E-L)/6;row=98
    for i,p in enumerate(R):
        x=L+(i%6)*cell; y=211+(i//6)*row;cx=x+cell/2
        if i%6==0:line(L,y,E,y,'#386060')
        if i%6:line(x,y+11,x,y+row-11,'#305A59')
        badge(cx-23,y+9,46,p,'enamel',1,None)
        text(x+6,y+16,str(i+9).zfill(2),8.1,'R','#ABCDC4')
        text(cx,y+70,p['name'],13.6,'S',paper,cell-5,'center')
        text(cx,y+86,p['class_type'],9.5,'B',gold,cell-7,'center')
        link(x+1,y+1,cell-2,row-2,9+i)
    line(L,800,E,800,'#5A7772')
    sections=[('Class routes',2),('Recruitment',3),('Family outcomes',4),('Bonds',5),
              ('Data model',6),('Distance study',7),('Stat rules',8),('References',45)]
    for i,(txt,page) in enumerate(sections):
        x=L+(i%4)*163;y=836+(i//4)*31
        text(x,y,str(page).zfill(2),10,'B',gold)
        text(x+23,y,txt,11.5,'R',white,136)
        link(x,y-15,150,23,page)
    text(L,918,'WARD YEAR 1200     /     36 PROFILES     /     32 ANCESTRIES     /     72 STORY TIES',9.6,'B','#C7D9D0',630)
    finish()

def class_graph():
    start('01   /   Disciplines','How two classes become a third')
    guide_intro('Read from left to right. Each class names its two sources beneath it. Select a box to meet its specialist. The accent marks one route from the first lesson to the final watch.')
    pos={}
    xs=[42,214,386,558]
    w=128
    heights=[8,16,8,4]
    for d,count in enumerate(heights):
        tag(xs[d]+w/2,177,str(count)+'  '+['ROOTS','HYBRIDS','ADVANCED','ENDGAME'][d],col=pine,align='center')
        for j,r in enumerate(q for q in R if q['depth']==d):
            pos[r['class_type']]=(xs[d],189+(j+.5)*657/count)
    highlighted={'Warrior','Cleric','Knight','Bard','Paladin','Necromancer','Mage','Warlock','Gravekeeper'}
    for on in (False,True):
        for q in R:
            k=q['class_type']; x,y=pos[k]
            if not q['depth']:continue
            for i,parent in enumerate([q['parent_a'],q['parent_b']]):
                if (k in highlighted and parent in highlighted)!=on:continue
                sx,sy=pos[parent];sx+=w;ty=y+(-6 if i==0 else 6)
                color0=copper if on else '#B6C9C2'
                c.setStrokeColor(color(color0));c.setLineWidth(1.3 if on else .65)
                if x-sx>100:
                    gy=189+round((y-189)/(657/16))*657/16
                    c.bezier(sx,H-sy,sx+21,H-sy,sx+6,H-gy,sx+26,H-gy)
                    line(sx+26,gy,x-19,gy,color0,1.3 if on else .65)
                    c.bezier(x-19,H-gy,x-10,H-gy,x-11,H-ty,x,H-ty)
                else:c.bezier(sx,H-sy,sx+23,H-sy,x-24,H-ty,x,H-ty)
                dot(x-2,ty,1.55 if on else 1.1,color0)
    for k,(x,y) in pos.items():
        p=J[k];a=k in highlighted
        box(x,y-17.7,w,35.4,peach if a else white,'#C58E6F' if a else '#CAD6D1',4)
        text(x+7,y-3,k,10.4,'B',copper if a else ink,w-27)
        text(x+w-6,y-3,str(pageof(k)),8.3,'B',muted,15,'right')
        sub=p['lesson'] if p['depth'] else p['name']+'  /  '+p['role']
        text(x+7,y+10,sub,8.7,'R',ink,w-13,minsize=7.0)
        link(x,y-18,w,36,pageof(k))
    box(L,861,644,46,sage,r=4)
    text(54,880,'Try the highlighted route',10,'B',pine)
    para(54,884,623,'Warrior and Cleric teach Bard. Combine Bard with Knight for Paladin. Add Necromancer for Gravekeeper.',10.8,'R',ink,limit=1)
    finish()

def entry():
    start('02   /   Joining the Ward','A teacher has a life of her own')
    guide_intro('The Ward keeps three counts. A woman can join before the hero learns her discipline. Mastering her class never settles a personal request or changes her trust.')
    for i,(a,b,t) in enumerate([('36','Women','Meet and invite each featured adult.'),('36','Classes','Discover a kit, then earn three credits.'),('6','Active seats','A full formation leaves room at home.')]):
        x=L+218*i;box(x,176,208,96,sage if i!=1 else peach,r=6)
        text(x+14,212,a,25,'S',dark)
        text(x+62,210,b,15,'B',pine)
        para(x+14,225,180,t,10.8,'R',ink,14,bottom=264)
    small_head(L,313,'Eight ways into the class map')
    txt=[
     'Invite Nella after Home and a victory. A first climb opens the second invitation.',
     'Invite Venn under the same conditions. Either woman can come first.',
     'The hero starts in this class. Sela has her own recruitment conditions.',
     'Clear floor one with the first companion. Perrin can still be at the apiary.',
     'Build the east stall. Rill’s personal invitation is a separate matter.',
     'Read the dial. Ysra can teach the garden later.',
     'Finish the mill request and invite Tova after revisiting her road.',
     'Bring the letter back to the oak and invite Oona after revisiting her road.']
    for i,p in enumerate(R[:8]):
        y=332+i*40
        if i%2==0:box(L,y,644,40,fog)
        badge(50,y+6,28,p)
        goto(88,y+24,p['class_type'],68)
        text(164,y+24,p['name'],10.6,'B',muted,58)
        para(224,y+4,450,txt[i],11.1,'R',ink,13.8,bottom=y+35)
    small_head(L,690,'The first invitation')
    para(L,703,305,'Meet, talk and earn two trust. Nella and Venn return after Home and a win. Clear the first floor together before recruiting the other. Sela also needs a covered stall and victory in Lantern Wood.',11.6,bottom=809)
    para(376,703,310,'For a proposed recruit, save her road by a clear or a catch. Revisit, complete her request, talk and earn two trust. The four established workers also need their workshops. Family is optional.',11.6,bottom=809)
    box(L,817,644,88,peach,r=5)
    tag(56,838,'Scope of this collection')
    para(56,845,612,'Nella, Venn and Sela are current recruits. Perrin, Rill, Ysra and Ida are existing workers with proposed invitations. The other 29 women are new. Kiva remains a separate Warrior outside these 36 featured seats. Her axe belongs to her. Sela is the rain drake.',11,'R',ink,14.5,bottom=897)
    finish()

def family():
    start('03   /   Inheritance','One pair, two kinds of result')
    guide_intro('Study opens a discipline. An invitation can lead to a child. These outcomes can differ, and neither grants the named adult who represents a class.')
    tag(L,182,'Existing chapter pools    /    all 36 unordered pairs, including self pairs',col=pine)
    keys=['Warrior','Cleric','Knight','Ranger','Rogue','Mage','Bard','Paladin']
    index={tuple(sorted((x['class_a'],x['class_b']))):x for x in data['pair_index']}
    w=71.3
    for i,k in enumerate(keys):
        text(115+(i+.5)*w,208,k,10,'B',ink,w-2,'center')
        text(L,234+i*31,k,10.2,'B',ink,70)
        for j,l in enumerate(keys):
            rule=index[tuple(sorted((k,l)))]
            assert rule['rule_kind']=='Chapter'
            x=115+j*w;y=216+i*31
            both=rule['study_result'] and rule['study_result'] not in rule['pool'].split(' / ')
            box(x,y,w-1,30,peach if both else sage if i==j else white)
            v=rule['pool'].split(' / ')
            assert len(v)<=2
            for ii,k0 in enumerate(v):
                text(x+w/2,y+(13 if len(v)==2 else 19)+ii*11,k0,9.2,'R',ink,w-3,'center')
    para(L,475,644,'Two entries in a cell are equally likely. The warm cells lead to a different proposed study. Each pair reads the same in either direction.',10.5,'I',muted,14,bottom=515)
    small_head(L,543,'Eight places to preserve the original result')
    for i,s in enumerate(['Classes together','Ordinary family','Proposed study','Teacher']):
        tag([L+8,245,419,571][i],570,s)
    conflicts=[v for v in index.values() if v['study_result'] and v['study_result'] not in v['pool'].split(' / ')]
    for i,q in enumerate(conflicts):
        y=580+i*24
        if i%2==0:box(L,y,644,24,fog)
        text(50,y+16,q['class_a']+' + '+q['class_b'],10.3,'R',ink,181)
        text(245,y+16,q['pool'],10.5,'R',ink,160)
        goto(419,y+16,q['study_result'],137)
        text(571,y+16,J[q['study_result']]['name'],10.5,'R',ink,105)
    para(L,792,307,'The 666 pairs include the existing 36. New signature pairs default to their study result. Otherwise a mixed pair draws either source equally and a self pair repeats. A proposed guided option selects a signature after both sources are mastered.',11.2,'R',ink,15.2,bottom=906)
    para(377,792,309,'Only an eligible, consenting adult can accept the hero’s invitation. Meet, recruit, reach six trust, prepare a bedroom and finish a prior welcome first. Record both classes. A child arrives in 600 seconds with one class and five growth rolls.',11.2,'R',ink,15.2,bottom=906)
    finish()

def bonds():
    start('04   /   Story network','The scratch in the lens')
    guide_intro('Nella offers to polish out a bird-shaped scratch. Maud asks to keep the surprise. A disagreement that small can carry a story through four other lives.')
    rows=[b for b in B if b['target']=='Nella']+[b for b in B if b['source']=='Nella']
    for i,b in enumerate(rows):
        out=i>=2
        y=180+(i%2)*85;x=492 if out else L
        name=b['target'] if out else b['source']
        box(x,y,194,68,sage if out else peach,r=5)
        text(x+13,y+24,name,16,'S',ink,165)
        text(x+13,y+47,b['shared_object'],10.7,'R',muted,166)
        link(x,y,194,68,pages[name])
        u,v=(449,488) if out else (236,276); yy,ty=(257,y+34) if out else (y+34,257)
        line(u,yy,v,ty,pine,1.4);dot(v,ty,3,pine)
    box(279,219,170,76,dark,r=5)
    text(364,251,'Nella',22,'S',white,140,'center')
    text(364,274,'Cleric  /  Lens grinder',10,'R',gold,150,'center')
    link(279,219,170,76,9)
    tag(L,371,'Find any woman and the two scenes her story begins',col=pine)
    para(L,383,644,'Read a row from the bold name to each of the other two. Select a name to open the corresponding profile. The two threads connect every woman to every other through one or more steps.',10.6,'R',muted,14,bottom=422)
    for side in range(2):
        x=L+327*side
        for j,s in enumerate(['From','First tie','Second tie']):tag(x+8+106*j,443,s)
        for i,p in enumerate(R[18*side:18*(side+1)]):
            y=452+24.5*i
            if i%2==0:box(x,y,317,24.5,fog)
            for j,name in enumerate([p['name'],p['friend_a'],p['friend_b']]):
                x0=x+8+j*106
                text(x0,y+16,name,11,'B' if not j else 'R',pine if not j else ink,93)
                link(x0,y+1,92,22,pages[name])
    finish()

def model():
    start('05   /   Relational model and ECS','One key follows Nella home')
    guide_intro('Read across to follow the class and its numbers. Read down to find a person’s parts. Each component keeps the stable key, even when a party slot changes.')
    def entity(x,y,title,lines,primary=False):
        box(x,y,190,99,white,linec,5);box(x,y,190,28,dark if primary else sage,r=4)
        text(x+10,y+19,title,11.6,'B',white if primary else dark,169)
        for j,label in enumerate(lines):text(x+10,y+48+18*j,label,10.5,'M' if j==0 else 'R',copper if j==0 else ink,171)
    def arrow(x,y,horiz=True):
        u,v=(x+31,y) if horiz else (x,y+36)
        line(x,y,u,v,pine,1.1);dot(u,v,2.7,pine)
    entity(42,179,'person',['PK  lw_nella','Class  /  Cleric','Road  /  Clinic'],True)
    entity(269,179,'class',['PK  Cleric','Stats  /  fl_cleric','Prototype  /  Lensmaker'],True)
    entity(496,179,'base_stats',['PK  fl_cleric','HP 92  /  MP 38  /  Speed 10','Attack 5  /  Magic 11'],True)
    for x in [232,459]:arrow(x,229)
    for x in [137,364,591]:arrow(x,278,False)
    entity(42,321,'Personal components',['FK  person_id','story  /  daily_life  /  design_cues','adventurer  /  speaker  /  bond'])
    entity(269,321,'Study and family',['FK  class_type','study  /  two source keys','pair_rule  /  outcome pool'])
    entity(496,321,'Level projection',['92 + 10 * 2 = 112','HP at level 10','No equipment or town bonuses'])
    para(L,439,644,'PK identifies a record. FK points to another record. The arrows show a reading path. Relations lists 29 roster references, including the paired class key used for outcome rows.',10.7,'I',muted,14.5,bottom=478)
    small_head(L,511,'The same record at runtime')
    box(L,531,644,63,dark,r=5)
    for i,(label,val) in enumerate([('Save key','lw_nella'),('Temporary slot','entity(id)'),('Join','job.stat_id'),('Query','atLevel(id, 10)')]):
        x=57+158*i;tag(x,552,label,col=gold)
        text(x,577,val,12,'M',white,142)
    para(L,618,302,'An entity is a temporary handle. The roster keeps separate records for identity, daily life, story, design cues, tabletop traits, outgoing ties and social state. A meeting changes one person’s flags. A job change changes the hero’s equipped kit.',11.7,'R',ink,16,bottom=744)
    para(374,618,312,'Roster J2 initially holds fl_cleric. Profile resolves that value in Stats each time. The lookup survives sorting. Selecting Nella in the online sheet shows her base numbers and lets you project any whole level from 0 through 60.',11.7,'R',ink,16,bottom=744)
    small_head(L,781,'How a cell describes itself')
    box(L,797,644,100,fog,r=4)
    for i,(col,key,typ,ex) in enumerate([('A2','class.class_type','ClassType','Cleric'),('C2','story.portrait','RichText','First sentence bold'),('H2','person.age','Int','32'),('J2','class.stat_id','StatId','fl_cleric')]):
        y=819+i*21
        text(56,y,col,10.5,'B',pine);text(106,y,key,10.5,'M',ink);text(313,y,typ,11,'M',copper)
        text(480,y,ex,10.5,'R',ink,185)
    finish()

def distance():
    start('06   /   Distinctness','How close is the closest pair?')
    guide_intro('A reader should be able to tell two women apart even after their names disappear. We checked every pair on 53 structured traits, then screened 38 text fields for repeated language.')
    first=data['report']['metrics'][0];last=data['report']['metrics'][6]
    for i,(v,label,sub) in enumerate([(first['minimum'],'First draft','Ysra and Oriel'),(last['minimum'],'Final minimum','Venn and Sela'),(last['median'],'Final median','First draft median 0.705')]):
        x=L+i*217;box(x,174,210,86,peach if i==1 else sage,r=5)
        tag(x+13,194,label,col=copper if i==1 else pine)
        text(x+13,226,'%.3f'%v,23,'S',ink)
        text(x+13,246,sub,10.5,'R',muted)
    pairs={frozenset([q['first'],q['second']]):q['distance'] for q in C}
    sx=111;sy=332;step=10.0;lo=min(pairs.values());hi=max(pairs.values())
    def fill(t):return '#'+''.join('%02x'%round(a+(b-a)*t) for a,b in zip([243,226,192],[18,84,84]))
    for i,p in enumerate(R):
        text(sx-7,sy+i*step+7.5,p['name'],7.8,'R',ink,62,'right')
        c.saveState();c.translate(sx+i*step+7,H-sy+4);c.rotate(62);c.setFillColor(color(ink));c.setFont('R',7.8);c.drawString(0,0,p['name']);c.restoreState()
        for j,q in enumerate(R):
            if i==j:continue
            k=frozenset([p['name'],q['name']]);v=(pairs[k]-lo)/(hi-lo)
            box(sx+j*step,sy+i*step,step-.35,step-.35,fill(v),copper if k=={'Venn','Sela'} else None)
    for j in range(10):box(499+18*j,329,18,12,fill(j/9))
    text(499,358,'%.3f  closer'%lo,9.6,'R',muted)
    text(679,358,'%.3f  farther'%hi,9.6,'R',muted,88,'right')
    tag(499,395,'Venn and Sela',col=pine)
    para(499,407,183,'Both stand in front and work on a clock. Venn’s spear gives Guard to the lead. Sela’s cross protects herself. One draws the way home. One listens for a leak.',11.2,'R',ink,15.5,bottom=549)
    tag(499,562,'Take the sky away',col=pine)
    para(499,574,184,'Omit birthdays and planets and their score falls to 0.567. With only story and tactics, the closest pair changes to Zehra and Asha at 0.638.',11.2,'R',ink,15.5,bottom=697)
    small_head(L,746,'What the number can tell us')
    para(L,762,308,'Within ten groups we compare categories, numerical gaps, sets and circular dates. Each group gets one vote. Names, fixed values and redundant derived stats add no points. Two singleton labels are never enough to settle a character design.',11.1,'R',ink,15.3,bottom=903)
    para(376,762,310,'With the written profiles and two leading abilities fixed, Venn and Sela cap the minimum at 0.61036. The chosen assignments reach it. The median fell, so the gain is concentrated among close pairs. Test player recognition before treating this as evidence of readability.',11.1,'R',ink,15.3,bottom=903)
    finish()

def stats():
    start('07   /   Stat rules','Two ways to read a specialist')
    guide_intro('First Light describes an encounter over time. The tabletop sheet asks which tasks the same woman would take on. Keep their numbers in separate systems.')
    small_head(L,188,'First Light at level zero')
    para(L,205,644,'Each profile gives starting HP, MP, Speed, Attack and Magic. Add the listed gain once for each level. A plus sign shows growth per level. This is a neutral projection before equipment, town bonuses and talents.',11.7,bottom=277)
    box(L,277,644,115,sage,r=5)
    rows=[('Base value','base + gain × level','Nella at level 10 has 92 + 2 × 10 = 112 HP.'),
          ('Attack timer','max(48, 170 - 5 × Speed)','At Speed 10, Nella waits 120 ticks or 2 seconds.'),
          ('Base damage','Attack + floor(Magic / 2)','Attack 5 and Magic 11 give 10 before variance.'),
          ('MP budget','floor(MP / cost)','38 MP covers 12 uses of Mend at 3 MP each.')]
    for i,(a,b,d) in enumerate(rows):
        y=302+24*i;text(54,y,a,10.4,'B',pine,92);text(154,y,b,10,'M',ink,194);text(352,y,d,10.5,'R',ink,320)
    para(L,415,644,'An arrival also rolls five growth grades independently. Each roll adds a fractional gain to that attribute. The reading edition keeps the results in hundredths, apart from each adult’s base record.',11.5,bottom=475)
    for i,r in enumerate(data['arrival_growth']):
        x=L+i*130;box(x,479,122,72,peach,r=4)
        tag(x+11,498,r['grade'],w=106)
        text(x+11,521,'+%.2f'%(r['bonus_hundredths']/100),15,'S')
        text(x+11,540,'%d%% of rolls'%(1+r['roll_max']-r['roll_min']),9.8,'R',muted)
    small_head(L,601,'D&D at level one')
    para(L,616,305,'Every woman distributes 15, 14, 13, 12, 10 and 8 across the six abilities. Her occupation adds 2 to the first and 1 to the second. All 36 receive the same 75 points after adjustment. Ancestry contributes no bonus.',11.6,'R',ink,15.7,bottom=732)
    para(379,616,306,'Use the adjusted score less 10, divided by 2 and rounded down. Trained saves and skills add 2. Each analogue supplies its hit die and two save proficiencies. The digital edition lists every modifier and all 18 skill totals.',11.6,'R',ink,15.7,bottom=732)
    box(L,751,644,151,fog,r=5)
    tag(58,775,'Worked example    /    Nella')
    para(58,789,608,'As a Cleric analogue, Nella has 17 Wisdom after her occupation bonus. That gives her a +3 modifier. Medicine is trained, so the skill total is +5. Her d8 and +2 Constitution modifier give 10 starting HP. In First Light, the same woman starts with 92 HP.',11.9,'R',ink,16.2,bottom=852)
    para(58,854,608,'The occupation choices, kit checks and neutral armor assumptions belong to this design. These comparisons omit class features. See the D&D sources on page 45.',10.3,'I',muted,13.5,bottom=893)
    link(56,850,606,42,45)
    finish()

def profile(p):
    n=p['name'];k=p['class_type'];symbol=ic[k]
    start(p['tier']+'   /   '+k,'',n+'   /   '+k)
    assert pg==pages[n]
    badge(L,63,76,p,'enamel',5)
    url(L,63,76,76,symbol['figma_url'])
    text(136,102,n,38,'S',dark,251)
    text(136,129,p['occupation']+'    /    '+p['ancestry']+'    /    '+str(p['age'])+' years',11.6,'R',muted,313)
    text(E,94,k,23.5,'S',pine,229,'right')
    tag(E,121,p['role']+'   /   '+p['rank_pref']+'   /   '+p['trigger_kind'],col=copper,align='right',w=212)
    text(L,171,p['line'],16.5,'SI',copper,644)
    line(L,187,E,187)
    x2=466
    y=para(L,202,395,p['portrait'],15,'S',ink,20,bottom=293)
    y=para(L,y+10,392,p['appearance'],11.5,'R',muted,15.3,bottom=356)
    text(L,376,p['ideal'],11.5,'B',pine,394)
    box(x2,202,220,182,sage,r=6)
    items=[('Birthday',p['birthday']+'  /  '+str(p['birth_year'])),('Flower',p['flower']),('Gem',p['gem']),('Planet',p['planet']),('Gift',p['keepsake'])]
    for i,(label,value) in enumerate(items):
        label_value(x2+13,224+21*i,192,label,value,55,10.4)
    tag(x2+13,336,'Born in '+p['district'],w=190)
    para(x2+13,344,194,p['birthplace'],10.6,'R',ink,13,bottom=377)
    tag(L,411,'First Light   /   base and growth',col=pine)
    tag(373,411,'Tabletop   /   '+p['analogue']+'   /   level 1',col=pine,w=304)
    stats=['hp','mp','speed','physical','magick']
    ab=['strength','dexterity','constitution','intelligence','wisdom','charisma']
    def statblock(x,w,fields,labels,keys,legend):
        box(x,422,w,74,fog,r=4)
        unit=(w-56)/len(fields)
        for i,f in enumerate(fields):
            x0=x+54+unit*(i+.5)
            text(x0,440,labels[i],8.6,'B',muted,unit-2,'center')
            for j,fun in enumerate(keys):
                text(x0,461+j*22,fun(f),11.6,'B' if j==0 else 'R',pine if j==0 else ink,unit-2,'center')
        for i,q in enumerate(legend):text(x+10,461+22*i,q,9.2,'B',muted,42)
    statblock(42,312,stats,['HP','MP','SPD','ATK','MAG'],[lambda f:p[f],lambda f:'+'+str(p['gain_'+f])],['Base','Gain'])
    statblock(373,313,ab,['STR','DEX','CON','INT','WIS','CHA'],[lambda f:p['raw_'+f],lambda f:p[f]],['Base','Final'])
    text(L,517,p['special']+'   /   '+str(p['cost'])+' MP',12,'B',pine,308)
    text(373,517,'HP '+str(p['d20_hp'])+'    /    AC '+str(p['unarmored_ac'])+'    /    Save training',11,'B',pine,309)
    para(L,526,306,p['rule'],10.65,'R',ink,14.1,bottom=585)
    text(373,540,p['trained_saves'],10.6,'R',ink,310)
    para(373,550,310,p['trained_skills'],10.4,'R',muted,13.5,bottom=585)
    line(L,595,E,595)
    tag(L,618,'Road '+str(p['crossing']).zfill(2)+'   /   '+p['road_title'],col=copper,w=301)
    tag(373,618,'Request and return',col=copper)
    para(L,628,306,p['recruit'],10.6,'R',ink,14.3,bottom=684)
    para(L,686,306,p['field_move'],10.4,'I',pine,13.7,bottom=722)
    bottom=para(373,628,310,p['request'],10.6,'R',ink,14,bottom=684)
    para(373,bottom+5,310,p['return_scene'],10.4,'I',pine,13.7,bottom=728)
    ties=sorted([b for b in B if b['source']==n],key=lambda b:b['slot'])
    for j,b in enumerate(ties):
        x=42+331*j;target=b['target']
        box(x,739,313,119,peach if j==0 else sage,r=5)
        text(x+12,760,target+'   /   '+b['kind'],11,'B',pine,247)
        text(x+298,760,str(pages[target]).zfill(2),9.5,'B',muted,25,'right')
        link(x,739,313,119,pages[target])
        text(x+12,779,b['shared_object'],10.4,'SI',copper,287)
        para(x+12,785,286,b['tension']+' '+b['after'],10.4,'R',ink,13.3,bottom=850)
    line(L,877,E,877)
    tag(L,899,p['tier']+'  /  '+(p['lesson'] if p['depth'] else 'starting discipline'),w=390,col=pine)
    link(L,880,384,34,2)
    text(E,899,p['person_id']+'    /    '+p['stat_id'],10,'M',muted,238,'right')
    finish()

def references():
    breaks=[0,7,13,19,25]
    titles=['Job paths and tabletop rules','What makes a recruit memorable','Party, inheritance and variety','Measurement and implementation']
    for i in range(4):
        start('References   /   '+str(i+1)+' of 4',titles[i])
        guide_intro('Select a source title to open the original. The observation describes the reference. The design decision and its limits belong to this proposal.')
        records=data['research'][breaks[i]:breaks[i+1]]
        gap=735/len(records)
        for j,r in enumerate(records):
            y=166+j*gap
            if j%2==0:box(L,y,644,gap-4,fog,r=4)
            number=breaks[i]+j+1
            tag(L+10,y+20,str(number).zfill(2)+'   /   '+r['topic'],w=230,col=copper)
            text(E-10,y+20,r['source'],10.8,'B',pine,373,'right')
            url(L+242,y+4,397,22,r['url'])
            for x,lab,f,w in [(54,'Observation','observation',177),(250,'Decision','decision',220),(488,'Limit','limit',181)]:
                tag(x,y+40,lab,w,col=muted,size=8.3)
                para(x,y+45,w,r[f],10.4,'R',ink,12.6,bottom=y+gap-11)
        finish()

cover();class_graph();entry();family();bonds();model();distance();stats()
for p in R:profile(p)
references()
assert pg==48
assert not fontmiss,fontmiss
c.save()
print('Typeset',pg,'pages with embedded fonts, internal profile links and 25 sources.')
