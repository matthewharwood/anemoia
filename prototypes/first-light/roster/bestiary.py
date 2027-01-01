"""Build the book, chapter and Keeper extensions of the same SQLite edition."""
from __future__ import annotations
import csv, itertools, re, sqlite3, statistics
from pathlib import Path
from database import address
from schema import lit,ident,sqltype,pick,project
from rules import DATA,HERE,read,by,CHAPTER
import json, shutil
from collections import Counter,defaultdict
import creature_distance as cd

FIGMA='https://www.figma.com/design/fA048uzIZu2B91LC4rkmJA/anemoia?node-id='
DOCS=json.loads((DATA/'creatures.json').read_text(encoding='utf-8'))
RAW=DOCS['game']
ATLAS=DOCS['atlas']
FIRST={'111':'louse','112':'snail','521':'tortoise','531':'school'}
ALIASES={**FIRST,'185':'louse'}
def lead(p):
    return ALIASES.get(p,p if p[0]=='1' else p[:2]+'1')
def display(k):
    if k in RAW:return RAW[k]['name']
    t=ATLAS[k]['name']
    if k[0]=='6':return re.split(',| of ',t)[0]
    return t[4].upper()+t[5:] if t.startswith('The ') else t
def rich_span(s):
    j=s.find('. ')
    return len((s[:j+1] if j>=0 else s).encode('utf-16-le'))//2
def js(x):return json.dumps(x,ensure_ascii=False,separators=(',',':'),allow_nan=False)
def put(p,v):p.write_text(v,encoding='utf8')
def names(k):return ', '.join(display(v) for v in k)
def many(values):return ' · '.join(values)
def fragment(p):
    return FIGMA+p['frame'].replace(':','-')
def rounded(rows):
    return [{k:round(v,6) if isinstance(v,float) else v for k,v in r.items()} for r in rows]
def clean_ref(a,b):
    assert a!=b
    return tuple(sorted((a,b)))
def paircode(a,b):return '|'.join(sorted([a,b]))
def stage_tables():
    result={}
    for p,r in ATLAS.items():
        if p[0]!='1' and p[2]!='1' or p=='185':continue
        result[lead(p)]=r['stage']
    for row in read('reading'):
        for k in row['additional'].split():
            assert k in RAW and k not in result
            result[k]=row['theme']
    assert len(result)==80 and set(Counter(result.values()).values())=={10}
    for name in set(result.values()):
        live=[RAW[k] for k,v in result.items() if v==name and k in RAW]
        assert len({p for r in live for p in r['powers']})==4
        for attr in ['trick','avatar','powers']:
            assert len(live)==len({tuple(sorted(r[attr])) if attr=='powers' else r[attr] for r in live})
    return result
def find_place(k):
    roads=[r['title'] for r in CHAPTER['roads'] if k==r['resident']]
    if roads:return 'Window Roads · '+many(roads)
    if k in 'skimmer burr chime hopper'.split():return 'Lantern Wood · first floor scout draw'
    if k in 'rime thorn crown'.split():return 'Lantern Wood · deeper floors'
    if k=='snail':return 'Lantern Wood · first floor and chapter routes'
    if k in RAW:
        return {'scoria':'Lantern Wood · middle leader','vesper':'Lantern Wood · final leader',
          'marrow':'Lantern Wood · possible later cairn','dial':'Orrery · high dial',
          'louse':'Rain Arcade · market roof','tortoise':'Rain Arcade · cistern','moth':'High gutter · east ladder',
          'lantern':'Keeper’s house only','school':'Flooded school · underwater bell'}[k]
    return None

class Tables:
    """Dedicated declarations keep source-null and proposal-null values distinct."""
    def __init__(self,c):
        self.c=c
        self.db=c.db
        self.relations=[]
        self.tables={}
        self.columns=[]
    def add(self,name,rows,pk,refs=None,nullable='',unique=(),checks=(),enums=''):
        rows=list(rows)
        assert rows,name
        fields=list(rows[0])
        assert all(fields==list(r) for r in rows),name
        defs=[]
        for key in fields:
            vs=[r[key] for r in rows]
            opt=key in nullable.split()
            assert opt or None not in vs,(name,key)
            sql=sqltype(vs)
            q=ident(key)
            part=q+' '+sql+('' if opt else ' NOT NULL')
            if sql=='TEXT':
                part+=' CHECK(length(trim('+q+'))>0)'
            if key in enums.split():
                part+=' CHECK('+q+' IN ('+','.join(lit(v) for v in sorted(set(vs)-{None}))+'))'
            defs.append(part)
            self.columns.append(dict(relation=name,column=key,storage=sql,nullable='Yes' if opt else 'No',key='PK' if key in pk.split() else 'Value'))
        ql=lambda keys:', '.join(ident(k) for k in keys.split())
        defs.append('PRIMARY KEY ('+ql(pk)+')')
        for u in unique:defs.append('UNIQUE ('+ql(u)+')')
        for field,v in (refs or {}).items():
            target,dest=v.split('.')
            defs.append('FOREIGN KEY ('+ql(field)+') REFERENCES '+ident(target)+' ('+ql(dest)+')')
            self.relations.append(dict(child=name,field=field,parent=target,parent_key=dest))
        defs+=['CHECK ('+s+')' for s in checks]
        self.c.execute('CREATE TABLE '+ident(name)+' (\n  '+',\n  '.join(defs)+'\n) STRICT')
        self.db.executemany('INSERT INTO '+ident(name)+' VALUES ('+','.join('?'*len(fields))+')',[tuple(r.values()) for r in rows])
        self.tables[name]=rows
    def view(self,name,query,keep=True):
        self.c.execute('CREATE VIEW '+ident(name)+' AS\n'+query)
        if keep:self.tables[name]=[dict(r) for r in self.db.execute('SELECT * FROM '+ident(name))]
        return self.tables.get(name)
    def test_failure(self,sql):
        self.db.execute('SAVEPOINT rejected')
        try:
            self.db.execute(sql)
        except sqlite3.IntegrityError:pass
        else:raise AssertionError('invalid accepted: '+sql)
        finally:
            self.db.execute('ROLLBACK TO rejected')
            self.db.execute('RELEASE rejected')

def create_subjects(t,people):
    es=read('elements')
    order={e['element']:i for i,e in enumerate(es)}
    rows=cd.profiles()
    assert len(rows)==80 and len(set(map(display,rows)))==80
    assert all('|' not in display(k) for k in rows)
    classes={r['person_id']:r['class_type'] for r in people}
    readings=stage_tables()
    assert set(readings)==rows.keys()
    assert Counter(r['element'] for r in rows.values())=={e:10 for e in order}
    assert set(r['specialist'] for r in rows.values())=={p[3:] for p in classes}
    t.add('element',({**e,'position':i+1} for i,e in enumerate(es)),'element',
          unique=['keyword','position'],checks=['position BETWEEN 1 AND 8','element<>advantage_a','element<>advantage_b','advantage_a<>advantage_b'])
    esmap=cd.affinity()
    t.add('type_chart',[dict(move_element=a,target_element=b,shift=n) for a,targets in esmap.items() for b,n in targets.items()],
          'move_element target_element',{'move_element':'element.element','target_element':'element.element'},checks=['shift BETWEEN -1 AND 1'])
    frames=by(read('plates'),'plate')
    labels={lead(k):k for k in frames if k!='185' and (k[0]=='1' or k[2]=='1')}
    subjects=[]
    scores=[]
    cues=[]
    responses=[]
    final={r['key']:r['priority'] for r in read('stat_orders')}
    for k,r in rows.items():
        nm=display(k)
        p=labels.get(k)
        s=ATLAS[p] if p else None
        depth=int(r['depth'])
        kind=('Named dragon' if depth==4 else 'Behemoth' if depth==3 else 'Collective' if k in ['131','184'] else 'Species')
        tier=['Root','First cross','Second cross','Behemoth','Dragon visit'][depth]
        live=k in RAW
        capture='Keeper only' if k=='lantern' else 'Chapter target' if live else 'No chapter entry'
        src=many((['First Light'] if live else [])+(['Expedition'] if depth==3 else [])+(['Book '+{'1':'I','5':'V','6':'VI'}[p[0]]] if p else []))
        subjects.append(dict(name=nm,monster_key=k,ward_class=classes['lw_'+r['specialist']],element=r['element'],
          secondary=r['secondary'],kind=kind,tier=tier,depth=depth,position=int(r['seat']),origin=src,
          availability=capture,theme=readings[k]))
        assert r['order'][:2]==final[k][:2]
        scores.append(dict(name=nm,**dict(zip(cd.STATS,cd.vector(final[k]))),first_order=r['order'],priority=final[k]))
        cues.append(dict(name=nm,**pick(r,'role form gait activity social range nature place lure tell move effect answer'),bold_end=rich_span(r['tell'])))
        responses.extend(dict(name=nm,move_element=a,shift=b) for a,b in zip(esmap,cd.response(r,esmap)))
    t.add('monster',subjects,'name',{'ward_class':'class.class_type','element':'element.element','secondary':'element.element'},
          unique=['monster_key','element position'],checks=['depth BETWEEN 0 AND 4','position BETWEEN 1 AND 10','element<>secondary',
          'depth = CASE WHEN position<=3 THEN 0 WHEN position<=6 THEN 1 WHEN position<=8 THEN 2 WHEN position=9 THEN 3 ELSE 4 END'],
          enums='kind tier availability theme')
    namesref={'name':'monster.name'}
    t.add('monster_stats',scores,'name',namesref,unique=['priority'],checks=[ident(k)+' BETWEEN 1 AND 150' for k in cd.STATS]+
          ['+'.join(map(ident,cd.STATS))+'=420','length(priority)=6','substr(first_order,1,2)=substr(priority,1,2)'])
    t.add('monster_cues',cues,'name',namesref,unique=['move','lure','tell','effect','answer'],enums='role form gait activity social range nature')
    t.add('monster_response',responses,'name move_element',{**namesref,'move_element':'element.element'},checks=['shift BETWEEN -1 AND 1'])
    t.add('chapter_creature',[dict(name=display(k),species=k,fl_hp=r['hp'],fl_attack=r['attack'],ticks=r['interval'],
          trick=r['trick'],beats=many(r['beats']),powers=many(r['powers']),hit_one=r['moves'][0],hit_two=r['moves'][1],
          avatar=r['avatar'],hint=r['hint'],game_place=find_place(k)) for k,r in RAW.items()],
          'name',{**namesref,'species':'monster.monster_key'},unique=['species'],checks=['fl_hp>0','fl_attack>0','ticks>=1'],enums='trick')
    t.add('chapter_power',[dict(name=display(k),slot=i+1,talent=v) for k,r in RAW.items() for i,v in enumerate(r['powers'])],
          'name slot',{'name':'chapter_creature.name'},checks=['slot>0'],enums='talent')
    t.add('expedition',[dict(name=display(lead(f'5{i}1')),stage=i,**boss) for i,boss in enumerate(DOCS['arcade'],1)],
          'name',namesref,unique=['stage','boss'],checks=['stage BETWEEN 1 AND 8'])
    plates=[]
    for k,f in frames.items():
        r=ATLAS[k]
        role=('Return' if k=='185' else 'Subject' if k[0]=='1' or k[2]=='1' else r['kind'].split(' · ')[0])
        plates.append(dict(plate=k,name=display(lead(k)),part=role,title=r['name'],book=r['volume'],chapter=r['chapter'],
            page=int(r['page']),classification=r['kind'],stage=r['stage'],tower=r['tower band'],outcome=r['stage outcome'],
            **pick(r,'story memory play reveal model'),annotation=f['annotation'] or None,frame=f['frame'],link=fragment(f),status='Proposed'))
    t.add('field_plate',plates,'plate',namesref,nullable='annotation',unique=['frame','link','book page','name part'],enums='part status')
    t.add('practice_target',[dict(ward_class=c,label=s,lesson=x,related_name='Bell moth' if s=='Bell moth' else None) for c,s,x in DOCS['training']],
          'ward_class',{'ward_class':'class.class_type','related_name':'monster.name'},nullable='related_name')
    t.view('monster_road','''SELECT r.road,r.road_title,c.name,c.species,p.name AS specialist,p.person_id,p.class_type
FROM road r JOIN chapter_creature c ON r.existing_creature=c.species JOIN person p ON p.road=r.road ORDER BY r.crossing''')
    assert len(t.tables['monster_road'])==36
    assert len(plates)==120 and len({r['name'] for r in plates})==55
    assert [sum(r['part']==s for r in plates) for s in ('Subject','Return')]==[55,1]
    return rows,final

def create_kin(t,rows):
    paths=read('lineages')
    main={}
    refs={'parent_a':'monster.name','parent_b':'monster.name'}
    rules={}
    for x,y,pool in DOCS['pools']:
        a,b=clean_ref(display(x),display(y))
        rules[(a,b)]=('Chapter',list(map(display,pool)))
    assert len(rules)==5
    assert {p['child'] for p in paths}=={k for k,r in rows.items() if int(r['depth'])>0}
    kin=[]
    for p in paths:
        k=p['child']; d=int(rows[k]['depth'])
        a,b=display(p['a']),display(p['b'])
        assert 1+max(int(rows[q]['depth']) for q in [p['a'],p['b']])==d
        pair=clean_ref(a,b)
        if d==4:
            assert pair not in rules and rows[p['a']]['depth']=='3'
            kind='Visit'
        elif pair in rules:
            assert display(k) in rules[pair][1]
            kind='Chapter'
        else:
            kind='Proposal'
            rules[pair]=(kind,[display(k)])
        assert pair not in main
        main[pair]=display(k)
        kin.append(dict(name=display(k),source_a=a,source_b=b,**pick(p,'from_a from_b insight'),path=kind))
    assert set(rows)==set(v for p in paths for v in (p['child'],p['a'],p['b']))
    assert all(k in [p['a'] for p in paths]+[p['b'] for p in paths] for k,r in rows.items() if r['depth']!='4')
    t.add('monster_lineage',kin,'name',{'name':'monster.name','source_a':'monster.name','source_b':'monster.name'},
          unique=['source_a source_b'],enums='path',checks=['source_a<>source_b','name NOT IN(source_a,source_b)'])
    visits={clean_ref(p['source_a'],p['source_b']):p['name'] for p in kin if p['path']=='Visit'}
    assert len(rules)==51 and len(visits)==8 and not (rules.keys()&visits.keys())
    rule_rows=[];slots=[]
    for (a,b),(kind,outcomes) in rules.items():
        rule_rows.append(dict(parent_a=a,parent_b=b,source=kind))
        for slot,v in enumerate(outcomes,1):
            slots.append(dict(parent_a=a,parent_b=b,slot=slot,offspring=v))
    t.add('keeper_rule',rule_rows,'parent_a parent_b',refs,enums='source',checks=['parent_a < parent_b'])
    t.add('keeper_slot',slots,'parent_a parent_b slot',{'parent_a parent_b':'keeper_rule.parent_a parent_b','offspring':'monster.name'},checks=['slot>0'])
    t.view('keeper_odds','''SELECT s.parent_a,s.parent_b,r.source,s.offspring,count(*) AS weight,
       sum(count(*)) OVER(PARTITION BY s.parent_a,s.parent_b) AS total,
       count(*)*1.0/sum(count(*)) OVER(PARTITION BY s.parent_a,s.parent_b) AS probability
FROM keeper_slot s JOIN keeper_rule r USING(parent_a,parent_b)
GROUP BY s.parent_a,s.parent_b,s.offspring ORDER BY r.source, s.parent_a,s.parent_b,weight DESC,s.offspring''')
    t.view('keeper_index','''WITH combos AS (
SELECT a.name AS parent_a,b.name AS parent_b,a.depth AS a_depth,b.depth AS b_depth
FROM monster a JOIN monster b ON a.name<=b.name)
SELECT c.parent_a,c.parent_b, c.parent_a||'|'||c.parent_b AS pair_key,
CASE WHEN r.source='Chapter' THEN 'Chapter' WHEN r.source='Proposal' THEN 'Proposal'
     WHEN l.path='Visit' THEN 'Visit' ELSE 'Unavailable' END AS status,
l.name AS featured, (SELECT group_concat(s.offspring,' / ') FROM
  (SELECT offspring FROM keeper_slot z WHERE z.parent_a=c.parent_a AND z.parent_b=c.parent_b ORDER BY slot) s) AS ordered_pool,
CASE WHEN r.source IS NOT NULL THEN 'Spend two captures'
     WHEN l.path='Visit' THEN 'Keep both witnesses'
     WHEN c.a_depth=4 OR c.b_depth=4 THEN 'Named dragon'
     WHEN c.parent_a=c.parent_b THEN 'No same-species rule' ELSE 'No recipe' END AS cost
FROM combos c LEFT JOIN keeper_rule r USING(parent_a,parent_b)
LEFT JOIN monster_lineage l ON c.parent_a=min(l.source_a,l.source_b) AND c.parent_b=max(l.source_a,l.source_b)
ORDER BY c.parent_a,c.parent_b''')
    t.view('keeper_lookup','''SELECT parent_a AS first,parent_b AS second,pair_key,status,featured,ordered_pool,cost FROM keeper_index
UNION ALL SELECT parent_b AS first,parent_a AS second,pair_key,status,featured,ordered_pool,cost FROM keeper_index
WHERE parent_a<>parent_b''',keep=False)
    index=t.tables['keeper_index']
    assert Counter(p['status'] for p in index)=={'Chapter':5,'Proposal':46,'Visit':8,'Unavailable':3181}
    assert t.db.execute('select count(*) from keeper_lookup').fetchone()[0]==6400
    assert all(abs(sum(x['probability'] for x in t.tables['keeper_odds'] if (x['parent_a'],x['parent_b'])==key)-1)<1e-9 for key in rules)
    reachable={display(k) for k,r in rows.items() if r['depth']=='0'}
    wave=[len(reachable)]
    while True:
        new={k for (a,b),k in main.items() if {a,b}<=reachable}-reachable
        if not new:break
        wave.append(len(new));reachable.update(new)
    assert wave==[24,24,16,8,8]
    return rules,visits

def compare(t,rows,final):
    pairs,summary,near=cd.audit(rows,final)
    initial=by(read('initial_cues'),'key')
    first={k:{**r,**initial[k]} for k,r in rows.items()}
    early,_,_=cd.audit(first,{k:r['order'] for k,r in first.items()})
    for p,d in zip(pairs,early):
        assert p['a']==d['a'] and p['b']==d['b']
        p['initial']=d['individual']
    for s in summary:
        family=s['family']
        s['draft_min']=min(r['initial'] for r in pairs if family=='All pairs' or
             (family=='All families' and r['within']=='Yes') or
             (family=='Between families' and r['within']=='No') or
             (rows[r['a']]['element']==rows[r['b']]['element']==family))
    for v in [*pairs,*summary]:
        for k in ['a','b']:v[k]=display(v[k])
    refs={'a':'monster.name','b':'monster.name'}
    t.add('beast_comparison',pairs,'a b',refs,checks=['a<>b','individual BETWEEN 0 AND 1','combined BETWEEN 0 AND 1'])
    t.add('family_distance',summary,'family',refs)
    t.add('nearest_kin',[dict(name=display(q['key']),neighbour=display(q['neighbour']),**pick(q,'gap raw_silhouette family_silhouette')) for q in near],
          'name',{'name':'monster.name','neighbour':'monster.name'},checks=['name<>neighbour'])
    assert summary[-1]['final_min']>.52 and summary[-3]['final_min']>.61 and all(r['family_silhouette']>0 for r in near)
    return dict(mean_individual_silhouette=statistics.mean(r['raw_silhouette'] for r in near),
                mean_affinity_silhouette=statistics.mean(r['family_silhouette'] for r in near),summary=summary)

def make_flat(t):
    fields=read('monster_columns')
    owner=dict(m='monster',c='monster_cues',s='monster_stats',l='monster_lineage',n='nearest_kin',
        p='person',g='chapter_creature',b='expedition',f='field_plate',e='element',x='monsters')
    calc=dict(base_total='+'.join('s.'+f for f in cd.STATS),
        specialist='p.name',trick_boss='b.trick',
        odds="""(SELECT weight||' of '||total FROM keeper_odds o WHERE o.parent_a=min(l.source_a,l.source_b)
                AND o.parent_b=max(l.source_a,l.source_b) AND o.offspring=m.name)""",
        next_steps="""(SELECT group_concat(v,' · ') FROM (SELECT offspring v FROM keeper_slot z
                WHERE m.name IN (z.parent_a,z.parent_b) UNION SELECT h.name v FROM monster_lineage h
                WHERE h.path='Visit' AND m.name IN(h.source_a,h.source_b) ORDER BY v))""")
    for k,n in [('weak_to',1),('resists',-1)]:
        calc[k]=f"""coalesce((SELECT group_concat(move_element,', ') FROM
              (SELECT r.move_element FROM monster_response r JOIN element es ON es.element=r.move_element
               WHERE r.name=m.name AND r.shift={n} ORDER BY es.position)),'None')"""
    exp=[]
    for r in fields:
        f=r['field']
        exp.append((calc[f] if r['table']=='x' else r['table']+'.'+ident(f))+' AS '+ident(f))
    flat=t.view('monsters','SELECT '+',\n '.join(exp)+"""
FROM monster m JOIN monster_stats s ON s.name=m.name JOIN monster_cues c ON c.name=m.name
JOIN person p ON p.class_type=m.ward_class JOIN element e ON e.element=m.element
JOIN nearest_kin n ON n.name=m.name LEFT JOIN monster_lineage l ON l.name=m.name
LEFT JOIN chapter_creature g ON g.name=m.name LEFT JOIN expedition b ON b.name=m.name
LEFT JOIN field_plate f ON f.name=m.name AND f.part='Subject'
ORDER BY e.position,m.position""")
    assert len(flat)==80 and len({r['name'] for r in flat})==80
    dictionary=[]
    for i,r in enumerate(fields,1):
        f=r['field']
        vals=[x[f] for x in flat]
        nullable=r['type'].endswith('?')
        assert nullable==(None in vals),(f,vals.count(None))
        dictionary.append(dict(position=i,letter=address(i),field=f,heading=r['heading'],type_name=r['type'].rstrip('?'),
            storage=sqltype(vals),optional='Yes' if nullable else 'No',owner=owner[r['table']],meaning=r['meaning'],
            populated=len(vals)-vals.count(None),distinct_values=len(set(vals)-{None})))
    t.add('monster_dictionary',dictionary,'field',unique=['position','heading','letter'])
    expr='CASE d.field '+' '.join('WHEN '+lit(r['field'])+' THEN q.'+ident(r['field'])+' IS NULL' for r in dictionary if r['optional']=='Yes')+' ELSE 0 END'
    t.view('monster_cell_types',f"""WITH q AS (SELECT m.*,1+row_number() OVER (ORDER BY e.position,u.position) AS n
       FROM monsters m JOIN monster u ON u.name=m.name JOIN element e ON u.element=e.element)
SELECT d.letter||q.n AS address,q.name,d.letter,d.field,d.type_name,d.storage,d.optional,
 {expr} AS is_null,d.owner FROM q CROSS JOIN monster_dictionary d ORDER BY q.n,d.position""")
    assert len(t.tables['monster_cell_types'])==len(flat)*len(fields)
    for r in flat:
        assert r['base_total']==420 and all(r[k]==v for k,v in cd.types(r).items())
        if r['depth'] in [1,2,3]:assert r['odds'] is not None,r['name']
        assert (r['tier']=='Dragon visit')==(r['next_steps'] is None)
    return flat

def validate_extension(t):
    for sql in [
        "UPDATE monster SET secondary=element WHERE name='Aster'",
        "UPDATE monster SET name='Pip' WHERE name='Aster'",
        "UPDATE monster SET ward_class='Unknown' WHERE name='Pip'",
        "UPDATE monster_stats SET speed='very fast' WHERE name='Pip'",
        "UPDATE monster_stats SET hp=1 WHERE name='Pip'",
        "UPDATE keeper_rule SET parent_b=parent_a",
        "UPDATE keeper_slot SET offspring='Unknown'",
        "UPDATE monster_lineage SET source_a=name WHERE name='Pip'",
        "UPDATE monster_cues SET role='Missing' WHERE name='Pip'",
        "UPDATE field_plate SET status='Current' WHERE plate='511'"]:
        t.test_failure(sql)
    assert t.db.execute("SELECT COUNT(*) FROM monster m JOIN chapter_creature g USING(name) WHERE g.species<>m.monster_key").fetchone()[0]==0
    assert not t.db.execute('PRAGMA foreign_key_check').fetchall()
    assert t.db.execute('PRAGMA integrity_check').fetchone()[0]=='ok'

def assemble(c,dest,writecsv):
    t=Tables(c)
    rows,final=create_subjects(t,c.tables['roster'])
    rules,visits=create_kin(t,rows)
    metrics=compare(t,rows,final)
    flat=make_flat(t)
    t.add('monster_research',read('monster_research'),'topic')
    validate_extension(t)
    c.db.executemany('INSERT INTO foreign_keys VALUES(?,?,?,?)',[tuple(r.values()) for r in t.relations])
    c.tables['foreign_keys'].extend(t.relations)
    c.db.commit()
    for table,rr in t.tables.items():writecsv(dest/'csv'/(table+'.csv'),rr)
    writecsv(dest/'csv/foreign_keys.csv',c.tables['foreign_keys'])
    writecsv(dest/'csv/monster_relations.csv',t.relations)
    writecsv(dest/'csv/monster_columns.csv',t.columns)
    summary=dict(subjects=len(flat),columns=len(flat[0]),typed_cells=len(t.tables['monster_cell_types']),verified_plates=120,
        links=len(t.relations),unique_guide_leads=55,chapter=29,active_rules=5,additional_rules=len(rules)-5,visits=len(visits),
        orientations=6400,comparisons=3160,within=360,invalid_writes=10)
    print(js(summary))
    put(dest/'beast_validation.json',json.dumps(dict(**summary,**metrics),ensure_ascii=False,indent=2)+'\n')
    selected='monsters monster_dictionary monster_lineage element type_chart monster_response field_plate chapter_creature chapter_power expedition practice_target keeper_rule keeper_slot keeper_odds monster_road nearest_kin monster_research'.split()
    data={k:t.tables[k] for k in selected}
    data.update(report=summary,metrics=metrics,relations=t.relations)
    put(dest/'bestiary.json',js(data))
    return t,data

if __name__=='__main__':
    from database import create,expand
    from distance import audit
    from build import writecsv
    import sys
    rows=expand()
    db=sqlite3.connect(':memory:')
    c=create(db,rows,audit(rows))
    dest=Path(sys.argv[1]);(dest/'csv').mkdir(parents=True,exist_ok=True)
    t,data=assemble(c,dest,writecsv)
    print(data['metrics']['summary'][-1])
