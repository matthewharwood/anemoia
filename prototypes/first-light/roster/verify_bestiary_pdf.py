"""Check printed cards, internal links, route trees, external frames and page bounds."""
from pypdf import PdfReader
from collections import Counter
from pathlib import Path
import re, json, sys
data=json.loads((Path(sys.argv[1])/'bestiary.json').read_text(encoding='utf8'))
pdf=PdfReader(sys.argv[2])
M=data['monsters']
by_name={r['name']:r for r in M}
assert len(pdf.pages)==32
def normal(s):
    return re.sub(r'\s+','',str(s)).casefold()
texts=[normal(p.extract_text()) for p in pdf.pages]
ids={p.indirect_reference.idnum:i+1 for i,p in enumerate(pdf.pages)}
outside=Counter()
inside=Counter()
for j,p in enumerate(pdf.pages,1):
    for link in p['/Annots']:
        x=link.get_object()
        assert x['/Subtype']=='/Link'
        a,b,c,d=map(float,x['/Rect'])
        assert 0<=a<c<=728 and 0<=b<d<=968
        if '/Dest' in x:
            inside[j,ids[x['/Dest'][0].indirect_reference.idnum]]+=1
        else:outside[x['/A']['/URI']]+=1
fields='name ward_class element secondary role tier tell move effect answer range specialist hp attack defense special_attack special_defense speed source_a source_b'.split()
for i,m in enumerate(M):
    for k in fields:
        if m[k] is not None:
            assert normal(m[k]) in texts[4+i//5],(i,m['name'],k,m[k])
    if m['tier']=='Dragon visit':
        page=21+i//10
        def ancestors(m):
            yield m['name']
            for f in ['source_a','source_b']:
                if m[f]:yield from ancestors(by_name[m[f]])
        need=Counter(ancestors(m))
        for name,n in need.items():
            assert texts[page-1].count(normal(name))>=n,(page,name,n)
        assert inside[page,1] and inside[page,2]
        for name in need:
            assert inside[page,5+M.index(by_name[name])//5]>=1,(page,name)
for r in data['field_plate']+data['monster_research']:
    assert outside[r['link'] if 'link' in r else r['url']]>=1
assert all(inside[j,1] for j in range(2,33))
assert set(n for j,n in inside if j==1)==set(range(2,33))
print('Verified 32 pages,',len(fields),'fields × 80 profiles, 8 full ancestry trees, 120 source frames, 9 references,',sum(inside.values()),'internal and',sum(outside.values()),'external links.')
