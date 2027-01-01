"""Publish the exact SQL constraints and the observed storage in this reading edition."""
import json, csv, sqlite3
from pathlib import Path

REPORT_INTS=set('starting crosses kept visits distinct_roots count species_slot talent_slot position populated distinct same_family nulls singletons largest_group comparable_pairs equal_pairs different_pairs compared omitted_nulls equal different'.split())
REPORT_REALS=set('expected_starts expected_crosses first_try expected_count chance cosine entropy_bits match_rate fraction_equal minimum p10 median mean maximum distance no_calendar no_stats text_cosine shape voice values home customs tactics combat training abilities calendar'.split())
def sqlname(k):
    return '"'+k.replace('"','""')+'"'

def emit(db,dest):
    declarations={name:{r[0]:r[1:] for r in db.execute('SELECT field,type_name,optional,owner,letter FROM '+lookup)}
                  for name,lookup in [('roster','dictionary'),('monsters','monster_dictionary')]}
    result={}
    diagram=['flowchart LR']
    tables=set()
    for name,kind in db.execute("SELECT name,type FROM sqlite_master WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' ORDER BY type,name"):
        columns=[]
        q=sqlname(name)
        rows=db.execute('SELECT * FROM '+q).fetchall()
        for col,f,t,required,default,pk in db.execute('PRAGMA table_info('+q+')'):
            types={type(row[col]) for row in rows if row[col] is not None}
            assert len(types)==1,(name,f,types)
            storage={int:'INTEGER',str:'TEXT',float:'REAL'}[types.pop()]
            if kind=='table':assert storage==t,(name,f,t,storage)
            info=dict(field=f,storage=storage,contains_null=any(r[col] is None for r in rows))
            if kind=='table':info.update(nullable=not required,pk_order=pk)
            if name in declarations:
                logical,opt,owner,letter=declarations[name][f]
                info.update(logical=logical,nullable=opt=='Yes',owner=owner,letter=letter)
            columns.append(info)
        if kind=='table':
            keys=[r['field'] for r in sorted(columns,key=lambda r:r['pk_order']) if r['pk_order']]
            diagram.append('  t_'+name+'["'+name+'<br/>PK  '+' + '.join(keys)+'"]')
            tables.add(name)
        result[name]=dict(kind=kind,row_count=len(rows),columns=columns)
    refs=[]
    for child,fields,parent,keys in db.execute('SELECT * FROM foreign_keys ORDER BY child,field'):
        assert child in tables and parent in tables
        refs.append(dict(child=child,fields=fields.split(),parent=parent,keys=keys.split()))
        diagram.append('  t_'+child+' -->|"'+fields.replace(' ',' + ')+' → '+keys.replace(' ',' + ')+'"| t_'+parent)
    assert len(refs)==58
    for p in sorted((dest/'csv').glob('*.csv')):
        if p.stem not in result:
            with p.open(encoding='utf-8-sig',newline='') as f:
                reader=csv.DictReader(f)
                rows=list(reader)
            assert p.stem in ('route_costs','root_requirements','chapter_draws','pair_distances','creature_prose','equality_pairs','sensitivity','field_coverage','distance_history','monster_columns','monster_relations')
            columns=[dict(field=k,storage='INTEGER' if k in REPORT_INTS else 'REAL' if k in REPORT_REALS else 'TEXT',
                          contains_null=any(r[k]=='' for r in rows)) for k in rows[0]]
            result[p.stem]=dict(kind='report',row_count=len(rows),columns=columns)
        result[p.stem]['csv']='csv/'+p.name
    (dest/'relations.mmd').write_text('\n'.join(diagram)+'\n',encoding='utf-8')
    manifest=dict(null_encoding='Empty field in CSV. SQL NULL in tables. Report text with no matching terms is empty.',
        scope='Column types apply to every row. View and report storage describes this snapshot. schema.sql declares input constraints.',
        relations=result,foreign_keys=refs)
    (dest/'column_types.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')

def convert(raw,kind):
    if raw=='':return None
    return {'INTEGER':int,'REAL':float,'TEXT':str}[kind](raw)

def read_rows(folder,entry):
    cols=entry['columns']
    fields=[r['field'] for r in cols]
    with (folder/entry['csv']).open(encoding='utf-8-sig',newline='') as f:
        reader=csv.reader(f)
        assert next(reader)==fields,entry['csv']
        for r in reader:
            assert len(r)==len(cols)
            yield tuple(convert(s,c['storage']) for s,c in zip(r,cols))

def restore(folder,target=None,check=True):
    """Rehydrate the 44 source tables and independently evaluate the views."""
    manifest=json.loads((folder/'column_types.json').read_text(encoding='utf-8'))
    relations=manifest['relations']
    db=sqlite3.connect(':memory:')
    db.executescript((folder/'schema.sql').read_text(encoding='utf-8'))
    assert db.execute('PRAGMA foreign_keys').fetchone()==(1,)
    db.execute('BEGIN')
    db.execute('PRAGMA defer_foreign_keys=ON')
    for name,entry in relations.items():
        if entry['kind']!='table':continue
        marks=','.join(['?']*len(entry['columns']))
        db.executemany('INSERT INTO '+sqlname(name)+' VALUES ('+marks+')',read_rows(folder,entry))
    db.commit()
    assert not db.execute('PRAGMA foreign_key_check').fetchall()
    assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
    if check:
        from collections import Counter
        cells=files=0
        for name,entry in relations.items():
            if 'csv' not in entry:continue
            rr=list(read_rows(folder,entry))
            assert len(rr)==entry['row_count'],name
            files+=1
            cells+=len(rr)*len(entry['columns'])
            if entry['kind']!='report':
                query='SELECT * FROM '+sqlname(name)
                assert Counter(rr)==Counter(db.execute(query)),name
            for i,c in enumerate(entry['columns']):
                assert c['contains_null']==any(r[i] is None for r in rr),(name,c)
        print('Checked',files,'CSV files,',cells,'cells and all exported SQL relations.')
    if target is not None:
        # Refuse to replace a working copy, including the supplied release.
        with target.open('xb'):pass
        out=sqlite3.connect(target)
        try:db.backup(out)
        finally:out.close()
    db.close()

if __name__=='__main__':
    import argparse
    p=argparse.ArgumentParser(description='Restore or verify a trusted, locally generated Lantern Ward edition.')
    p.add_argument('edition',type=Path)
    p.add_argument('--new-database',type=Path)
    p.add_argument('--edited-tables',action='store_true',help='Load edited source tables under the same SQL constraints. Skip old report comparisons.')
    opts=p.parse_args()
    restore(opts.edition,opts.new_database,not opts.edited_tables)
