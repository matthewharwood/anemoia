"""Build the relational model. No game assets, profile or engine state are written."""
from schema import *
from distance import BLOCKS, audit, summary
from collections import Counter
from itertools import combinations
import sqlite3

def address(i):
    s=''
    while i:
        i,d=divmod(i-1,26)
        s=chr(65+d)+s
    return s

def expand():
    rows=load_data()
    story=sorted(read('bonds'),key=lambda b:int(b['slot']))
    names={r['person_id']:r['name'] for r in rows}
    gifts={'lw_nella':'tin','lw_venn':'tracing','lw_sela':'glass'}
    sites={'lw_nella':'House, by the fire','lw_venn':'House, outside by the path','lw_sela':'Tinker’s house on East Street',
           'lw_perrin':'Clover apiary','lw_rill':'Plum orchard','lw_ysra':'Moon herbary','lw_ida':'Reed loom'}
    for r in rows:
        n=r['person_id']
        r['chapter_gift']=gifts.get(n)
        r['anchor']=sites.get(n,r['road_title'])
        r['friend_a'],r['friend_b']=[names[b['target_id']] for b in story if b['source_id']==n]
        r['evidence']={'New':'New adult, story and kit proposed.',
          'Specialist':'Existing workshop and class. Adult profile and recruitment proposed.',
          'Resident':'Current recruit, class and gift. New lore and personal scenes proposed.'}[r['origin']]
        r['recruit']='Revisit the road after a clear or catch. Complete her request, talk and reach 2 trust.'
        if r['origin']=='Specialist':
            r['recruit']='Build the '+r['anchor'].lower()+'. Revisit her road, complete the request, talk and reach 2 trust.'
        if n in ('lw_nella','lw_venn'):
            r['recruit']='Rescue both after building Home. Meet, talk and reach 2 trust. If second, clear floor one with the first companion.'
        if n=='lw_sela':
            r['recruit']='Build the stall, win in Lantern Wood and return. Meet, talk, reach 2 trust and clear floor one with the first companion.'
    return rows

IDENTITY='class_type name portrait appearance line ancestry occupation age origin stat_id person_id gender road_title anchor recruit request return_scene friend_a friend_b'
FLAVOUR='flower planet gem birthday birth_year birthplace district planet_name planet_custom birthday_rite keepsake chapter_gift'
SOCIAL='voice ideal temper motive fault under_pressure kindness boundary wish fear secret first_memory social_ritual room rain_habit off_duty heirloom pastime meal drink scent instrument tool languages lucky_sign pet_peeve trade_sign'
SYSTEM='tier parent_a parent_b inherit_a inherit_b role rank_pref special rule cost weakness weapon basic field_move lesson trigger_kind runtime_key evidence'
TAGS='height_cm frame silhouette hue material motion cadence audience method work_hours household spending element meal_kind music_family leisure gift_style memory_sense gem_colour flower_colour road crossing birthday_month birthday_day day_of_year depth'
STATS=list(combat(read('classes')[0]))
D20=list(d20(read('adventurers')[0],read('adventurers')[0]['priorities']))
FIELDS=terms(' '.join([IDENTITY,FLAVOUR,SOCIAL,SYSTEM]))+STATS+D20+terms(TAGS)
def districts():
    result={}
    for group,fields in [('Portrait',IDENTITY),('Emblems',FLAVOUR),('Private life',SOCIAL),
                          ('Class',SYSTEM),('First Light',STATS),('Tabletop',D20),('Design cues',TAGS)]:
        for f in terms(fields):result[f]=group
    return result

def rich_segments(rows):
    pieces=[]
    for r in rows:
        for f in sorted(RICH & r.keys()):
            s=r[f]
            end=s.find('. ')+1 or len(s)
            style='Italic' if f in ['line','secret','weakness'] else 'Bold'
            pieces.append(dict(class_type=r['class_type'],field=f,start_index=0,
                               end_index=len(s[:end].encode('utf-16-le'))//2,style=style))
    return pieces

def create(db,rows,distances):
    db.execute('PRAGMA foreign_keys=ON')
    db.row_factory=sqlite3.Row
    c=Catalog(db)
    assert set(FIELDS)==set(rows[0]) and len(FIELDS)==len(set(FIELDS)),set(FIELDS)^set(rows[0])
    entity={r['name']:r['person_id'] for r in rows}
    c.table('road',[{'road':row['road'],'crossing':i,'road_title':row['title'],
                 'first_sighting':row['intro'],'existing_creature':row['resident']}
                 for i,row in enumerate(CHAPTER['roads'],1)],'road',unique=['crossing','road_title'],own=True)
    c.table('orrery',[dict(planet=s['planet'],planet_name=s['local_name'],legend=s['story'],planet_custom=s['custom'])
                    for s in read('orrery')],'planet',own=True)
    c.table('base_stats',project(rows,['stat_id']+STATS),'stat_id',
            checks=[f'{k}>=0' for k in STATS]+['hp>0','interval_ticks=max(48,170-speed*5)','attack_floor=physical+magick/2'],own=True)
    c.table('class',project(rows,'class_type tier depth runtime_key stat_id lesson role rank_pref trigger_kind weapon basic special cost rule weakness field_move'),
            'class_type',unique=['stat_id','runtime_key','special'],refs={'stat_id':'base_stats.stat_id'},
            checks=['depth BETWEEN 0 AND 3','cost>0',"tier=CASE depth WHEN 0 THEN 'Root' WHEN 1 THEN 'Hybrid' WHEN 2 THEN 'Advanced' ELSE 'Endgame' END"],own=True)
    c.table('study',project(rows,'class_type parent_a parent_b inherit_a inherit_b'),'class_type',
            refs={k:'class.class_type' for k in ['class_type','parent_a','parent_b']},
            checks=['(parent_a IS NULL)=(parent_b IS NULL)','parent_a!=parent_b',
                    'class_type NOT IN (parent_a,parent_b)'],own=True)
    c.execute('CREATE UNIQUE INDEX unique_signature ON study(min(parent_a,parent_b),max(parent_a,parent_b)) WHERE parent_a IS NOT NULL')
    c.table('person',project(rows,'person_id class_type name gender ancestry age birth_year birthday birthday_month birthday_day day_of_year birthplace occupation road planet origin'),
        'person_id',unique=['class_type','name','road','day_of_year'],
        refs={'class_type':'class.class_type','road':'road.road','planet':'orrery.planet'},
        checks=['age>=18','birth_year+age=1200','birthday_month BETWEEN 1 AND 12','birthday_day BETWEEN 1 AND 31',
                "strftime('%m-%d',date('2001-01-01',printf('+%d days',day_of_year-1)))=printf('%02d-%02d',birthday_month,birthday_day)",
                'day_of_year BETWEEN 1 AND 365'],own=True)
    def comp(name,fields,checks=()):
        c.table(name,project(rows,['person_id']+terms(fields)),'person_id',refs={'person_id':'person.person_id'},checks=checks,own=True)
    comp('story','portrait appearance voice line keepsake chapter_gift anchor recruit request return_scene evidence secret ideal languages tool')
    comp('daily_life',[f for f in read('life')[0] if f not in ('person_id','secret')])
    comp('design_cues',[k for k in read('traits')[0] if k!='person_id']+['temper']+terms(
        'meal_kind music_family leisure gift_style memory_sense gem_colour flower_colour'),['height_cm>0'])
    comp('adventurer',D20,['proficiency=2','d20_hp=die+mod_constitution','unarmored_ac=10+mod_dexterity',
                 'technique_dc=8+technique_attack','initiative=mod_dexterity']+
                 [f'{a}=raw_{a}+bonus_{a} AND raw_{a} BETWEEN 8 AND 15 AND bonus_{a} BETWEEN 0 AND 2' for a in FULL])
    languages=sorted({l for r in rows for l in r['languages'].split(', ')})
    c.table('language',[{'language':l} for l in languages],'language')
    c.table('speaker',[dict(person_id=r['person_id'],language=l) for r in rows for l in r['languages'].split(', ')],
            'person_id language',refs={'person_id':'person.person_id','language':'language.language'})
    c.table('skill',[dict(skill_name=s,ability=FULL[ABILITIES.index(k)]) for s,k in SKILLS.items()],'skill_name')
    c.table('skill_training',[dict(person_id=r['person_id'],skill_name=s) for r in rows for s in r['trained_skills'].split(', ')],
        'person_id skill_name',refs={'person_id':'person.person_id','skill_name':'skill.skill_name'})
    bonds=[]
    for b in read('bonds'):
        bonds.append(dict(source_id=b['source_id'],target_id=b['target_id'],slot=int(b['slot']),
                          **pick(b,'kind shared_object tension after')))
    c.table('bond',bonds,'source_id target_id',unique=['source_id slot'],
            refs={'source_id':'person.person_id','target_id':'person.person_id'},checks=['source_id<>target_id','slot IN (1,2)'])
    c.view('ties',"""SELECT a.name AS source,b.name AS target,k.kind,k.shared_object,k.tension,k.after,k.source_id,k.target_id,k.slot
FROM bond k JOIN person a ON a.person_id=k.source_id JOIN person b ON b.person_id=k.target_id
ORDER BY a.name,k.slot""")
    c.view('companions',"""SELECT x.source_id, a.name AS friend_a, b.name AS friend_b FROM bond x
JOIN bond y ON y.source_id=x.source_id AND y.slot=2 JOIN person a ON a.person_id=x.target_id
JOIN person b ON b.person_id=y.target_id WHERE x.slot=1""")
    c.owners.update({'friend_a':'companions','friend_b':'companions'})
    pools=pairs(rows)
    c.table('pair_rule',project(pools,'class_a class_b rule_kind study_result guided_result'),'class_a class_b',
            refs={k:'class.class_type' for k in ['class_a','class_b','study_result','guided_result']},
            checks=['class_a<=class_b','guided_result IS study_result'])
    c.table('outcome',[dict(class_a=p['class_a'],class_b=p['class_b'],ordinal=i,result_class=result,weight=1)
           for p in pools for i,result in enumerate(p['pool'],1)],'class_a class_b ordinal',
           refs={'class_a class_b':'pair_rule.class_a class_b','result_class':'class.class_type'},checks=['ordinal>=1','weight>0'])
    c.view('pair_index',"""SELECT pr.class_a,pr.class_b,pr.study_result,pr.rule_kind,
 (SELECT group_concat(w.result_class,' / ') FROM
   (SELECT result_class FROM outcome o WHERE o.class_a=pr.class_a AND o.class_b=pr.class_b ORDER BY o.ordinal) AS w) AS pool,
 pr.guided_result FROM pair_rule pr ORDER BY pr.class_a,pr.class_b""")
    c.view('pair_lookup',"""SELECT * FROM pair_index UNION ALL
SELECT class_b,class_a,study_result,rule_kind,pool,guided_result FROM pair_index WHERE class_a<>class_b""")
    c.view('chapter_pools',"""SELECT class_a,class_b,pool,study_result FROM pair_index WHERE rule_kind='Chapter'""")
    c.table('arrival_growth',[dict(grade=g,roll_min=lo,roll_max=hi,bonus_hundredths=inc) for g,lo,hi,inc in GROWTH],
            'grade',checks=['roll_min>=1 AND roll_max<=100 AND roll_min<=roll_max'])
    c.table('comparison',[dict(left_id=entity[p['first']],right_id=entity[p['second']],
              **{k:v for k,v in p.items() if k not in ('first','second')}) for p in distances],
            'left_id right_id',refs={'left_id':'person.person_id','right_id':'person.person_id'},
            checks=['left_id<>right_id','distance BETWEEN 0 AND 1'])
    c.view('class_edges',"""SELECT parent_a AS prerequisite,class_type AS result_class,inherit_a AS contribution FROM study WHERE parent_a IS NOT NULL
UNION ALL SELECT parent_b,class_type,inherit_b FROM study WHERE parent_b IS NOT NULL""")
    c.view('path',"""WITH RECURSIVE steps(base,goal,depth) AS (
 SELECT prerequisite,result_class,1 FROM class_edges
 UNION SELECT steps.base,e.result_class,steps.depth+1 FROM steps JOIN class_edges e ON steps.goal=e.prerequisite WHERE steps.depth<35)
 SELECT base,goal,min(depth) AS steps FROM steps GROUP BY base,goal""")
    # Prefer the person relation as owner of her street and planet IDs.
    c.owners.update({'road':'person','planet':'person'})
    order='CASE '+ident('class')+'.class_type '+' '.join(f"WHEN {lit(r['class_type'])} THEN {i}" for i,r in enumerate(rows))+' END'
    selected=',\n '.join(f'{ident(c.owners[f])}.{ident(f)}' for f in FIELDS)
    view=c.view('roster',f"""SELECT {selected}
FROM class JOIN person USING (class_type) JOIN study USING (class_type)
JOIN base_stats USING (stat_id) JOIN story USING (person_id)
JOIN daily_life USING (person_id) JOIN design_cues USING (person_id)
JOIN adventurer USING (person_id) JOIN orrery USING (planet) JOIN road USING (road)
JOIN companions ON companions.source_id=person.person_id ORDER BY {order}""")
    assert view==rows
    add_dictionary(c,rows)
    c.table('rich_run',rich_segments(rows),'class_type field start_index',
        refs={'class_type':'class.class_type','field':'dictionary.field'},checks=['start_index>=0 AND end_index>start_index'])
    # A1 is an address in the initial flat export. Use the stable key after sorting.
    nullexpr='CASE d.field '+' '.join(f"WHEN {lit(k)} THEN r.{ident(k)} IS NULL" for k in sorted(NULLABLE.intersection(FIELDS)))+' ELSE 0 END'
    c.view('cell_types',f"""WITH numbered AS (
 SELECT roster.*,1+row_number() OVER (ORDER BY {order.replace(ident('class')+'.','roster.')}) AS sheet_row FROM roster)
SELECT d.letter||r.sheet_row AS address,r.class_type,r.person_id,d.letter,d.field,d.type_name,d.storage,d.optional,
 {nullexpr} AS is_null,d.owner
FROM numbered r CROSS JOIN dictionary d ORDER BY r.sheet_row,d.position""")
    c.table('design_trials',read('alternatives'),'class_type',unique=['alternative'],refs={'class_type':'class.class_type'})
    c.table('research',read('research'),'topic',unique=['url'])
    c.table('symbol',read('icons'),'class_type',unique=['symbol_key','figma_set'],refs={'class_type':'class.class_type'})
    c.table('foreign_keys',c.linkmap,'child field')
    db.commit()
    assert db.execute('PRAGMA integrity_check').fetchone()[0]=='ok' and not db.execute('PRAGMA foreign_key_check').fetchall()
    return c

def add_dictionary(c,rows):
    metrics=describe(rows)
    fields=[]
    for j,f in enumerate(FIELDS,1):
        vs=[r[f] for r in rows]
        group,method,scale=metrics.get(f,('Prose' if f in PROSE else 'Context','Cosine screen' if f in PROSE else 'Reported only',None))
        unique=len({v for v in vs if v is not None})
        detail=DETAILS.get(f, label(f)+' for the proposed adult profile.')
        fields.append(dict(position=j,letter=address(j),field=f,heading=label(f),section=districts()[f],
          type_name=logical_type(f,vs),storage=sqltype(vs),optional='Yes' if f in NULLABLE else 'No',
          owner=c.owners[f],meaning=detail,comparison_group=group,method=method,
          variation=str(scale) if scale else 'n.a.',distinct_values=unique,populated=sum(v is not None for v in vs)))
    assert len({r['heading'] for r in fields})==len(fields)
    c.table('dictionary',fields,'field',unique=['position','heading','letter'])
if __name__=='__main__':
    r=expand()
    c=create(sqlite3.connect(':memory:'),r,audit(r))
    print({k:len(v) for k,v in c.tables.items()})
