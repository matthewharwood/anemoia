"""A mixed dissimilarity audit. Only the optional assignment search needs NumPy."""
from __future__ import annotations
from rules import *
from itertools import combinations
from math import log, sqrt, fsum
from statistics import mean,median
from collections import defaultdict

# Give identical weight to each block, then to each term in that block.
# Repeated or nearly unique identities never create a match or separation.
BLOCKS={
    'shape':'height_cm frame silhouette hue material motion',
    'voice':'cadence audience temper method',
    'values':'motive fault under_pressure spending gift_style',
    'home':'age work_hours household district element languages',
    'customs':'meal_kind music_family leisure memory_sense gem_colour flower_colour',
    'tactics':'role rank_pref trigger_kind cost',
    'combat':'hp mp speed physical magick gain_hp gain_mp gain_speed gain_physical gain_magick',
    'training':'analogue pace_ft trained_skills trained_saves',
    'abilities':' '.join('raw_'+f for f in FULL),
    'calendar':'day_of_year planet'
}
BLOCKS={k:v.split() for k,v in BLOCKS.items()}
PROSE='portrait appearance voice line keepsake request return_scene occupation birthplace field_move weakness rule inherit_a inherit_b ideal social_ritual trade_sign off_duty tool'.split()+[x for x in read('life')[0] if x!='person_id']
SETS={'languages','trained_skills','trained_saves'}
def termkind(f,typ):
    if f in SETS: return 'Set overlap'
    if f=='day_of_year':return 'Circular'
    if typ==int:return 'Range'
    return 'Category'

def allterms(rows):
    scales={}
    for fields in BLOCKS.values():
        for f in fields:
            values=[r[f] for r in rows]
            assert all(v is not None and v!='' for v in values)
            if type(values[0])==int:
                scales[f]=(max(values)-min(values)) if not f.startswith('raw_') else 7
    return scales

def gap(f,a,b,scales):
    if f=='day_of_year':
        d=abs(a-b)
        return min(d,365-d)/182
    if f in SETS:
        u=set(a.split(', '))-{'Ward Cant'}
        v=set(b.split(', '))-{'Ward Cant'}
        return len(u^v)/max(1,len(u|v))
    if f in scales:return abs(a-b)/scales[f]
    return float(a!=b)

def describe(rows):
    scales=allterms(rows)
    return {f:(cat,termkind(f,type(rows[0][f])),(182 if f=='day_of_year' else scales.get(f)))
            for cat,fields in BLOCKS.items() for f in fields}

def scores(rows):
    scales=allterms(rows)
    return {(i,j):{cat:mean(gap(f,a[f],b[f],scales) for f in fields)
              for cat,fields in BLOCKS.items()} for (i,a),(j,b) in combinations(enumerate(rows),2)}

def language_check(rows):
    # Look for reused motifs independently from the human-coded tags.
    stop=set(('the a an and of to in that it is are at on she her as for he him with his by their your '+
              'this they from one up or be you out has each when was but can under if into around every '+
              'gets where over before through only takes behind let first some next back so two has more '+
              'after who then way how another until both like all any against off three its other under').split())
    stop.update(r['name'].lower() for r in rows)
    docs=[Counter(w for w in re.findall(r'[^\W\d_]{3,}', ' '.join(r[c] for c in PROSE).lower()) if w not in stop)
          for r in rows]
    freq=Counter(w for d in docs for w in d)
    vectors=[]
    for d in docs:
        tf={w:(1+log(n))*(1+log((len(rows)+1)/(freq[w]+1))) for w,n in d.items()}
        norm=sqrt(sum(v*v for v in tf.values()))
        vectors.append({w:v/norm for w,v in tf.items()})
    result={}
    for i,j in combinations(range(len(rows)),2):
        a,b=vectors[i],vectors[j]
        terms=sorted(((a[w]*b[w],w) for w in a.keys() & b.keys()),reverse=True)
        result[i,j]=(fsum(v for v,w in terms),', '.join(w for v,w in terms[:5]))
    return result

def audit(rows):
    s=scores(rows)
    text=language_check(rows)
    entries=[]
    for (i,j),parts in s.items():
        common=', '.join(f.replace('_',' ') for f in
            'frame silhouette hue material motion cadence audience temper method motive fault under_pressure role rank_pref trigger_kind'.split()
            if rows[i][f]==rows[j][f])
        entries.append(dict(first=rows[i]['name'],second=rows[j]['name'],distance=mean(parts.values()),
                    no_calendar=mean(n for k,n in parts.items() if k!='calendar'),
                    no_stats=mean(n for k,n in parts.items() if k not in ('calendar','training','combat','abilities')),
                    text_cosine=text[i,j][0],overlap=text[i,j][1] or 'No shared words',
                    shared=common or 'None of the 15 cues', **parts))
    return sorted(entries,key=lambda x:x['distance'])

def summary(entries,score='distance'):
    data=sorted(entries,key=lambda r:r[score])
    v=[r[score] for r in data]
    return {'first':data[0]['first'],'second':data[0]['second'],'minimum':v[0],'p10':v[62],
            'median':median(v),'mean':mean(v),'maximum':v[-1]}

def diagnostic():
    base=load_data(False)
    for tag,rows in [('Initial',base),('Published',load_data())] if (DATA/'assignments.psv').exists() else [('Initial',base)]:
        result=audit(rows)
        for k in ['distance','no_calendar','no_stats']:
            print(tag,k,{c:round(v,5) if type(v)==float else v for c,v in summary(result,k).items()})
        for k in ('distance','no_calendar','no_stats','text_cosine'):
            print(k,[(p['first'],p['second'],round(p[k],3),p['overlap' if k=='text_cosine' else 'shared'])
                 for p in sorted(result,key=lambda q:q[k],reverse=k=='text_cosine')[:4]])
if __name__=='__main__':diagnostic()
