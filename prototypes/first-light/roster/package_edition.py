"""Build a portable edition from selected source, validated data and the atlas's own artwork."""
import argparse,base64,hashlib,json,re,zipfile
from pathlib import Path,PurePosixPath

HERE=Path(__file__).resolve().parent
def sha(b):
    return hashlib.sha256(b).hexdigest()

def build(args):
    entries={}
    def add(name,val):
        if isinstance(val,Path):
            assert val.is_file() and not val.is_symlink(),val
            b=val.read_bytes()
        else:b=val
        k=PurePosixPath(name).as_posix()
        assert k not in entries and ':' not in k and not k.startswith('/') and '..' not in k.split('/')
        if not k.endswith(('.png','.jpg','.pdf','.sqlite3')):
            t=b.decode('utf-8-sig')
            markers=['oai'+'usercontent.com','BEGIN '+'PRIVATE KEY','x-goog-'+'signature=']
            assert not any(s.lower() in t.lower() for s in markers),k
            assert not re.search(r'(?i)(?:authorization\s*:\s*bearer\s+\S+|[A-Z]:[\\/]Users[\\/])',t),k
        entries[k]=b
    for n in ['README.md','REVIEW.md','examples.sql']:
        p=HERE/n
        add(n,p if p.exists() else HERE.parent/n)
    for p in HERE.iterdir():
        if p.suffix in {'.py','.ts','.js','.css','.html','.cjs'}:
            add('source/'+p.name,p)
    for p in (HERE/'data').iterdir():
        if p.suffix in {'.psv','.json'}:
            add('source/data/'+p.name,p)
    for n in ['atlas.json','beast_validation.json','bestiary.json','column_types.json','Lantern Ward.html',
              'LanternWard.sqlite3','relations.mmd','schema.sql','validation.json']:
        add('edition/'+n,args.edition/n)
    contract=json.loads(entries['edition/column_types.json'])
    for entry in contract['relations'].values():
        if 'csv' in entry:add('edition/'+entry['csv'],args.edition/entry['csv'])
    for f in ['tsconfig.json',*(p+'.ts' for p in ['bestiary','data','ecs','keeper','types','verify','verify_keeper'])]:
        add('edition/ecs/'+f,args.edition/'ecs'/f)
        if f.endswith('.ts'):
            js='compiled/'+f[:-3]+'.js'
            add('edition/ecs/'+js,args.edition/'ecs'/js)
    atlas=json.loads(entries['edition/Lantern Ward.html'].decode().split('<script id="archive" type="application/json">',1)[1].split('</script>',1)[0])
    assert len(atlas['symbol'])==len(atlas['art'])==36 and len(atlas['plates'])==120
    for m in atlas['symbol']:
        k=m['symbol_key']
        for face in ('enamel','gilt','ink'):
            name=k+'-'+face
            svg=base64.b64decode(atlas['art'][k][face].split(',',1)[1],validate=True)
            add('source/art/'+m['plate']+'/'+name+'.svg',svg)
            add('source/pdf-art/'+name+'.png',args.icons/(name+'.png'))
    for k,photo in atlas['plates'].items():
        assert re.fullmatch(r'[156][1-8][1-5]',k)
        add('source/plates/S'+k+'.jpg',base64.b64decode(photo.split(',',1)[1],validate=True))
    add('guides/Women of Lantern Ward.pdf',args.women)
    add('guides/Creatures of Lantern Ward.pdf',args.creatures)
    add('SHA256SUMS',''.join(sha(v)+'  '+k+'\n' for k,v in sorted(entries.items())).encode('utf-8'))
    args.out.parent.mkdir(exist_ok=True,parents=True)
    with zipfile.ZipFile(args.out,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=8) as z:
        for k,v in entries.items():
            info=zipfile.ZipInfo(k,date_time=(2027,1,1,0,0,0))
            info.compress_type=zipfile.ZIP_DEFLATED
            info.external_attr=0o100644<<16
            z.writestr(info,v)
    with zipfile.ZipFile(args.out) as z:
        assert z.testzip() is None and len(z.namelist())==len(entries)
        for name,b in entries.items():assert z.read(name)==b
    print('Verified archive',len(entries),'entries,',args.out.stat().st_size,'bytes, SHA-256',sha(args.out.read_bytes()))

if __name__=='__main__':
    p=argparse.ArgumentParser()
    for k in ['edition','icons','women','creatures','out']:p.add_argument('--'+k,type=Path,required=True)
    build(p.parse_args())
