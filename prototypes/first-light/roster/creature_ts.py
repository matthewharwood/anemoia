"""Generate a checked TypeScript contract from the exact SQL data and the flat dictionary."""
from __future__ import annotations
from collections import defaultdict
from rules import HERE
from bestiary import js,put
import shutil

def build(t,folder):
    table_names=[*dict.fromkeys(r['relation'] for r in t.columns),'monsters']
    table_names.remove('beast_comparison') # tall audit is a report, no need to ship those rows to the ECS
    table_names.append('beast_comparison')
    logical={r['field']:r['type_name'] for r in t.tables['monster_dictionary']}
    optional={(r['relation'],r['column']) for r in t.columns if r['nullable']=='Yes'}
    optional.update(('monsters',r['field']) for r in t.tables['monster_dictionary'] if r['optional']=='Yes')
    literals=defaultdict(set)
    kinds={'name':'MonsterName','parent_a':'MonsterName','parent_b':'MonsterName','offspring':'MonsterName',
        'neighbour':'MonsterName','source_a':'MonsterName','source_b':'MonsterName','related_name':'MonsterName',
        'target_element':'Element','move_element':'Element','element':'Element','secondary':'Element',
        'advantage_a':'Element','advantage_b':'Element','ward_class':'ClassType','talent':'Talent',
        'monster_key':'MonsterKey','species':'SpeciesKey','trick':'string','part':'PlateRole','path':'PathKind'}
    interfaces=[]
    exports=[]
    values=[]
    constructors={'Int':'i','RichText':'rich','TextList':'list','URL':'url'}
    for table in table_names:
        name='MonsterRow' if table=='monsters' else ''.join(s.capitalize() for s in table.split('_'))+'Record'
        columns=[]
        rows=t.tables[table]
        decl={}
        for k in rows[0]:
            vals=[p[k] for p in rows if p[k] is not None]
            inferred={str:'string',float:'number',int:'Int'}[type(vals[0])]
            tp=kinds.get(k,inferred)
            if table in ['monster','monster_cues','monsters','monster_lineage','field_plate','monster_stats','chapter_creature']:
                tp=logical.get(k,tp)
            if table=='field_plate' and k=='stage':tp='Theme'
            if table=='monster' and k=='position':tp='Int'
            if table=='keeper_rule' and k=='source':tp='RecipeKind'
            if table in ['beast_comparison','family_distance'] and k in ('a','b'):tp='MonsterName'
            tp={'String':'string','Real':'number'}.get(tp,tp)
            if tp not in {*constructors,'string','number','PersonId','ClassType'}:literals[tp].update(vals)
            decl[k]=tp
            columns.append('  readonly '+k+': '+tp+(' | null' if (table,k) in optional else '')+';')
        interfaces.append('export interface '+name+' {\n'+'\n'.join(columns)+'\n}')
        if table=='beast_comparison':continue
        exports.append('  readonly '+table+': readonly '+name+'[];')
        def expression(k,v):
            ctor=constructors.get(decl[k])
            return ctor+'('+js(v)+')' if ctor and v is not None else js(v)
        values.append('  '+table+': [')
        for r in rows:
            values.append('    row<'+name+'>({'+','.join(js(k)+':'+expression(k,v) for k,v in r.items())+'}),')
        values.append('  ],')
    head=['// Generated. TypeScript checks every shipped row against the declared shape.',
          'import type {Int, ClassType, PersonId, RichText, TextList} from "./types";',
          'type URL = string & { readonly urlBrand: unique symbol };']
    head.extend('export type '+t+' = '+' | '.join(js(v) for v in sorted(opts))+';' for t,opts in sorted(literals.items()))
    header='\n'.join(head)+'\n'+'\n\n'.join(interfaces)+'\nexport interface Bestiary {\n'+'\n'.join(exports)+'\n}\n'
    decls=['const i=(v:number)=>{if(!Number.isSafeInteger(v))throw Error("Expected integer");return v as Int};',
           'const rich=(v:string)=>v as RichText, list=(v:string)=>v as TextList;',
           'const url=(v:string)=>{if(!v.startsWith("https://"))throw Error("Expected HTTPS");return v as URL};',
           'function row<T>(value:T):T{return value}', 'export const beasts: Bestiary = {']
    put(folder/'bestiary.ts',header+'\n'.join(decls+values+['};','']))
    for f in ['keeper.ts','verify_keeper.ts']:shutil.copyfile(HERE/f,folder/f)
