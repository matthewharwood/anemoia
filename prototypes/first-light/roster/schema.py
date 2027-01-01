"""SQLite DDL, column dictionary and TypeScript use the same declarations."""
from __future__ import annotations
from rules import *
from distance import PROSE,describe
from collections import defaultdict
from typing import Iterable

TITLES={'class_type':'Class','name':'Name','portrait':'Character','appearance':'Look and feel',
'line':'In her words','origin':'Character status','road':'Street key','road_title':'Window Road',
'secret':'Author secret','request':'Personal request','keepsake':'Favourite gift','work_hours':'Shift',
'birthday':'Birthday','hue':'Colour','gem':'Favourite gemstone','planet':'Planet','rank_pref':'Position',
'stats_id':'Stats key','runtime_key':'Game class key','stat_id':'Stats key','person_id':'Person key',
'parent_a':'Source A','parent_b':'Source B','inherit_a':'Contribution A','inherit_b':'Contribution B',
'trigger_kind':'Trigger','role':'Combat role','cost':'Special MP','rule':'Effect','weakness':'Tradeoff',
'lesson':'Study path','height_cm':'Height (cm)','hp':'HP','mp':'MP','speed':'Speed','physical':'Attack','magick':'Magic',
'gain_hp':'HP / level','gain_mp':'MP / level','gain_speed':'Speed / level','gain_physical':'Attack / level',
'gain_magick':'Magic / level','interval_ticks':'Attack ticks','attack_floor':'Base damage','start_guard':'Initial Guard',
'armor':'Defense','d20_hp':'d20 HP','unarmored_ac':'Base AC','pace_ft':'Pace (ft)','carry_lb':'Load (lb)',
'analogue':'D&D analogue','casts':'MP budget in casts','die':'Hit die sides','proficiency':'d20 proficiency',
'age':'Age in years','gender':'Gender','technique_dc':'Technique DC','focus':'Key ability','pool':'Family outcomes',
'height':'Height','birthday_rite':'Birthday custom','hook':'Visible change','skill':'Study result',
'anchor':'Street meeting','recruit':'Recruitment gate','evidence':'What exists today','chapter_gift':'Game item key',
'friend_a':'First tie','friend_b':'Second tie','closest':'Closest comparison','kind':'Relationship',
'after':'What changes','text_cosine':'Word overlap','no_calendar':'Without calendar',
'no_stats':'Story and tactics','study_result':'Study result','guided_result':'Guided result',
'first':'Person A','second':'Person B','rule_kind':'Family rule','class_a':'Class A','class_b':'Class B',
'role':'Battle role','trait':'Attribute','total':'Total','field_move':'Out of combat'}
def label(x):
    return TITLES.get(x,x.replace('_',' ').capitalize())
def ident(x):
    return '"'+x.replace('"','""')+'"'
def lit(x):
    return "'"+str(x).replace("'","''")+"'"
def terms(s):
    return s.split() if isinstance(s,str) else list(s)
def pick(row,fs):
    return {f:row[f] for f in terms(fs)}
def project(rows,fs):
    return [pick(r,fs) for r in rows]
def short(row):
    return row['name']+' / '+row['class_type']

RICH=set('portrait appearance line return_scene request rule weakness secret after tension'.split())
ENUM=set('tier ancestry gender origin frame silhouette hue material motion cadence audience method motive fault under_pressure work_hours household spending district element meal_kind music_family leisure gift_style memory_sense gem_colour flower_colour role rank_pref trigger_kind planet analogue focus temper rule_kind'.split())
TYPES={'class_type':'ClassType','parent_a':'ClassType','parent_b':'ClassType','class_a':'ClassType','class_b':'ClassType',
'person_id':'PersonId','stat_id':'StatId','road':'RoadKey','runtime_key':'RuntimeClass','planet':'Planet',
'friend_a':'PersonName','friend_b':'PersonName','name':'PersonName','chapter_gift':'GiftKey',
'study_result':'ClassType','guided_result':'ClassType','source_id':'PersonId','target_id':'PersonId',
'left_id':'PersonId','right_id':'PersonId','field':'FieldName','result_class':'ClassType',
'birth_year':'WardYear','birthday':'WardBirthday','trained_saves':'TextList',
'trained_skills':'TextList','languages':'TextList'}
NULLABLE={'parent_a','parent_b','runtime_key','chapter_gift','study_result','guided_result'}
DETAILS={
'class_type':'Unique class label and primary key. One featured woman per class in this edition.',
'name':'Display name. Relationship joins use person_id and survive renaming.',
'origin':'Resident = current recruit. Specialist = named worker proposed as a recruit. New = original proposal.',
'gender':'All roster entities are adult women. Does not encode play eligibility.',
'age':'Completed years at the end of Ward year 1200. Proposed for every character.',
'birthday':'Day and month in the proposed 365-day Ward calendar. Separate integer fields carry the date.',
'birth_year':'Ward year 1200 less age on its last day. Local era, not a Gregorian serial.',
'day_of_year':'1 to 365 inclusive. The year wraps between 365 and 1.',
'planet':'Orrery emblem. Eight local legends share the familiar planet names.',
'planet_name':'Name used in the Ward for this planet. See Orrery.',
'planet_custom':'A local observance under the assigned planet. Independent of the personal birthday rite.',
'ancestry':'Fantasy people or lineage. Sela’s rain drake identity is established. Other labels are proposals.',
'birthplace':'Specific proposed birthplace in the Ward or its hinterland.',
'road':'Stable Window Road key, distinct from the place of birth and current home.',
'crossing':'Order in wood.ron, never a level or a class prerequisite.',
'road_title':'Authored Window Road title. The woman is an associated visitor, separate from its existing resident.',
'portrait':'Author-facing character description. Bold lead sentence in the reading edition.',
'appearance':'Visual direction, including movement and surface detail. Text only.',
'line':'New dialogue written for this roster. Italic in the reading edition.',
'secret':'Writer-only truth. Keep out of player UI until separately witnessed.',
'keepsake':'Favourite gift, separate from gem. Within this roster, only Nella, Venn and Sela have live gift keys.',
'chapter_gift':'Existing gift item key. Blank for proposed gifts without an inventory definition.',
'request':'One personal task or a proposal after meeting the existing resident. See recruitment gate for requirements.',
'return_scene':'Proposed remembered change on returning home after resolving the request.',
'person_id':'Stable entity key across the story, D&D profile and directed bonds. Never a runtime ECS index.',
'friend_a':'Name at the end of her first outgoing story tie. It need not be a friendship.',
'friend_b':'Name at the end of her second outgoing story tie. Open Bonds for both sides.',
'stat_id':'Stable foreign key to Base stats. D&D and social details join on person_id.',
'lesson':'Proposed formal study path or root lesson. Existing family and recruitment unlocks remain separate.',
'parent_a':'First contributing discipline. Both source fields are absent on the eight roots.',
'parent_b':'Second contributing discipline. Does not identify a person or a biological parent.',
'inherit_a':'Technique received from source A, or the opening lead for a root.',
'inherit_b':'Technique received from source B, or the second instruction for a root.',
'depth':'Longest path from a root, in class combinations. Range 0 to 3.',
'runtime_key':'Serialized prototype class. Blank for the 28 classes without a Rust variant.',
'role':'Primary tactical purpose in a formation. Author recommendation.',
'rank_pref':'Suggested placement, never a hard lock on the six active seats.',
'trigger_kind':'Event to watch for the special. See effect for thresholds, timing and valid targets.',
'cost':'MP cost for one activation. Some classes only benefit once per encounter.',
'rule':'Current or proposed special. Integer halves round down. Game class key indicates a current kit.',
'field_move':'Proposed use of the same technique outside a fight.',
'start_guard':'Level-zero Guard before equipment and town effects. The Warrior starts with 12.',
'armor':'Base Defense before gear. Zero is a value, not unknown.',
'interval_ticks':'max(48, 170 − 5 × Speed), at 60 ticks per second without modifiers.',
'attack_floor':'Attack + floor(Magic / 2), before variance, mastery, road or special.',
'casts':'floor(MP / special cost). A budget ceiling before recovery, not a trigger count.',
'analogue':'One of twelve D&D 2024 class inspirations. Uses its die and saves with custom occupational training.',
'focus':'Highest pre-background ability. The design gives it +2 and the second ability +1.',
'die':'Sides on one hit die. Use the full die for the neutral first-level HP calculation.',
'proficiency':'Level-one training bonus used on saves, skills and the signature technique.',
'unarmored_ac':'Neutral defense of 10 + Dexterity modifier. No armor, shield or class feature.',
'd20_hp':'First-level tabletop HP = full hit die + Constitution modifier.',
'initiative':'Dexterity modifier without other features.',
'technique_attack':'House technique check = focus modifier + proficiency.',
'technique_dc':'House technique save DC = 8 + proficiency + focus modifier.',
'carry_lb':'Neutral Medium load benchmark = 15 × Strength. No special size rules.',
'pace_ft':'Proposed ground speed in feet per move. No air or water bonuses.',
'trained_skills':'Occupied training slots. Parsed into a typed proficiency join table.',
'trained_saves':'Two save proficiencies from the tabletop analogue.',
'height_cm':'Upright height to crown, excluding horns, headwear and crests. Maud’s measurement is standing equivalent.',
'evidence':'Boundary between the current playable data and this proposal.',
'recruit':'Actual gate for existing recruits. Proposed invitation for a new recruit, independent of class outcomes.',
'anchor':'The meeting place or current project. The associated road can be revisited later.',
'languages':'Shared Ward Cant and additional languages. The spoken names are proposed.',
'temper':'Default conversational impression. Distinct from speech rhythm and conduct under pressure.',
'voices':'Vocal direction','voice':'Voice direction for reading the sample line.',
'method':'Habitual way of solving a local problem. Used to screen for repeated character choices.',
'material':'Dominant silhouette material or accessory for this character.',
'element':'A recurring motif shared by a small group, independent of class power.',
'gift_style':'How she helps others. The favourite gift records what she likes to receive.',
'work_hours':'Part of the day or natural cycle associated with her work.',
'household':'Living arrangement in the current Ward.',
'gem':'The stone she prefers, independent of an equipped item or gift.',
'flower':'Personal flower. Colour refers to her chosen specimen.',
'meal_kind':'Broad family of the favourite meal, used for comparison.',
'memory_sense':'Leading sense in her first remembered scene.',
'occupation':'Trade she practices away from the formation. A source of personal technique and background training.',
'person_id':'Stable identity and save key for the featured woman. Resolve this to a local entity when loading a session.',
'district':'Broader region of her birth. Compare with birthplace for the specific building or landmark.',
'birthday_rite':'Something she does on her birthday. It may differ from the custom of her planet.',
'ideal':'A principle in her own words. Offer a choice that could cost her something to keep it.',
'motive':'Recurring reason to act, coded across the cast for comparison.',
'fault':'A habit that can get her into trouble. Separate from a tactical weakness.',
'under_pressure':'First response when the plan fails. Use this to contrast two people in the same scene.',
'kindness':'An everyday act of care the player can witness without spending a resource.',
'boundary':'A request to respect. Reaching a trust threshold never cancels this boundary.',
'wish':'A personal outcome she wants in the Ward, independent of class mastery.',
'fear':'Specific loss or situation she dreads. Intended for the writing team.',
'first_memory':'A remembered detail of childhood or an earlier life. Paired with the memory sense tag.',
'social_ritual':'How she greets someone, shares space or starts a conversation.',
'room':'Private quarters in the Ward. Separate from her workplace and birthplace.',
'rain_habit':'Her response to the same rainstorm that passes through the other streets.',
'off_duty':'A small shift in dress or conduct when she leaves work.',
'heirloom':'An inherited or treasured possession. Separate from the item she likes to receive.',
'pastime':'Activity she pursues when nobody needs her professional skill.',
'meal':'A favourite dish. Its flavour family is coded separately.',
'drink':'What to pour at her table.',
'scent':'A smell that can announce her presence before she is visible.',
'instrument':'Sound source she plays or keeps. Musical family is a broader comparison tag.',
'tool':'Tool training associated with her background. No automatic inventory grant.',
'lucky_sign':'An everyday occurrence she treats as a good omen.',
'pet_peeve':'A small and repeatable source of friction, distinct from a personal boundary.',
'trade_sign':'Mark or object that identifies her work in the Ward.',
'tier':'Depth label in the class graph. Only roots can start a branch without two other disciplines.',
'special':'Display name of the charged technique. See cost, trigger and effect for its operation.',
'weakness':'A circumstance where another kit would work better. Use the associated test in Alternatives.',
'weapon':'Signature class equipment in this edition. The story prop she carries may be different.',
'basic':'Name of the ordinary attack. Its unmodified starting value is in Base damage.',
'frame':'Broad body shape for ensemble staging. Height is a separate measurement.',
'silhouette':'Dominant outline or clothing shape to check at a distance.',
'hue':'Dominant costume colour. The role and name provide independent recognition cues.',
'motion':'Characteristic movement or resting gesture for blocking a group scene.',
'cadence':'Speech pace or rhythm. See Voice for delivery in context.',
'audience':'Setting or size of company in which she is most comfortable speaking.',
'spending':'How she tends to handle spare coin. No automatic change to the player balance.',
'music_family':'Sound family of her instrument or personal music practice.',
'leisure':'Shared category of her private pastime. Useful when several activities have different names.',
'gem_colour':'Colour of her preferred specimen. Mineral varieties may have other colours.',
'flower_colour':'Colour of her chosen bloom. The flower name is recorded separately.',
'birthday_month':'One-based calendar month in the 365-day Ward year. Three women per month.',
'birthday_day':'Day of the month, checked against the month length in a year without a leap day.',
}
for a in ATTRS:
    DETAILS[a]='First Light level-zero '+label(a)+', before equipment, town, talents or family rolls.'
    DETAILS['gain_'+a]='Unmodified '+label(a)+' added per level through 60. Arrival bonus rolls are separate.'
for a in FULL:
    for pref,definition in [('raw_','Assigned standard-array score before bonuses.'),('bonus_','Occupational increase of 0, 1 or 2.'),
                             ('','Adjusted score after occupational increases.'),('mod_','floor((adjusted ability − 10) / 2).'),
                             ('save_','Modifier plus proficiency if trained in this save.')]:
        DETAILS[pref+a]=a.title()+'. '+definition
for skill,key in SKILLS.items():
    DETAILS[slug(skill)]=FULL[ABILITIES.index(key)].title()+' modifier plus proficiency if trained in '+skill+'.'
for a in ['insight','investigation','perception']:
    DETAILS['passive_'+a]='10 + the '+a+' skill modifier.'
def logical_type(field,values):
    if field in TYPES: return TYPES[field]
    if field in RICH:return 'RichText'
    if field in ENUM:return ''.join(w.capitalize() for w in field.split('_'))
    val=next(v for v in values if v is not None)
    return {str:'String',int:'Int',float:'Real'}[type(val)]
def sqltype(values):
    types={type(v) for v in values if v is not None}
    if types=={int}:return 'INTEGER'
    if types=={float} or types=={float,int}:return 'REAL'
    assert types=={str},types
    return 'TEXT'

class Catalog:
    def __init__(self,db):
        self.db=db
        self.ddl=['PRAGMA foreign_keys=ON;']
        self.tables={}
        self.keyfields={}
        self.owners={}
        self.linkmap=[]
    def execute(self,ddl):
        self.db.execute(ddl)
        self.ddl.append(ddl+';')
    def table(self,name,rows,pk,*,unique=(),refs=None,checks=(),own=False):
        pk=terms(pk)
        rows=list(rows)
        assert rows,name
        keys=list(rows[0])
        assert all(set(row)==set(keys) for row in rows)
        definitions=[]
        for f in keys:
            vs=[r[f] for r in rows]
            t=sqltype(vs)
            col=ident(f)
            line=col+' '+t+('' if f in NULLABLE else ' NOT NULL')
            if t=='TEXT':
                line+=f' CHECK(length(trim({col}))>0)'
                if f in ENUM:
                    line+=' CHECK('+col+' IN ('+', '.join(lit(x) for x in sorted(set(vs)))+'))'
            definitions.append(line)
            if own and f not in self.owners:self.owners[f]=name
        constraints=['PRIMARY KEY ('+', '.join(map(ident,pk))+')']
        constraints+=['UNIQUE ('+', '.join(map(ident,terms(u)))+')' for u in unique]
        for src,dst in (refs or {}).items():
            dest,field=dst.split('.')
            constraints.append('FOREIGN KEY ('+', '.join(map(ident,terms(src)))+') REFERENCES '+ident(dest)+' ('+', '.join(map(ident,terms(field)))+')')
            self.linkmap.append(dict(child=name,field=src,parent=dest,parent_key=field))
        constraints+=['CHECK ('+cond+')' for cond in checks]
        self.execute('CREATE TABLE '+ident(name)+' (\n  '+',\n  '.join(definitions+constraints)+'\n) STRICT')
        self.db.executemany('INSERT INTO '+ident(name)+' VALUES ('+', '.join('?'*len(keys))+')',
                            [tuple(r[k] for k in keys) for r in rows])
        self.tables[name]=rows
        self.keyfields[name]=pk
    def view(self,name,query):
        self.execute('CREATE VIEW '+ident(name)+' AS\n'+query)
        rows=[dict(r) for r in self.db.execute('SELECT * FROM '+ident(name))]
        self.tables[name]=rows
        return rows
