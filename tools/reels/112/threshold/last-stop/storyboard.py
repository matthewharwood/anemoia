"""Rebuild with uv run --with reportlab storyboard.py using the installed PP fonts."""
import os
from pathlib import Path
from reportlab.pdfbase import pdfmetrics as fm
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor as color

here = Path(__file__).resolve().parent
out = here.parents[4] / "output/pdf/Anemoia-Last-Stop.pdf"
for key, face in [('story','Woodland-Regular'),('body','NeueMontreal-Regular'),('detail','FraktionMono-Regular'),('italic','EditorialNew-Italic')]:
    fm.registerFont(TTFont(key, str(Path.home()/'Library/Fonts'/('PP'+face+'.ttf'))))
c = Canvas(str(out), pagesize=(1440,900), pageCompression=1)
c.setTitle("Anemoia   /   Last Stop")
c.setAuthor("Anemoia")
c.setSubject("A six-beat storyboard for the Grove")
ink, cream, honey, rose, dim, rule = map(color,('#102b28','#fff8e8','#eec080','#efbdbb','#c2d5c9','#48625b'))
c.setFillColor(ink)
c.rect(0,0,1440,900,fill=1,stroke=0)
def txt(x,y,copy,style='body',size=18,paint=cream,maxw=500,align='left'):
    assert fm.stringWidth(copy,style,size) < maxw, (copy,fm.stringWidth(copy,style,size),maxw)
    c.setFont(style,size)
    c.setFillColor(paint)
    {'left':c.drawString,'center':c.drawCentredString,'right':c.drawRightString}[align](x,900-y,copy)
def line(x,y,x2):
    c.setStrokeColor(rule)
    c.setLineWidth(.75)
    c.line(x,900-y,x2,900-y)
for x, name, beat, time in [(25,'01-Arrival.png','The arrival','00.00'),(973,'02-Recognition.png','The greeting','15.00')]:
    c.drawImage(str(here/name),x,89,442,786,preserveAspectRatio=True,anchor='c')
    txt(x,852,beat,'story',28)
    txt(x+442,850,time+' S','detail',15,honey,align='right')
    line(x,874,x+442)
txt(504,48,'ANEMOIA    /    THE GROVE','detail',14,honey)
txt(936,48,'112   /   PLAN','detail',14,honey,align='right')
txt(502,124,'Last Stop','story',73)
txt(505,163,'You know which stair will creak.','italic',28,rose)
beats = [
    ('00–02','The signal','A bell sounds once. One feeler tips toward the door.','A drop hits the seal and a ring spreads across it.'),
    ('02–05','Two chairs','Venn plants both boots. Nella rises a beat later.','The lamp stays lit over two cups of tea.'),
    ('05–08','Through the seal','Two sets of ripples meet inside the rim. A bead of','water falls from Nella’s collar, then rises to the lamp.'),
    ('08–11','The third stair','Wood creaks. Each footfall sends a soft rebound','through the bodice. The ribbon trails the motion.'),
    ('11–14','The approach','Boots press into wet moss. Venn stops on the left,','then Nella on the right. A key swings once more.'),
    ('14–15','Recognition','They meet our eyes in silence. Behind them, the','snail turns a feeler toward us. It waits.') ]
for i,(t,title,a,b) in enumerate(beats):
    y=193+i*99
    line(504,y,936)
    txt(504,y+31,title,'story',26.5,cream,maxw=319)
    txt(936,y+28,t+' S','detail',14,honey,align='right')
    txt(504,y+57,a,'body',18.5,dim,maxw=433)
    txt(504,y+79,b,'body',18.5,dim,maxw=433)
line(504,787,936)
txt(504,819,'ONE FIXED CAMERA    /    9 × 16    /    15 S','detail',14,honey,maxw=433)
txt(504,847,'Keep the head, foot and shell in view. Only the water','body',18,cream,maxw=433)
txt(504,870,'inside the doorway changes shape.','body',18,cream,maxw=433)
c.showPage()
# The editorial version is a separate, finished cut drawn from the earlier performance.
from tempfile import TemporaryDirectory
from subprocess import run
c.setFillColor(ink)
c.rect(0,0,1440,900,fill=1,stroke=0)
txt(32,45,'ANEMOIA    /    THE GROVE    /    112','detail',14,honey)
txt(1408,45,'EDIT    /    360 FRAMES    /    24 FPS','detail',14,honey,align='right')
txt(32,109,'Last Stop','story',58)
txt(1408,102,'The snail waits for them.','italic',31,rose,align='right')
line(32,132,1408)
shots=[
(31,'00.00–02.58','Arrival','A wet trail bends under the weight','of a house on the move.'),
(76,'02.58–06.50','The door clears','One bell sounds. The seal clears','from the center to its golden rim.'),
(188,'06.50–12.58','The crossing','The women part the water. A closer','view follows their steps onto moss.'),
(340,'12.58–15.00','The waiting room','Back in the clearing, the lamp still','burns above two empty chairs.')]
with TemporaryDirectory() as tmp:
    for i,(frame,t,title,first,second) in enumerate(shots):
        x=32+348*i
        still=Path(tmp)/f"shot{i}.jpg"
        run(['ffmpeg','-v','error','-nostdin','-ss',str(frame/24),'-i',str(here/'Anemoia-Last-Stop.mp4'),'-frames:v','1','-vf','scale=810:1440','-q:v','1',str(still)],check=True)
        c.drawImage(str(still),x,162,332,590.22)
        txt(x,768,t+' S','detail',14,honey)
        txt(x,806,title,'story',30,maxw=330)
        txt(x,837,first,'body',18.3,dim,maxw=333)
        txt(x,860,second,'body',18.3,dim,maxw=333)
        line(x,879,x+332)
    c.linkURL(os.environ["ANEMOIA_LAST_STOP_REFERENCE"],(27,783,291,836),relative=0,thickness=0)
    c.showPage()
c.save()
print(out)
