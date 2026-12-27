"""Render with Python, ReportLab, Pillow and the five installed PP atlas faces."""
import os
from pathlib import Path
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor
from PIL import Image

here = Path(__file__).resolve().parent
root = here.parents[4]
images = root / 'atlas/reader/img'
temp = root / 'tmp/pdfs/evergreen'
temp.mkdir(parents=True, exist_ok=True)
target = root / 'output/pdf/Anemoia-The-Door-and-the-Window.pdf'
pdf = Canvas(str(target), pagesize=(1440,900), pageCompression=1)
pdf.setTitle('Anemoia  /  The Door and the Window')
pdf.setAuthor('Anemoia')
pdf.setSubject('Proposed character studies for the Grove')
for tag, family in zip(('wood','text','note','sans','mono'), ('Woodland','Eiko','EditorialNew','NeueMontreal','FraktionMono')):
    variant = 'Italic' if tag == 'note' else 'Regular'
    pdfmetrics.registerFont(TTFont(tag, str(Path.home() / 'Library/Fonts' / f'PP{family}-{variant}.ttf')))

forest, ink, gold, paper, mist, reed = map(HexColor, ('#102F2C','#162F2A','#EBC789','#FBF8EE','#C0D5C4','#765328'))
darkRule, lightRule = HexColor('#55756B'), HexColor('#C6C7A9')

def block(x, y, w, h, color):
    pdf.setFillColor(color)
    pdf.rect(x, 900-y-h, w, h, stroke=0, fill=1)

def photo(path, x, y, w, h):
    with Image.open(path) as im:
        W,H = im.size
    scale = max(w/W, h/H)
    pdf.saveState()
    box = pdf.beginPath()
    box.rect(x, 900-y-h, w, h)
    pdf.clipPath(box, stroke=0)
    pdf.drawImage(str(path), x+(w-W*scale)/2, 900-y-(h+H*scale)/2, W*scale, H*scale)
    pdf.restoreState()

def line(x,y,words,face='mono',size=16,color=gold):
    width = pdfmetrics.stringWidth(words,face,size)
    assert x+width < 1440 and y < 900, (words,width)
    pdf.setFillColor(color)
    pdf.setFont(face,size)
    pdf.drawString(x,900-y,words)
    return width

def prose(x,y,w,words,face='sans',size=22,step=30,color=ink):
    row = ''
    for word in words.split():
        if pdfmetrics.stringWidth((row+' '+word).strip(),face,size)>w:
            line(x,y,row,face,size,color)
            y += step
            row = ''
        row = (row+' '+word).strip()
    line(x,y,row,face,size,color)
    return y

def page(id_, title):
    pdf.bookmarkPage(id_)
    pdf.addOutlineEntry(title, id_)
    block(0,0,1440,900,forest)

def reference(x,y,caption,url):
    w = line(x,y,caption,'sans',17,mist)
    pdf.linkURL(url,(x,896-y,x+w,915-y),relative=0,thickness=0)

page('cover','The Door and the Window')
photo(here / '01-The-Door-and-the-Window.png',900,0,540,900)
block(889,0,2,900,gold)
line(60,80,'Anemoia','wood',49,paper)
line(564,76,'FIELD GUIDES    /    112')
block(62,115,755,1,darkRule)
line(63,207,'THE GROVE     /     FIRST LIGHT',size=17)
line(57,333,'The Door','wood',103,paper)
line(57,445,'and the Window','wood',94,paper)
line(64,555,'I have never been inside that kitchen.','note',39,mist)
line(64,608,'I know which stair will wake my mother.','note',39,mist)
block(62,747,755,1,darkRule)
line(63,795,'VENN  /  214        NELLA  /  814',size=16)
line(63,841,'Proposed character studies for The Smallest Landing','text',23,paper)
pdf.showPage()

def study(id_,name,of,title,height,role,book,plate,memory,dress,trick,action):
    page(name, name+' '+of)
    block(876,0,564,900,paper)
    art = here / plate
    photo(art,0,0,876,584)
    block(0,584,876,3,gold)
    line(53,651,'ANEMOIA    /    '+title.upper(),size=16)
    prose(52,720,711,memory,'note',36,46,paper)
    x = 921
    line(x,59,'VOL. '+book+'    /    '+id_+'    /    '+height+' M',color=reed)
    block(x,85,472,1,lightRule)
    line(x-2,165,name+' '+of,'wood',43,ink)
    line(x,207,role.upper(),color=reed)
    a = prose(x,267,467,dress,'text',23,33)
    block(x,a+32,470,1,lightRule)
    line(x,a+73,'LOOK AGAIN',color=reed)
    b = prose(x,a+115,469,trick,'sans',23,31)
    block(x,b+31,470,1,lightRule)
    line(x,b+73,'AT THE THRESHOLD',color=reed)
    c = prose(x,b+112,295,action,'sans',21,29)
    photo(images / f'S{id_}.jpg',1240,b+57,151,151)
    line(1262,b+234,'PLATE  '+id_,'mono',15,reed)
    assert max(c,b+234) < 858
    pdf.showPage()

study('214','Venn','of the Threshold','The door','1.72','Guard  /  Scout','II','03-Venn.png',
      'I had to use both hands to turn that knob. Someone on the other side always lifted the door to clear the rug.',
      'Keep the split fern-green coat, the worn leather strap and the brass rings sewn into the hem. There is one for every door Venn has held open.',
      'Her wool collar stands up like a door. When you reach the stair that creaks, the brass knob beside her ear turns a quarter turn by itself.',
      'Venn steps out to your left. She holds the ring at her chest and listens for the latch to catch.')
study('814','Nella','the Grinder','The window','1.58','Maker  /  Optics','VIII','04-Nella.png',
      'I could tell from the lane when the kettle boiled. The lace would lift at one corner a breath before I heard the whistle.',
      'Keep the brass goggles, rose ribbon and plum apron over ivory linen. A bird-shaped scratch marks one lens. A dab of green fern polish stains her cuff.',
      'Her collar is a lens of rose glass. It reflects the lace curtain in the kitchen behind her. When she turns, the window stays exactly where it was.',
      'Nella follows on the right. She watches the last ripple reach your boots, then looks up as if she knows you.')

page('breakfast','The Third Place')
block(0,0,922,900,paper)
photo(here / '05-The-Third-Place.png',930,0,510,900)
block(918,0,2,900,reed)
line(60,68,'ANEMOIA    /    THE GROVE                           INTERIOR    /    05',color=reed)
block(60,100,800,1,lightRule)
line(57,204,'The Third Place','wood',80,ink)
prose(60,287,775,'There were only two cups. I put my thumb into the warm circle where mine had been.','note',40,51,reed)
block(60,395,800,1,lightRule)
line(60,450,'WHEN THE SHELL OPENS',color=reed)
prose(60,499,770,'Venn hears you on the wet path. The handle at her ear turns. Nella is still watching a teaspoon stir the air above the cloth. When it stops, she looks up.','text',26,37,ink)
block(60,640,800,1,lightRule)
line(60,697,'THE VIEW FROM THE PATH',color=reed)
prose(60,749,772,'Use this view for the stairs. The kitchen sits three treads below the moss. Leave both chairs in the lamplight as the women climb toward you. The curtain in the room falls still. Its reflection keeps moving.','sans',23,32,ink)
pdf.showPage()

page('seal','Crossing the Seal')
photo(here / '02-Crossing-the-Seal.png',0,0,510,900)
block(519,0,2,900,gold)
x = 579
line(x,61,'ANEMOIA    /    THE GROVE                             15 SEC    /    PORTRAIT')
line(x-2,151,'Crossing the Seal','wood',68,paper)
prose(x,210,775,'Set the camera at eye level, 1.70 m above the path. Keep the hanging root ball in view through the lilac mist. Let the ferns cast green light onto skin and save the amber light for the kitchen.','text',22,32,mist)
beats = [
    ('00 - 03', 'Take two steps. The snail presses a path through the ferns. Its shell rises seven metres above the moss.'),
    ('03 - 06', 'The shell lifts. Behind a skin of water, Venn and Nella sit at breakfast. The brass knob turns.'),
    ('06 - 10', 'For the film, lower the kitchen floor. They rise in turn and climb three steps to the path.'),
    ('10 - 15', 'Venn crosses first, then Nella. Their ripples intersect. One on each side, they recognize you in silence.')]
for i,(stamp,description) in enumerate(beats):
    y = 320 + 108*i
    block(x,y,796,1,darkRule)
    line(x,y+42,stamp,'mono',18)
    prose(x+126,y+40,668,description,'sans',22,29,paper)
block(x,764,796,1,darkRule)
reference(x,810,'Grove reference    /    Anemoia.mp4, opening walk',os.environ["ANEMOIA_GROVE_FILM"])
reference(x,848,'Costume reference    /    The Everhalls by glumlot and orbstudios',os.environ["ANEMOIA_COSTUME_REFERENCE"])
pdf.showPage()
pdf.save()
