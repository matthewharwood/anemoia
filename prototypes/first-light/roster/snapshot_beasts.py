"""Reconcile the game, guide register and observed Figma frames. Run in the checkout."""
import csv, json, re, sys
from pathlib import Path
from rules import DATA, HERE, read

repo=HERE.parents[2]
def source(file):
    return (HERE.parent/file).read_text(encoding='utf-8')
climbs=source('content/climbs.ron')
opponents=source('src/simulation/opponents.rs')
chapter=source('content/chapter.ron')
moves={k:[a,b] for k,a,b in re.findall(r'"(\w+)" => \("([^"]+)", "([^"]+)"\)',opponents)}
training=re.findall(r'title:"(.+?)",symbols:.*?opponent:"([^"]+)",lesson:"([^"]+)"',chapter)
assert len(training)==8
game={}
for k,line in re.findall(r'^\s+"(\w+)":\((name:.*?)\),?$',climbs,re.M):
    foe=dict(re.findall(r'(\w+):"([^"]+)"',line))
    for field in ('hp','attack','interval'):
        foe[field]=int(re.search(field+r':(\d+)',line)[1])
    foe['trick']=re.search(r'trick:(\w+)',line)[1]
    foe['powers']=re.search(r'powers:\[(.*?)\]',line)[1].split(',')
    beat=re.search(r'beats:\[(.*?)\]',line)
    foe['beats']=beat[1].split(',') if beat else {'Echo':['Rear'],'RollCall':['Line'],'Surge':['Front','Sweep']}.get(foe['trick'],['Front'])
    foe['moves']=moves[k]
    game[k]=foe
assert len(game)==len(moves)==29
pool=[(a,b,json.loads(p)) for a,b,p in re.findall(r'\("(\w+)","(\w+)",(\[.*?\])\)',climbs.split('pairings:[')[1].split('routes:{')[0])]
assert len(pool)==5
with (repo/'atlas/features.csv').open(encoding='utf-8-sig',newline='') as f:
    atlas={r['key']:r for r in csv.DictReader(f) if r['key'][0] in '156'}
frames=read('plates')
assert len(frames)==len(atlas)==120
assert len({f['frame'] for f in frames})==120
books={n:json.loads((repo/f'atlas/books/{n}.json').read_text(encoding='utf-8'))['chapters'] for n in '156'}
records={}
for f in frames:
    key=f['plate']
    r=atlas[key]
    book,i,j=key
    entry=books[book][int(i)-1]['entries'][int(j)-1]
    assert all(r[k]==v for k,v in entry.items())
    assert f['title']==r['name'] and r['subject status']==r['reveal status']=='Proposed'
    records[key]={k:r[k] for k in ['volume','chapter','stage','tower band','stage outcome','page','name','kind','story','memory','play','reveal','model']}
arcade=json.loads((repo/'assets/arcade/stages.json').read_text(encoding='utf-8'))
assert len(arcade)==8
for i,boss in enumerate(arcade,1):
    assert records[f'5{i}1']['name'].lower().endswith(boss['boss'].lower())
assert 'Copper butterfly' in (repo/'src/first_catch/hud.rs').read_text(encoding='utf-8')
assert 'Reuse the 7 mm louse' in records['185']['model']
assert set(k for k in game if game[k]['name'].lower() in {r['name'].lower().removeprefix('the ') for r in records.values()})=={'louse','snail','tortoise','school'}
gates={k:int(re.search(k+r':(\d+)',climbs)[1]) for k in ['catch_below','catch_chance','catch_time']}
assert list(gates.values())==[32,72,4]
payload=json.dumps(dict(game=game,pools=pool,atlas=records,arcade=arcade,training=training,capture=gates),
                   ensure_ascii=False,indent=2)+'\n'
dest=DATA/'creatures.json'
if '--check' in sys.argv:
    assert payload==dest.read_text(encoding='utf-8'), 'Check game and atlas drift before replacing the snapshot.'
else:
    dest.write_text(payload,encoding='utf-8')
print('Matched 120 plates, 29 First Light species, 5 Keeper rules, 8 bosses, 8 training labels and Copper.')
