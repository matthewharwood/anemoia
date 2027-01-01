"""Bake the self-contained reading guide. The selected studio cuts are optional."""
import base64
import json
from pathlib import Path
import re
import xml.etree.ElementTree as ET

HERE=Path(__file__).resolve().parent

def svg_data(path):
    raw=path.read_bytes()
    root=ET.fromstring(raw)
    assert root.tag.endswith('}svg')
    for node in root.iter():
        assert node.tag.rsplit('}',1)[-1] not in {'script','foreignObject','image'}
        for k,v in node.attrib.items():
            key=k.rsplit('}',1)[-1].lower()
            assert not key.startswith('on') and (key!='href' or v.startswith('#'))
            assert not re.search(r'url\((?!#)',v)
    return 'data:image/svg+xml;base64,'+base64.b64encode(raw).decode('ascii')

def write_guide(dest,db,data):
    data['catalog']=[]
    for name,kind in db.execute("SELECT name,type FROM sqlite_schema WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' ORDER BY type,name"):
        assert re.fullmatch('[a-z_]+',name)
        columns=db.execute('PRAGMA table_info("'+name+'")').fetchall()
        keys=sorted([r for r in columns if r['pk']],key=lambda x:x['pk'])
        n=db.execute('SELECT COUNT(*) FROM "'+name+'"').fetchone()[0]
        data['catalog'].append(dict(name=name,kind=kind,pk=' + '.join(x['name'] for x in keys),rows=n,width=len(columns)))
    data['art']={}
    roots=[HERE/'art',dest/'art',HERE.parent.parent.parent/'output/icon-studio-20270101/art']
    for mark in data['symbol']:
        key=mark['symbol_key']
        assert re.fullmatch('[a-z0-9-]+',key) and re.fullmatch('[a-z0-9-]+',mark['plate'])
        cuts={}
        for face in ('enamel','gilt','ink'):
            rel=Path(mark['plate'])/(key+'-'+face+'.svg')
            path=next((root/rel for root in roots if (root/rel).is_file()),None)
            if path:
                cuts[face]=svg_data(path)
        if cuts:data['art'][key]=cuts
    print('Icon study cuts:',sum(len(v) for v in data['art'].values()))
    data['plates']={}
    for f in data['beasts']['field_plate']:
        assert re.fullmatch('[156][1-8][1-5]',f['plate'])
        filename='S'+f['plate']+'.jpg'
        for d in (HERE/'plates',HERE.parent.parent.parent/'atlas/reader/img'):
            if (d/filename).is_file():
                b=(d/filename).read_bytes()
                assert b[:2]==b'\xff\xd8' and b[-2:]==b'\xff\xd9'
                data['plates'][f['plate']]='data:image/jpeg;base64,'+base64.b64encode(b).decode('ascii')
                break
    print('Original atlas plates:',len(data['plates']))
    payload=json.dumps(data,ensure_ascii=False,separators=(',',':'),allow_nan=False).replace('<',r'\u003c').replace('&',r'\u0026')
    html=(HERE/'atlas.html').read_text(encoding='utf-8')
    html=html.replace('__CSS__',(HERE/'atlas.css').read_text(encoding='utf-8'))
    html=html.replace('__JS__',(HERE/'atlas.js').read_text(encoding='utf-8').replace('/*BEASTS*/',(HERE/'creatures.js').read_text(encoding='utf-8')))
    html=html.replace('__DATA__',payload)
    (dest/'Lantern Ward.html').write_text(html,encoding='utf-8')
