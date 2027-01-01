"""Layout primitives shared by the two print companions. Coordinates start at top left."""
from reportlab.pdfbase import pdfmetrics
from reportlab.lib.utils import ImageReader
from functools import lru_cache
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor
from reportlab.pdfbase.pdfmetrics import stringWidth as sw

W,H=728,968
L,E=42,686
ink='#19393A';pine='#185C57';dark='#103D3F';paper='#FCFBF6';muted='#4B6464';copper='#99461F'
sage='#E5EFE9';fog='#EFF1EB';peach='#F8E9DA';white='#FFFFFF';gold='#F4BD77';linec='#CFD9D1'

@lru_cache(maxsize=256)
def picture(path):
    # Use the image content instead of its file path for the PDF resource key.
    return ImageReader(str(path))

def register_fonts(directory):
    for alias,file in [('R','segoeui.ttf'),('B','segoeuib.ttf'),('I','segoeuii.ttf'),
                       ('S','georgia.ttf'),('SB','georgiab.ttf'),('SI','georgiai.ttf'),('M','consola.ttf')]:
        pdfmetrics.registerFont(TTFont(alias,str(directory/file)))

def color(s):
    return HexColor(s)

def drawing(c):
    fontmiss=set()
    def box(x,y,w,h,bg=white,stroke=None,r=0):
        c.setFillColor(color(bg))
        if stroke:c.setStrokeColor(color(stroke));c.setLineWidth(.7)
        c.roundRect(x,H-y-h,w,h,r,stroke=bool(stroke),fill=1)
    def line(x,y,u,v,col=linec,width=.7,dash=None):
        c.saveState()
        if dash:c.setDash(dash)
        c.setStrokeColor(color(col));c.setLineWidth(width)
        c.line(x,H-y,u,H-v);c.restoreState()
    def dot(x,y,r,bg):
        c.setFillColor(color(bg));c.circle(x,H-y,r,fill=1,stroke=0)
    def text(x,y,s,size=11,font='R',col=ink,w=None,align='left',minsize=None):
        s=str(s)
        minsize=minsize if minsize else .83*size
        if w and sw(s,font,size)>w:size=w*size/sw(s,font,size)
        assert size>=minsize-.15,(c.getPageNumber(),s,size,minsize,w)
        for ch in s:
            if ord(ch)>126 and ord(ch) not in pdfmetrics.getFont(font).face.charToGlyph:fontmiss.add((font,ch))
        c.setFillColor(color(col));c.setFont(font,size)
        f={'left':c.drawString,'right':c.drawRightString,'center':c.drawCentredString}[align]
        f(x,H-y,s)
        return sw(s,font,size)
    def wrap(s,w,f,z):
        rows=[]
        for part in str(s).split('\n'):
            cur=''
            for word in part.split():
                joined=(cur+' '+word).strip()
                if sw(joined,f,z)<=w:cur=joined
                else:
                    if cur:rows.append(cur)
                    cur=word
            if cur:rows.append(cur)
        return rows
    def para(x,y,w,s,z=11.8,f='R',col=ink,lh=None,bottom=None,limit=None):
        lh=lh if lh else z*1.36
        start=z
        while True:
            rows=wrap(s,w,f,z)
            if (not bottom or y+z+(len(rows)-1)*lh<=bottom) and (not limit or len(rows)<=limit):break
            z-=.15;lh*=z/(z+.15)
            assert z>=(start*.79)-.01,(c.getPageNumber(),'overflow',s,z,bottom)
        for i,row in enumerate(rows):text(x,y+z+i*lh,row,z,f,col,w)
        return y+len(rows)*lh
    def tag(x,y,s,w=None,col=copper,align='left',size=9.3):
        text(x,y,s.upper(),size,'B',col,w,align)
    def link(x,y,w,h,page):
        c.linkRect('',f'p{page}',(x,H-y-h,x+w,H-y),relative=0,thickness=0)
    def url(x,y,w,h,s):
        c.linkURL(s,(x,H-y-h,x+w,H-y),relative=0,thickness=0)
    return box,line,dot,text,para,tag,link,url,fontmiss
