"""Rules shared by the normalized build, its ECS read model and the diversity audit."""
from __future__ import annotations
from pathlib import Path
from collections import Counter
from itertools import combinations_with_replacement
from datetime import date
import csv, json, re

HERE = Path(__file__).resolve().parent
DATA = HERE/'data'
CHAPTER=json.loads((DATA/'chapter.json').read_text(encoding='utf-8'))
KEYS={v['class_type']:k for k,v in CHAPTER['classes'].items()}
def read(name):
    with (DATA/f'{name}.psv').open(encoding='utf-8') as f:
        rows=list(csv.DictReader(f,delimiter='|'))
    assert all(None not in row and None not in row.values() for row in rows), name
    return rows

def by(rows, field):
    result={r[field]:r for r in rows}
    assert len(result)==len(rows), field
    return result

def slug(v):
    import unicodedata
    a=unicodedata.normalize('NFKD',v).encode('ascii','ignore').decode().lower()
    return re.sub('[^a-z0-9]+','_',a).strip('_')

ATTRS='hp mp speed physical magick'.split()
ABILITIES='st de co in wi ch'.split()
FULL='strength dexterity constitution intelligence wisdom charisma'.split()
SKILL_GROUPS={'st':'Athletics','de':'Acrobatics,Sleight of Hand,Stealth',
              'in':'Arcana,History,Investigation,Nature,Religion',
              'wi':'Animal Handling,Insight,Medicine,Perception,Survival',
              'ch':'Deception,Intimidation,Performance,Persuasion'}
SKILLS={s:k for k,v in SKILL_GROUPS.items() for s in v.split(',')}
DICE={'Barbarian':(12,'st co'),'Bard':(8,'de ch'),'Cleric':(8,'wi ch'),
      'Druid':(8,'in wi'),'Fighter':(10,'st co'),'Monk':(8,'st de'),
      'Paladin':(10,'wi ch'),'Ranger':(10,'st de'),'Rogue':(8,'de in'),
      'Sorcerer':(6,'co ch'),'Warlock':(8,'wi ch'),'Wizard':(6,'in wi')}
PROVENANCE={'lw_nella':'Resident','lw_venn':'Resident','lw_sela':'Resident',
            'lw_perrin':'Specialist','lw_rill':'Specialist','lw_ida':'Specialist','lw_ysra':'Specialist'}
ROOTS=['Cleric','Knight','Warrior','Ranger','Rogue','Mage','Monk','Druid']
TIER=['Root','Hybrid','Advanced','Endgame']
GROWTH=[('Common',1,50,10),('Uncommon',51,75,20),('Rare',76,90,35),
        ('Legendary',91,98,55),('Mythical',99,100,90)]
def d20(b, priorities):
    p=priorities.lower().split()
    assert sorted(p)==sorted(ABILITIES)
    die,saves=DICE[b['analogue']]
    trained=b['skills'].split(',')
    assert len(set(trained))==len(trained) and set(trained)<=set(SKILLS)
    raw=dict(zip(p,[15,14,13,12,10,8]))
    gains=dict(zip(p,[2,1,0,0,0,0]))
    scores={k:raw[k]+gains[k] for k in ABILITIES}
    mod={k:(v-10)//2 for k,v in scores.items()}
    row={'analogue':b['analogue'],'die':die,'proficiency':2,'focus':FULL[ABILITIES.index(p[0])].title(),
         'trained_saves':', '.join(FULL[ABILITIES.index(k)].title() for k in saves.split()),
         'trained_skills':', '.join(trained),'pace_ft':int(b['pace_ft'])}
    for label,src in [('raw_',raw),('bonus_',gains),('',scores),('mod_',mod)]:
        row.update({label+full:src[k] for k,full in zip(ABILITIES,FULL)})
    row.update({'save_'+full:mod[k]+2*(k in saves.split()) for k,full in zip(ABILITIES,FULL)})
    row.update({slug(s):mod[k]+2*(s in trained) for s,k in SKILLS.items()})
    row.update({'d20_hp':die+mod['co'],'unarmored_ac':10+mod['de'],'initiative':mod['de'],
                'passive_perception':10+row['perception'],'passive_insight':10+row['insight'],
                'passive_investigation':10+row['investigation'],'technique_attack':2+mod[p[0]],
                'technique_dc':10+mod[p[0]],'carry_lb':scores['st']*15})
    return row

def combat(c,level=0):
    base=list(map(int,c['base'].split()))
    rate=list(map(int,c['growth'].split()))
    assert len(rate)==len(base)==5 and 0<=level<=60
    stat={attr:base[i]+level*rate[i] for i,attr in enumerate(ATTRS)}
    ticks=max(48,170-5*stat['speed'])
    guard=12 if c['class_type']=='Warrior' else 0
    return {**stat,**dict(zip(['gain_'+a for a in ATTRS],rate)),'start_guard':guard,
            'armor':0,'interval_ticks':ticks,'attack_floor':stat['physical']+stat['magick']//2,
            'casts':stat['mp']//int(c['cost'])}

def load_data(use_final=True):
    people=read('people')
    jobs=by(read('classes'),'class_type')
    assert len(people)==len(jobs)==36 and len(set(r['road'] for r in people))==36
    life,traits,customs,dnd=[by(read(file),'person_id') for file in ['life','traits','customs','adventurers']]
    roads=by(CHAPTER['roads'],'road')
    order=list(jobs)
    people=sorted(people,key=lambda p: order.index(p['class_type']))
    stars=by(read('orrery'),'planet')
    assert set(order)==set(p['class_type'] for p in people)
    assert set(life)==set(traits)==set(customs)==set(dnd)==set(p['person_id'] for p in people)
    assert len(stars)==8
    for key,fields in CHAPTER['classes'].items():
        assert all(jobs[fields['class_type']][k]==v for k,v in fields.items()),key
    tier={}
    parents=[]
    coll=[]
    config=by(read('assignments'),'person_id') if use_final else {}
    for i,p in enumerate(people):
        pid=p['person_id']
        assert re.fullmatch('lw_[a-z0-9_]+',pid)
        k=p['class_type']
        c=jobs[k].copy()
        x,y=c['parent_a'],c['parent_b']
        assert order[i]==k
        if x:
            assert y and x!=y and x in tier and y in tier
            level=1+max(tier[x],tier[y])
            parents.append(tuple(sorted((x,y))))
        else:
            assert not y and k in ROOTS
            level=0
        tier[k]=level
        a=dnd[pid].copy()
        cu=customs[pid].copy()
        if use_final:
            final=config[pid]
            assert a['priorities'].split()[:2]==final['priorities'].split()[:2]
            a['priorities']=final['priorities']
            for f in ['birthday_month','birthday_day','planet']:
                cu[f]=final[f]
        m,d=int(cu['birthday_month']),int(cu['birthday_day'])
        bday=date(2001,m,d)
        st=stars[cu['planet']]
        p={**p,'age':int(p['age']),'gender':'Woman',
           'origin':PROVENANCE.get(pid,'New'),'birth_year':1200-int(p['age']),
           'birthday':bday.strftime('%d %B'),'day_of_year':bday.timetuple().tm_yday,
           'birthday_month':m,'birthday_day':d,'planet':st['planet'],'planet_name':st['local_name'],
           'planet_custom':st['custom'],'road_title':roads[p['road']]['title'],
           'crossing':list(roads).index(p['road'])+1,'line':'“'+p['line']+'”',
           'languages':a['languages'].replace(',',', '),'tool':a['tool'],'ideal':a['ideal'],'temper':a['temper']}
        assert p['age']>=18
        t={**traits[pid], **{k2:v for k2,v in cu.items() if k2 not in p}}
        t['height_cm']=int(t['height_cm'])
        c.update({'tier':TIER[level],'depth':level,'cost':int(c['cost']),
                  'runtime_key':KEYS.get(k)})
        assert re.fullmatch('fl_[a-z0-9_]+',c['stat_id'])
        c['lesson']=c['inherit_a']+'. '+c['inherit_b']+'.' if not x else x+' + '+y
        c['parent_a'],c['parent_b']=x or None,y or None
        row={**p, **life[pid],**t,**c, **combat(c), **d20(a,a['priorities'])}
        row.pop('base')
        row.pop('growth')
        coll.append(row)
    assert Counter(tier.values())=={0:8,1:16,2:8,3:4}
    assert len(set(parents))==28
    assert set(Counter(v for pair in parents[:16] for v in pair).values())=={4}
    assert len({x['day_of_year'] for x in coll})==36
    assert Counter(x['birthday_month'] for x in coll)=={n:3 for n in range(1,13)}
    assert len({x['person_id'] for x in coll})==36
    return coll

def pairs(rows):
    translate=lambda k:CHAPTER['classes'][k]['class_type']
    legacy={tuple(sorted([translate(a),translate(b)])):[translate(k) for k in pool]
            for a,b,pool in CHAPTER['families']}
    studies={tuple(sorted((r['parent_a'],r['parent_b']))):r['class_type'] for r in rows if r['parent_a']}
    out=[]
    for a,b in combinations_with_replacement(sorted(r['class_type'] for r in rows),2):
        s=studies.get((a,b))
        old=legacy.get((a,b))
        if old:
            pool=old
            kind='Chapter'
        elif s:
            kind='Signature'
            pool=[s]
        elif a==b:
            kind='Self'
            pool=[a]
        else:
            kind='Equal draw'
            pool=[a,b]
        out.append({'class_a':a,'class_b':b,'rule_kind':kind,
                    'study_result':s,'pool':pool,'guided_result':s,'classic':old})
    return out

if __name__=='__main__':
    rows=load_data(False)
    print('Columns',len(rows[0]),'people',len(rows),'pairs',len(pairs(rows)))
    print('Distinct ancestries',len({r['ancestry'] for r in rows}))
    print('Separate results',[(p['class_a'],p['class_b'],p['study_result']) for p in pairs(rows)
                              if p['study_result'] and p['study_result'] not in p['pool']])
