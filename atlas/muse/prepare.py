"""Build the private, provider-neutral shot list. No upload or API calls."""
import json,csv
from pathlib import Path
here=Path(__file__).resolve().parent
root=here.parent
table=list(csv.DictReader((root/'features.csv').open(encoding='utf-8-sig')))
screens=json.loads((root/'reader/catalog.js').read_text().strip()[12:-1])['frames']
camera=[
 'Start low beside the animal. Frame its resting silhouette against a nearby leaf or other familiar measure. Move laterally enough to see how the outline clears the ground.',
 'Begin with the silhouette at rest. Ease around the working side at hand height. Hold on the grip, fastener or edge before showing it under load.',
 'Enter at eye height. Hold a view that shows both the safe way out and the obstacle. Move just far enough sideways to expose the working face of the puzzle.',
 'Show the caster or medium at rest. Frame a physical edge beside the effect. Hold the camera steady while the gesture changes the light.',
 'Establish a familiar object for scale. Track from a safe ledge to the point where the great body meets the landscape. Keep the horizon steady through the movement.',
 'Begin on the object valued by the dragon. Shift to show its position relative to a claw, a hiding place or a familiar human object. Let one glint travel across its edge.',
 'Walk up at human eye height, pause at the threshold, then look back at a landmark that will still be visible on the return. Preserve the distance to the exit.',
 'Place the subject in clean light. Move slowly from a three-quarter view to the working side. Hold on the contact surface before and after the action.'
]
light=[
 'Wet fern green, lilac haze between the trunks, narrow prismatic light across rosewood.',
 'Rain on hammered brass. Cool grey skylight, warm pinpoints from the stalls and one hard ripple on tin.',
 'Chalk-blue tile, a high milky window and amber desks below a wavering waterline.',
 'Pale yellow pears, fog-soft leaves, worn red ribbons and a low bronze reflection.',
 'Indigo wool, velvet seats and the dull silver of salt beyond the glass. A warm lamp swings.',
 'Cream paper against ink blue. Hold detail in the fibres where the reflection of the mica lamp folds.',
 'Blue shadow beneath snow, wet red brick and a single warm rectangle at the window.',
 'Apricot dawn and green glass. Let the last small coloured reflection lift slowly off the bench.'
]
locks={}
def lock(keys,text):
    for k in keys.split():locks[k]=text
lock('211 411 412 413 811 884 885','Use the game mesh for the lens. Keep the 26 cm disc, 32 cm outer bezel and two side pins on the fork. Only the final optical state becomes clear.')
lock('125 225 325 425 823 824','Use one dented tin mug. Proposed common size is 9 cm across the rim and 12 cm tall. Keep the handle, lid seat, groove and side seam on the same axes.')
lock('215 283 284','Two 44 cm steel leaves lock into one 88 cm blade. Match the brass centre pivot and the worn mortise in the oak. Check the folded length against the door.')
lock('253 355 455 462 654 854 855 862','Keep one torn corner, two diagonal scores and the punched opening. The issued ticket is 14 cm. Reserve expansion to a 2.8 m skiff for the folding shot. Set the HOME lettering by hand after review.')
lock('361','Treat the 23 cm six-panel study as a folding maquette. For the hero piece compare 855 and 862 with a 14 cm ticket before expanding to a 2.8 m skiff.')
lock('165 265 365 465 664 865 874 875','Proposed common lamp dimensions are 14 cm for the mica chamber and 28 cm overall. Preserve the upright copper bail, two feet and quarter-turn seat. Verify the pickup against the separate hull.')
lock('112','The shell lip must fit beneath the weighted fern. Preserve the winding direction and both eye stems. The impossible landing appears only inside the spiral.')
lock('614','Keep two turns and the original cut edge. The spiral must register with the shell at 112. Check the silhouette before adding tiny doors.')
lock('634','Exactly four holes. Cross the linen through two, leave the other two clear and align the openings over the chalk letter. Preserve the rim scratch.')
lock('364','Two communicating tanks, visible graduation marks and one fish pointer. Test balance, failure and recovery at the same camera height.')
lock('854','A fixed metal punch plate with a sight window. The empty red seat must read through the opening. Preserve the torn corner and folds of the ticket when the press closes.')
lock('531 532 535','Keep the twelve lit classroom panes on a single broad flank. The extra desk appears through the overlap. Do not add a permanent thirteenth window.')
lock('673','Keep the handle clear of the dragon’s wrists. Let the floorboard deflect under an empty place while the nearest chair casts a fixed shadow.')
lock('214 281','Keep Venn’s hem rings, coat split and height. At dawn bleach the shoulders and release only one ring into her fingers.')
plates=[]
for row in table:
    key=row['key'];b,c,n=map(int,key)
    frame=screens[(b-1)*51+int(row['page'])-1]
    assert row['name']==frame['title']
    context=next(node['k'] for node in frame['nodes'] if node['t']=='i' and not node['k'].startswith('S'))
    angle=locks.get(key,'Hold outline, surface markings and attachment points across views. Check the moving part against the resting pose before adding the impossible detail.')
    subject=row['name']+'. '+row['model']
    move={
        '112':'Set the camera just below the frond. Hold on the snail in profile, then ease underneath to show how its foot grips the leaf as it bends.',
        '614':'At table height, rotate the shaving through one quarter turn under a single raking light. Keep the open end visible.',
        '634':'Start directly above the shell disc on a dark slate. Tilt the disc enough to show the thickness of the rim and return it flush against the slate.',
        '654':'Observe the star face on against the train window. Move one point into shadow while the lamp sways. Preserve its perforations.',
        '364':'Start at the waterline. Hold the wheel, pointer, bolt and two tanks in view during the entire cycle.',
        '854':'Sight through the die to the vacant seat, then move a handspan sideways to reveal the thickness of the press plate.',
        '862':'Stay just above the scored surface. Track the torn corner through the fold. Finish beside the bow at the waterline.'
    }.get(key,camera[b-1])
    one='Anemoia. '+subject+' '+move+' Soft neutral illumination. Stable focal length. Leave the full outline visible at rest. No added lettering, floating interface or cuts. '+angle
    two='Anemoia. '+row['stage']+'. '+row['name']+'. '+light[c-1]+' One uninterrupted first-person view. Establish the normal weight and movement first. '+row['reveal']+' Let the rest of the scene continue obeying gravity. Hold the final view in silence. No text or overlays. The feeling is a private memory. '+row['memory']
    context='reader/img/'+context+'.jpg'
    assert all((root/f).exists() for f in (row['art'],context))
    plates.append({'key':key,'name':row['name'],'volume':row['volume'],'stage':row['stage'],'frame':frame['id'],'study':row['art'],'context':context,'keep':angle,'pose':one,'reveal':two,'play':row['play'],'status':'Reference only','take':'AN-'+key+'-v01'})
assert len(plates)==320
for k in ('key','name','study','pose','reveal','take'):assert len({r[k] for r in plates})==320
with (here/'shots.csv').open('w',encoding='utf-8-sig',newline='') as f:
    writer=csv.DictWriter(f,fieldnames=plates[0].keys());writer.writeheader();writer.writerows(plates)
(here/'shots.js').write_text('const shots='+json.dumps(plates,ensure_ascii=False)+';\n')
print('320 subjects, 640 prompts,',len(locks),'specific continuity notes and all reference pairs resolved')
