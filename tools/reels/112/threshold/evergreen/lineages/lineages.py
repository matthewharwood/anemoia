"""Render with Python, ReportLab, Pillow and the five installed PP atlas faces."""
import os
from pathlib import Path
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor
from PIL import Image

here = Path(__file__).resolve().parent
root = here.parents[5]
images = root / 'atlas/reader/img'
temp = root / 'tmp/pdfs/lineages'
temp.mkdir(parents=True, exist_ok=True)
target = root / 'output/pdf/Anemoia-Venn-and-Nella-Lineages.pdf'
pdf = Canvas(str(target), pagesize=(1440,900), pageCompression=1)
pdf.setTitle('Anemoia  /  Venn and Nella')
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


portraits = [["01-Grove-Orcs.png",os.environ["ANEMOIA_GROVE_ORCS"]],["02-Twilight-Vampires.png",os.environ["ANEMOIA_TWILIGHT_VAMPIRES"]],["03-Opal-Tide.png",os.environ["ANEMOIA_OPAL_TIDE"]]]
types = [["Tieflings","D&D Beyond","Horns sweep back from the brow. Venn’s are worn smooth where she ducks under the lintel. Nella’s still scrape.","https://www.dndbeyond.com/species/1751443-tiefling"],["Dryads","Baldur’s Gate 3","Bark follows the cheekbones. As they walk, the leaves in their hair pass through a whole year of seasons.","https://bg3.wiki/wiki/Dryad"],["Myconids","Baldur’s Gate 3","Fan-shaped caps and delicate gills. Spores from their coats hang in the shape of the two people still sitting at breakfast.","https://bg3.wiki/wiki/Spaw"],["Genasi","D&D Beyond","Give both women a water lineage. Their hair floats in still air. Only their reflections have wet sleeves.","https://www.dndbeyond.com/species/23-genasi"],["Githyanki","Baldur’s Gate 3","Angular faces, long ears and narrow noses. Their shadows cross the sill a heartbeat before either woman stands.","https://bg3.wiki/wiki/Githyanki"],["Tarutaru","Final Fantasy XI","Tiny adult spellcasters. They start at your eye level and grow shorter with every step toward you.","https://www.creativeuncut.com/gallery-01/ff11-ca-tarutaru.html"],["Nu Mou","Tactics A2","Soft muzzles and long, heavy ears. They know your footsteps so well they set a third cup out before you arrive.","https://www.creativeuncut.com/gallery-08/ffta2-nu-mou.html"],["Au Ra","Final Fantasy XIV","Swept horns and patches of scales. Venn hears the latch turn through her horns. Nella hears a crack forming in the glass.","https://www.creativeuncut.com/gallery-40/ff14ew-female-au-ra-sage.html"],["Viera","Final Fantasy XIV","Tall, upright rabbit ears. One ear turns toward the visitor. The other stays trained on an empty chair.","https://www.creativeuncut.com/gallery-36/ff14sb-viera-concept.html"],["Burmecians","Final Fantasy IX","Long muzzles, whiskers and narrow feet. Their wet prints lead back to a house that vanished before you were born.","https://www.creativeuncut.com/gallery-01/ff9-freya.html"]]
page('studies','Venn and Nella')
line(45,56,'ANEMOIA    /    STUDIES FOR THE GROVE',size=16)
line(43,127,'Venn and Nella','wood',64,paper)
line(972,55,'214     /     814                  01   OF   02',size=15)
line(899,119,'Which pair do you remember?','note',34,mist)
for i,(title,phrase) in enumerate([
 ('Grove orcs','Venn’s tusk is capped in brass. It fits the keyhole on the door behind her.'),
 ('Twilight vampires','The same white moth settles on Venn’s collar every morning for a hundred years.'),
 ('Opal Tide','Their horns echo the shell. If you hold one to your ear, you hear your own kitchen.')]):
    x=45+i*458
    f,url=portraits[i]
    photo(here/f,x,166,434,542)
    block(x,707,434,2,gold)
    line(x,759,title,'wood',37,paper)
    y=prose(x,801,426,phrase,'sans',22,28,mist)
    assert y<865
    pdf.linkURL(url,(x,900-712,x+434,900-166),relative=0,thickness=0)
pdf.showPage()
page('library','Ten other directions')
block(0,0,1440,900,paper)
line(46,54,'ANEMOIA    /    VISUAL REFERENCES',size=16,color=reed)
line(46,130,'Ten other directions','wood',62,ink)
line(1198,55,'02    OF    02',size=16,color=reed)
line(819,118,'Select a name to see its artwork. Each scene is an idea for the Grove.','sans',19,reed)
for i,book in enumerate(['Dungeons & Dragons','Final Fantasy']):
    x=48+i*690
    line(x,202,book,'wood',38,ink)
    for j in range(5):
        y=230+126*j
        title,src,body,url=types[5*i+j]
        block(x,y,650,1,lightRule)
        w=line(x,y+38,title,'wood',29,reed)
        block(x,y+44,w,0.9,reed)
        sw=pdfmetrics.stringWidth(src,'mono',15)
        line(x+646-sw,y+36,src,'mono',15,reed)
        last=prose(x,y+78,641,body,'sans',21,26,ink)
        assert last<=y+110, (last,y,title)
        pdf.linkURL(url,(x,900-y-116,x+649,900-y-1),relative=0,thickness=0)
pdf.showPage()
pdf.save()
