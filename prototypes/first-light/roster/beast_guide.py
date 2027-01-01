"""An illustrated companion to the flat monster register. Reuses the original plates."""
from pathlib import Path
import argparse, json
from collections import defaultdict
from reportlab.pdfgen import canvas
from folio import (W,H,L,E,ink,pine,dark,paper,muted,copper,sage,fog,peach,white,gold,
                   linec,color,register_fonts,drawing,picture)

cli=argparse.ArgumentParser()
cli.add_argument('--edition',type=Path,required=True)
cli.add_argument('--plates',type=Path,required=True)
cli.add_argument('--out',type=Path,required=True)
cli.add_argument('--fonts',type=Path,default=Path('C:/Windows/Fonts'))
cli.add_argument('--sheet-url',help='Full URL of the Monsters tab')
args=cli.parse_args()
args.out.parent.mkdir(parents=True,exist_ok=True)
register_fonts(args.fonts)
d=json.loads((args.edition/'bestiary.json').read_text(encoding='utf-8'))
M=d['monsters']
index={m['name']:m for m in M}
page={m['name']:5+i//5 for i,m in enumerate(M)}
P={r['plate']:r for r in d['field_plate']}
family=d['element']
F={f['element']:i for i,f in enumerate(family)}
hues=['#865516','#386237','#215E86','#7C4934','#7D414E','#344E73','#59476F','#A43E26']
stops=['#F8EBCB','#E8F0D7','#E0EEF5','#F4E6DC','#FDE8E9','#E5EBF6','#EEE8F2','#FCE6D8']
writing='#173F40'
plates_shown=set()
c=canvas.Canvas(str(args.out),pagesize=(W,H),pageCompression=1,invariant=1)
c.setTitle('Creatures of Lantern Ward | The illustrated bestiary')
c.setAuthor('Anemoia design study')
c.setSubject('80 subjects, 8 elemental families, Keeper outcomes and 8 routes to named dragons')
box,line,dot,text,para,tag,link,url,fontmiss=drawing(c)
pg=0
def start(title,section='',toc=None):
    global pg
    pg+=1
    c.bookmarkPage('p'+str(pg))
    c.addOutlineEntry(toc or title,'p'+str(pg),level=0,closed=False)
    box(0,0,W,H,paper)
    if pg==1:return
    tag(L,32,'First Light     /     Illustrated bestiary',col=pine)
    tag(E,32,section,col=muted,align='right')
    line(L,44,E,44)
    text(L,94,title,34,'S',dark,643)
    line(L,927,E,927)
    tag(L,948,'Family index',col=pine)
    link(L-6,931,104,24,1)
    if args.sheet_url:
        text(W/2,948,'Open Monsters in Google Sheets',10,'R',pine,228,'center')
        url(W/2-97,931,194,24,args.sheet_url)
    text(E,948,f'{pg:02d}  /  32',10,'B',muted,75,'right')
def intro(s):
    return para(L,110,644,s,13.6,'S',muted,18.5,156)
def art(id,x,y,size,external=True):
    assert id in P
    plates_shown.add(id)
    c.drawImage(picture(args.plates/('S'+id+'.jpg')),x,H-y-size,width=size,height=size,
                preserveAspectRatio=True,anchor='c')
    if external:url(x,y,size,size,P[id]['link'])
def jump(x,y,w,label,target,col=pine,align='left',size=10.8):
    text(x,y,label,size,'B',col,w,align,minsize=8.1)
    link(x-(w if align=='right' else w/2 if align=='center' else 0),y-14,w,20,target)
def section(y,label):
    text(L,y,label,18.5,'S',dark,640)
def step(x,y,w,h,num,title,content):
    box(x,y,w,h,sage,r=5)
    tag(x+12,y+20,num,col=pine)
    text(x+12,y+43,title,15.5,'S',dark,w-24)
    para(x+12,y+54,w-24,content,11.7,'R',ink,15.5,y+h-12)
def guidepost(y,heading,detail,fill=sage):
    box(L,y,644,77,fill,r=5)
    tag(L+13,y+22,heading,col=pine)
    para(L+13,y+29,616,detail,12.2,'R',ink,16.2,y+68)
def arrow(x,y,x2,col=pine,dashed=False):
    line(x,y,x2,y,col,1.4,[4,3] if dashed else None)
    line(x2-5,y-3,x2,y,col,1.4)
    line(x2-5,y+3,x2,y,col,1.4)

def cover():
    start('Creatures of Lantern Ward')
    box(0,0,W,H,dark)
    tag(L,49,'Anemoia    /    First Light                                      Design proposal',col=gold,size=10)
    tag(E,49,'Field guide     02',col=gold,align='right',size=10)
    text(L,118,'Creatures of Lantern Ward',46,'S',paper,E-L)
    text(L,157,'Eight families, from the lamp on Nella’s desk to the eastern pane.',16.8,'SI','#DDECE5',644)
    text(L,185,'Choose a family for its ten profiles. Choose a dragon to trace the full route to a visit.',11.8,'R','#D3E2DA',644)
    for i,f in enumerate(family):
        x=L+328*(i%2)
        y=211+129*(i//2)
        a,b=M[10*i+8:10*i+10]
        box(x,y,316,118,paper,r=5)
        art(a['plate'],x+9,y+14,89,False)
        art(b['plate'],x+218,y+14,89,False)
        cx=x+158
        text(cx,y+31,f['element'],20,'S',hues[i],108,'center')
        tag(cx,y+51,'pp. '+str(5+i*2)+' – '+str(6+i*2),105,muted,'center')
        text(cx,y+78,b['name'],13,'B',pine,109,'center')
        text(cx,y+95,'Route on p. '+str(21+i),10,'R',muted,109,'center')
        link(x+101,y+2,114,58,5+2*i)
        link(x+2,y+2,99,113,6+2*i)
        link(x+101,y+60,114,55,21+i)
        link(x+215,y,101,118,21+i)
    line(L,744,E,744,'#618689')
    for j,(num,title) in enumerate([(2,'The Keeper'),(3,'Elements'),(4,'Read a card'),(29,'Plate count'),(30,'Distance'),(31,'Data model'),(32,'Sources')]):
        x=L+92*j
        tag(x,775,str(num).zfill(2),col=gold,size=10)
        text(x,796,title,11.3,'B',paper,88)
        link(x,757,89,50,num)
    text(L,851,'80 subjects     /     120 original plates     /     51 crosses     /     8 visits',16,'S',paper,644)
    para(L,870,637,'A proposed collection for First Light. The five current recipes and 29 chapter species have separate labels. Select any illustration after this index to open the original Figma frame.',11.5,'R','#CDE0D9',16,923)
    c.showPage()

def keeper():
    start('At the Keeper’s house','Rules    /    01')
    intro('Keep the name of a discovery for good. Spend a particular pair only when you confirm a cross. The house checks the identity of both specimens.')
    for j,(a,b) in enumerate([
        ('Select two','Own two different specimens and remove both from equipment. Choose a valid unordered pair.'),
        ('Preview the pool','Show every outcome with its weight. Cancel here to leave both individuals and their IDs untouched.'),
        ('Confirm once','Spend the two parents, record their IDs and issue one new ID. Draw the child’s talent separately if it has a pool.')]):
        step(L+j*219,174,206,148,'0'+str(j+1),a,b)
    section(368,'The five chapter recipes')
    tag(L,395,'First parent',col=muted)
    tag(200,395,'Second parent',col=muted)
    tag(350,395,'Possible offspring and draw weights',col=muted)
    groups=defaultdict(list)
    for r in d['keeper_odds']:
        if r['source']=='Chapter':groups[r['parent_a'],r['parent_b']].append(r)
    assert len(groups)==5
    for j,((a,b),rr) in enumerate(groups.items()):
        y=405+j*42
        box(L,y,644,40,sage if 'Lamp louse' in [a,b] and 'Fern snail' in [a,b] else (fog if j%2==0 else paper),r=3)
        jump(L+8,y+25,140,a,page[a])
        jump(200,y+25,140,b,page[b])
        for k,r in enumerate(rr):
            t=r['offspring']
            jump(350+166*k,y+25,159,f"{t}   {r['weight']}/{r['total']}",page[t],ink,size=11)
    section(662,'A doubled slot matters')
    text(L,688,'Fern snail  +  Lamp louse',13.6,'B',pine,222)
    arrow(246,683,278)
    held=[v for v in d['keeper_slot'] if (v['parent_a'],v['parent_b'])==('Fern snail','Lamp louse')]
    for i,r in enumerate(sorted(held,key=lambda v:v['slot'])):
        s=r['offspring']
        x=291+i*133
        box(x,666,127,35,peach if s=='Brass moth' else sage,r=3)
        text(x+63,688,s,11.5,'B',copper if s=='Brass moth' else pine,118,'center')
    para(L,718,640,'A uniform draw over three slots gives Lantern snail two chances in three. The other slot gives Brass moth. Recording two unique labels and drawing between them would change the outcome.',12,'R',ink,16.2,782)
    guidepost(795,'Proposed expansion     /     46 additional crosses and 8 visits',
        'Both witnesses to a dragon visit stay in the collection. The guest is never hatchable or available as breeding stock. No listed recipe means the pair is unavailable.')
    jump(E,902,198,'See a visit to Aster on p. 21',21,align='right')
    c.showPage()

def chart():
    start('The eight elements','Rules    /    02')
    intro('Read a move across its row. Look up each defensive element, add the two signs and limit the result to one step in either direction.')
    values={(r['move_element'],r['target_element']):r['shift'] for r in d['type_chart']}
    x0=166
    stepw=65
    tag(L,190,'Move',col=muted)
    for i,k in enumerate(F):
        jump(x0+(i+.5)*stepw,190,60,k,5+i*2,hues[i],'center',11.6)
        y=204+i*44
        box(L,y,116,41,stops[i],r=4)
        jump(L+12,y+25,97,k,5+i*2,hues[i],size=12.6)
        for j,t in enumerate(F):
            v=values[k,t]
            x=x0+j*stepw
            box(x,y,62,41,{0:fog,1:pine,-1:peach}[v],r=3)
            text(x+31,y+26,{0:'0',1:'+1',-1:'−1'}[v],13.3,'B',{0:muted,1:white,-1:copper}[v],55,'center')
    labels=[('−1   /   Resisted','Two thirds',copper,peach),('0   /   Neutral','Full amount',muted,fog),('+1   /   Weak','One and a half',pine,sage)]
    for i,(a,b,k,v) in enumerate(labels):
        x=L+i*219
        box(x,571,206,68,v,r=4)
        tag(x+13,594,a,col=k)
        text(x+13,622,b,16.2,'S',k,181)
    section(688,'A 24-point hit on the Lantern snail')
    para(L,700,644,'The snail is Light and Leaf. Water gains one step against Light and loses one against Leaf, so it deals 24. Fire gains one against Leaf and deals 36. Ink loses one against Light and deals 16. Round any fractional result down.',12.5,'R',ink,17,787)
    guidepost(795,'One passive, two defensive affinities',
       'Only the primary family grants its shared rule. The second affinity changes incoming moves. The equal base budget and chart are proposals for playtesting.')
    jump(E,902,184,'Return to Lantern snail',5,align='right')
    c.showPage()

stats=['hp','attack','defense','special_attack','special_defense','speed']
abbr=['HP','ATK','DEF','SPA','SPD','SPE']
def bars(x,y,r,col):
    for j,(f,a) in enumerate(zip(stats,abbr)):
        top=y+16*j
        text(x,top+9,a,8.4,'B',muted,21)
        box(x+23,top+3,52,5,linec,r=1)
        box(x+23,top+3,52*r[f]/112,5,col,r=1)
        text(x+98,top+9,r[f],9.2,'B',ink,22,'right')

def profile(m,y,i):
    hue=hues[i]
    n=m['name']
    box(L,y,644,140,white,linec,5)
    box(L,y+8,3,124,hue)
    if m['plate']:
        art(m['plate'],L+10,y+10,100)
        tag(L+60,y+128,('Chapter + ' if m['species'] else 'Plate  ')+m['plate'],101,hue,'center',9)
        url(L+11,y+114,99,19,m['link'])
    else:
        bars(L+11,y+14,m,hue)
        tag(L+60,y+128,'Chapter entry',101,muted,'center',8.8)
    line(161,y+10,161,y+130)
    x=175
    text(x,y+22,n,17,'SB',dark,234,minsize=12.9)
    text(672,y+21,f"{m['element']} + {m['secondary']}   /   {m['tier']}",10.3,'B',hue,252,'right')
    text(x,y+39,f"{m['specialist']}  ·  {m['ward_class']}      /      {m['role']}   ·   {m['range']}",10.6,'B',muted,288)
    text(672,y+39,'  '.join(str(m[k]) for k in stats),10.5,'M',ink,188,'right')
    para(x,y+45,497,m['tell'],11.4,'R',ink,13.7,y+73)
    para(x,y+75,497,m['move']+'  ·  '+m['effect'],10.8,'R',hue,13.2,y+102)
    text(x,y+114,'Counter    '+m['answer'],10.1,'I',ink,494)
    if m['source_a']:
        a,b=m['source_a'],m['source_b']
        lead={'Chapter':'Chapter  ·  '+str(m['odds']),'Proposal':'Proposed cross','Visit':'Visit  ·  keep both'}[m['path']]
        text(x,y+131,lead,9.6,'B',hue,101)
        jump(x+106,y+131,163,a,page[a],pine,size=10.4)
        text(x+276,y+131,'+',10.3,'B',muted,12)
        jump(x+295,y+131,199,b,page[b],pine,size=10.4)
    else:
        text(x,y+131,'Root',9.6,'B',hue,60)
        text(x+64,y+131,m['place']+'    /    '+m['lure'],10.4,'R',pine,424)

def read_card():
    start('Two ways to read a creature','Rules    /    03')
    intro('A printed rating belongs to a proposed build. The chapter still runs on its own HP, attack and clock. A class points to the woman whose specialty fits this creature.')
    profile(index['Lamp louse'],175,0)
    section(358,'Read the six numbers from left to right')
    for i,(s,full) in enumerate(zip(abbr,['Health','Attack','Defense','Sp. attack','Sp. defense','Speed'])):
        x=L+i*108
        box(x,375,103,90,stops[0] if i==0 else fog,r=4)
        tag(x+51,396,s,col=muted,align='center')
        text(x+51,429,index['Lamp louse'][stats[i]],22,'S',dark,91,'center')
        text(x+51,451,full,10.1,'B',muted,89,'center')
    para(L,482,644,'Each profile assigns the same six values to different strengths, for 420 points. SPA and SPD are special attack and special defense. SPE always means Speed. Bars mark the 25 chapter-only species. Four others have a chapter entry and a plate number.',12,'R',ink,16.8,550)
    line(L,558,E,558)
    section(597,'The chapter’s Lamp louse')
    r=index['Lamp louse']
    for j,(label,val) in enumerate([('HP',r['fl_hp']),('Attack',r['fl_attack']),('Ticks at 60 Hz',r['ticks']),('Trick',r['trick'])]):
        x=L+j*162
        tag(x,624,label,col=muted)
        text(x,657,val,22,'S',dark,153)
    para(L,676,643,r['game_place']+'. '+r['hint']+' Its Keeper pairing with Fern snail can produce either Lantern snail or Brass moth.',12.2,'R',ink,16.6,738)
    guidepost(751,'How to follow a cross',
        'Each parent name opens its family page. Each visitor has a full diagram at the back. Choose an illustration to open the original frame, or use the Field plates tab to read the entire encounter.')
    jump(L,877,152,'The five recipes',2)
    jump(253,877,197,'Two sightings of one louse',29)
    jump(E,877,162,'From name to ID',31,align='right')
    c.showPage()

def families():
    for i,f in enumerate(family):
        e=f['element']
        for n in (0,1):
            start(e+'    /    '+f['keyword'],'Family   '+str(i+1).zfill(2)+'     /     '+str(n+1)+' of 2',e+' · '+('Roots and first crosses' if n==0 else 'Crosses and visitors'))
            assert pg==5+i*2+n
            jump(E,80,162,'Route to '+M[10*i+9]['name']+'    p. '+str(21+i),21+i,hues[i],'right',11.2)
            para(L,107,640,f['family_rule'] if n==0 else f['trail']+' '+f['cost'],12,'R',muted,15.8,140)
            tag(L,161,'Base stats     /     HP     ATK     DEF     SPA     SPD     SPE',col=hues[i],size=9.2)
            jump(E,161,252,'Previous five' if n else 'Next five',pg-1 if n else pg+1,muted,'right',10.4)
            for j,m in enumerate(M[10*i+5*n:10*i+5*n+5]):
                assert m['element']==e and pg==page[m['name']]
                profile(m,174+149*j,i)
            c.showPage()

def routes():
    for i,f in enumerate(family):
        guest=M[i*10+9]
        host=M[i*10+8]
        assert host['name']==guest['source_a']
        start(P[guest['plate']]['title'],f['element']+'    /    Visitor '+str(i+1)+' of 8')
        assert pg==21+i
        intro(guest['insight'])
        for j,(m,k) in enumerate([(host,'from_a'),(index[guest['source_b']],'from_b')]):
            x=L+328*j
            box(x,158,316,62,stops[i],r=4)
            jump(x+12,181,292,m['name'],page[m['name']],hues[i],size=12)
            text(x+12,201,guest[k],10.7,'R',ink,292)
        tag(L,246,'Root',col=muted)
        for j,label in enumerate(['First cross','Second cross','Behemoth','Visit']):
            tag(L+132*(j+1),246,label,col=muted)
        # Lay out repeated ancestors separately so a split always counts the copies spent.
        def leaves(m):
            return 1 if not m['source_a'] else sum(leaves(index[m[k]]) for k in ['source_a','source_b'])
        count=leaves(guest)
        assert count<=12
        xy=[]
        edges=[]
        def arrange(m,j):
            x=L+132*m['depth']
            if m['source_a']:
                a,b=index[m['source_a']],index[m['source_b']]
                p1,p2=arrange(a,j),arrange(b,j+leaves(a))
                y=(p1[1]+p2[1])/2
                edges.append((p1,p2,(x,y),m['path']=='Visit'))
            else:y=257+(j+.5)*377/count
            xy.append((x,y,m))
            return x,y
        arrange(guest,0)
        for (x1,y1),(x2,y2),(x,y),visit in edges:
            col=hues[i] if visit else '#628B86'
            dashed=[3,2] if visit else None
            for xx,yy in [(x1,y1),(x2,y2)]:
                line(xx+116,yy,x-8,yy,col,1.1,dashed)
            line(x-8,y1,x-8,y2,col,1.1,dashed)
            line(x-8,y,x,y,col,1.1,dashed)
        for x,y,m in xy:
            j=F[m['element']]
            bg=hues[i] if m['path']=='Visit' else stops[j] if m['depth'] else fog
            box(x,y-13,116,26,bg,r=4)
            n=m['name']
            para(x+6,y-(11 if len(n)>19 else 6.3),104,n,10.2,'B',white if m['path']=='Visit' else ink,11.2,y+11.4,2 if len(n)>19 else 1)
            link(x,y-13,116,26,page[n])
        line(L,651,L+22,651,pine,1.4)
        text(L+30,655,'Spend two specimens',10.6,'B',pine,157)
        line(248,651,272,651,hues[i],1.4,[3,2])
        text(280,655,'Keep both witnesses',10.6,'B',hues[i],172)
        jump(E,655,180,'Check odds on p. 2',2,align='right')
        para(L,667,644,'Repeated names need separate specimens for separate crosses. A weighted chapter draw may require another attempt. This is one featured route. Some species can also be caught directly.',11.3,'R',muted,14.8,710)
        section(739,'Traces in the field books')
        for j,m in enumerate([host,guest]):
            x=L+328*j
            jump(x,765,303,m['name'],page[m['name']],hues[i])
            records=[p for p in P.values() if p['name']==m['name'] and p['part']!='Subject']
            assert len(records)==4
            for k,r in enumerate(records):
                u=x+80*k
                art(r['plate'],u,779,72)
                tag(u+36,869,r['part'],72,muted,'center',8.7)
                text(u+36,885,r['plate'],9.5,'M',muted,72,'center')
        c.showPage()

def sightings():
    start('One louse, two sightings','Field notes    /    01')
    intro('The first and last records in Book I describe the same seven-millimetre animal. Both observations survive under the name Lamp louse.')
    for i,id in enumerate(['111','185']):
        y=172+180*i
        r=P[id]
        box(L,y,644,168,white,linec,5)
        art(id,L+11,y+11,146)
        tag(219,y+23,'Plate   '+id+'      /      '+r['classification'],col=copper)
        text(219,y+51,r['title'],19,'S',dark,448)
        para(219,y+62,446,r['story'],11.8,'R',ink,15.2,y+118)
        para(219,y+122,445,r['memory'],10.6,'SI',muted,13.5,y+157)
    section(565,'How 120 plates became 55 subjects')
    for x,t in [(L,'Source'),(285,'Plates'),(359,'Leads'),(437,'Other plates')]:
        tag(x,593,t,col=muted)
    for i,(a,b,t) in enumerate([('I     Monsters & Creatures',39,'One returning guest'),
              ('V     Beasts & Behemoths',8,'Four supporting views per giant'),
              ('VI    Dragons & Treasures',8,'Four supporting views per dragon')]):
        y=604+i*37
        box(L,y,644,35,fog if i!=1 else paper,r=3)
        for x,v,w in [(L+7,a,226),(285,40,51),(360,b,47),(437,t,241)]:
            text(x,y+23,v,11.3,'R',ink,w)
        url(L,y,226,34,d['monster_research'][6+i]['url'])
    text(L,758,'55 guide subjects  +  29 chapter species  −  4 in common  =  80',18,'S',dark,642)
    para(L,777,643,'The overlaps are Lamp louse, Fern snail, Cistern tortoise and Blue absentee. The last two also appear among the eight Expedition guardians. Copper butterfly retains its guide and ally role outside the stock list.',12,'R',ink,16,842)
    para(L,857,640,'All guide scenes remain proposals. Twenty-eight chapter species can occur in combat. Lantern snail enters through the Keeper’s house.',11.4,'I',muted,16,905)
    c.showPage()

def separation():
    start('A family resemblance','Field notes    /    02')
    intro('Check individual differences without using names or element labels. Then add the elemental rules to see whether the intended families hold together.')
    for j,(title,note) in enumerate([('Body','Form and gait'),('Habits','Hour, company, nature'),('Battle','Role and reach'),('Ratings','Six base values')]):
        x=L+163*j
        box(x,169,155,76,sage,r=4)
        tag(x+10,190,'25%     /     '+title,col=pine)
        text(x+10,218,note,11.4,'R',ink,135)
    section(284,'Closest pair within each family')
    tag(L,315,'Family',col=muted)
    tag(155,315,'Pair',col=muted)
    tag(448,315,'Distance from 0 to 1',col=muted)
    tag(E,315,'Score',col=muted,align='right')
    summary=d['metrics']['summary']
    for i,r in enumerate(summary[:8]):
        y=329+i*36
        jump(L,y+20,89,r['family'],5+i*2,hues[i])
        text(155,y+20,r['a']+'   /   '+r['b'],11.2,'R',ink,282)
        box(448,y+12,174,8,fog,r=2)
        box(448,y+12,174*r['final_min'],8,hues[i],r=2)
        dot(448+174*r['draft_min'],y+16,4,ink)
        text(E,y+20,f"{r['final_min']:.3f}",11.3,'M',ink,55,'right')
    dot(L+4,638,4,ink)
    text(L+16,642,'First draft minimum. The closest pair can change between editions. Longer bars mean greater difference.',10.5,'R',muted,621)
    section(686,'All 3,160 pairs')
    para(L,699,644,'The smallest individual distance rose from 0.207 to 0.523. Second finch and Curtain owl are now closest. Among the 360 same-family pairs, the floor rose from 0.557 to 0.611. Each creature keeps its top two ratings. The search rearranged the remaining four after a writing pass.',12.1,'R',ink,16.4,778)
    guidepost(789,'With the elemental rules included',
        'Median distance is 0.628 inside a family and 0.800 between families. This view assigns 68% to individuality, 16% to the primary element and 16% to defensive matchups.')
    para(L,880,643,'These measures describe the design. Visual recognition and combat balance still need player tests.',11.5,'I',muted,15,914)
    c.showPage()

def model():
    start('From a name to a specimen','Field notes    /    03')
    intro('A name identifies one catalogue entry. Each captured individual has its own ID. The shared name opens every field record without copying the same description into each save.')
    def node(x,y,w,title,detail,primary=False):
        box(x,y,w,65,dark if primary else white,None if primary else linec,5)
        text(x+12,y+25,title,12.4,'B',white if primary else pine,w-24)
        text(x+12,y+47,detail,10.8,'M',paper if primary else muted,w-24)
    for j in range(3):
        x=L+j*222+100
        line(x,241,x,261,pine,1)
        line(x,366,x,386,pine,1)
    line(142,261,586,261,pine,1)
    line(142,366,586,366,pine,1)
    line(364,261,364,366,pine,1)
    for j,(a,b) in enumerate([('monster_stats','1    name'),('monster_cues','1    name'),('field_plate','0…5   name')]):
        node(L+222*j,176,200,a,b)
    node(264,282,200,'monster','PK   name',True)
    for j,(a,b) in enumerate([('chapter_creature','0…1   name'),('monster_lineage','0…1   name'),('monster_response','8  name + move_element')]):
        node(L+222*j,386,200,a,b)
    para(L,468,643,'Counts are per catalogue entry. Both lineage sources point back to monster.name. Each keeper_rule uses a sorted pair of names. The slot number distinguishes repeated draws from that pair.',11.7,'R',muted,16,525)
    section(573,'A class links the two registers')
    for j,(a,b) in enumerate([('Lamp louse','monster.ward_class'),('Cleric','class.class_type'),('Nella','person.class_type')]):
        x=L+228*j
        node(x,593,188,a,b,j==1)
        if j<2:arrow(x+192,626,x+222)
    para(L,679,638,'The class selects the featured specialist in this edition. Her class points to fl_cleric in base_stats. The louse keeps its own monster_stats row. A shared role never transfers one set of HP to the other.',12,'R',ink,16.2,756)
    guidepost(766,'Entity components    /    a sample cross',
        'Two inventory IDs point to their species and talents. A confirmed cross records those two IDs under a fresh child ID. The active handles expire. The discovery log and lineage remain.')
    para(L,862,640,'The database and typed ECS model accompany the Sheets edition. In the export, I2 in Monsters has type RichText. Its bold range ends at monster_cues.bold_end, counted in UTF-16 code units.',11.5,'R',muted,16,913)
    c.showPage()

def sources():
    start('Sources and design choices','Field notes    /    04')
    intro('Choose a title to open its source. The decisions below belong to this design study. The Bestiary notes tab also records the observation behind each one.')
    for i,r in enumerate(d['monster_research']):
        y=162+i*82
        if i%2==0:box(L,y,644,79,fog,r=4)
        tag(L+10,y+20,str(i+1).zfill(2)+'     /     '+r['topic'],203,copper)
        text(E-10,y+20,r['source'],11.5,'B',pine,408,'right')
        url(263,y+2,423,24,r['url'])
        para(L+10,y+29,305,r['decision'],10.9,'R',ink,13.7,y+73)
        para(371,y+29,305,r['limit'],10.9,'R',muted,13.7,y+73)
    c.showPage()

cover();keeper();chart();read_card()
families();routes()
sightings();separation();model();sources()
assert pg==32 and set(P)==plates_shown and not fontmiss,(pg,len(plates_shown),fontmiss)
c.save()
print('Typeset',pg,'pages with',len(plates_shown),'distinct plates and',len(page),'profiles.')
