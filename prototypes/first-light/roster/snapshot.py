"""Freeze the chapter inputs used by the proposal. Run --check to detect drift."""
from pathlib import Path
import re, json, sys

HERE = Path(__file__).resolve().parent
chapter = (HERE.parent/'content/chapter.ron').read_text(encoding='utf-8')
wood = (HERE.parent/'content/wood.ron').read_text(encoding='utf-8')
classes = {}
for line in chapter.split('  classes: {')[1].split('  },')[0].splitlines():
    if not (match := re.search(r'(\w+): \(title:"(.+?)"',line)):
        continue
    key, title = match.groups()
    c = {'class_type':title}
    for key0, out in [('weapon','weapon'),('attack','basic'),('special','special')]:
        c[out]=re.search(key0+r':"([^"]+)"',line)[1]
    for key0,out in [('base','base'),('per_level','growth')]:
        c[out]=re.search(key0+r':\(([\d,]+)\)',line)[1].replace(',',' ')
    classes[key]=c
families=[]
for a,b,pool in re.findall(r'\((\w+),(\w+),\[([,\w]+)\]\)', chapter.split('  families: [')[1]):
    families.append([a,b,pool.split(',')])
roads=[dict(road=r,title=t,resident=f,intro=i) for r,t,f,i in re.findall(
    r'street:(\w+), title:"([^"]+)", resident:"(\w+)",\s+intro:"([^"]+)"',wood)]
assert (len(classes),len(families),len(roads))==(8,36,36)
payload=json.dumps({'classes':classes,'families':families,'roads':roads},ensure_ascii=False,indent=2)+'\n'
dest=HERE/'data/chapter.json'
if '--check' in sys.argv:
    assert payload==dest.read_text(encoding='utf-8'), 'Inspect changes in the source chapter before refreshing.'
else:
    dest.write_text(payload,encoding='utf-8')
print('Matched 8 classes, 36 family pools and 36 Window roads.')
