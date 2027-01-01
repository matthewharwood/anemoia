// All crops are viewing windows onto the one game portrait. The carousel
// photographs stay in the private reference directory, outside the asset build.
'use strict';
const plates = [
  ["The loose end","Fibre","A charcoal knit hood narrows to a knot. One pale tie breaks the dense rows just below the eyes.","Gather the upper sleeve into a heavy dark loop. Let a single leather tab interrupt the knit.","sleeve","1666x2049"],
  ["A single note","Light","A circle of objects surrounds a very narrow shaft of light. The ceiling and floor pick up its glow at different scales.","Give one brass clasp the sharpest glint. Keep the neighbouring rib chalky so the eye can find the join.","clasp","1200x1476"],
  ["Low against the horizon","Form","A reclining figure and striped seating almost disappear into the flat desert floor. The cliffs carry most of the vertical detail.","Keep the belt low and quiet. Let the copper tools rise through its edge as a single group.","tools","1290x1586"],
  ["The branching cage","Structure","A pale, forked outside layer crosses a soft, coarse knit. The openings change size as the foot bends.","Branch the pale binding into unequal cells over the oxide weave. Consolidate it at the narrow waist.","shell","548x674"],
  ["Two arcs","Structure","A fine slit separates two smooth upright shells above a pile of broken stone.","Leave a fine dark reveal between parallel ridges on the raised wrist. A shadow can separate materials without another colour.","brace","500x615"],
  ["A quiet rise","Light","A single softly lit mound swells out of the floor. The standing figures indicate scale.","Save one long curve from any extra trim. Let value change over its volume before adding seams.","edge","1290x1586"],
  ["Compressed cloth","Fibre","A weathered hood, ribbed shoulder patch and bent elbow catch light differently on the same tan silhouette.","Make the short sleeve feel compressed below its band. Reserve the longest loops for the hanging folds.","sleeve","1199x1474"],
  ["Resonance","Structure","Fine curved channels wrap a pale boot. Behind it the speaker cabinets break black rectangles into cones and grilles.","Fan shallow ribs out of the bracer. Let them die at its leather seam. Give the bell a smooth rim.","brace","1170x1439"],
  ["The porous shell","Light","Large suspended forms have finely pitted skins. At the openings the rough pale surface folds into deep shadow.","Use minute pits on the rigid frame, a darker bevel inside its openings and a warm edge where it catches light.","shell","666x819"],
  ["At the fold","Form","Pale roofs lift from the sand in peaks. Their dark undersides distinguish them from the dunes.","Pin the apron at the belt. Let the heavy drape collect into a few dark underfolds below the buckle.","apron","1285x1580"],
  ["Unequal apertures","Structure","The shoe studies change the size, spacing and direction of openings across each form. Some surfaces stay completely solid.","Group openings below one shoulder and near the opposite edge. The material between them must look strong enough to take a load.","shell","1080x1328"],
  ["Near black","Light","Gloved hands, a hood and boots separate through changes in sheen and edge light within a very dark outfit.","Separate waxed cord from dry leather by sheen. Show wear on the lip of the pouch where a hand would open it.","pouch","1200x1476"],
  ["Pinned in place","Structure","In a plan and two views, irregular boulders sit beneath a much thinner horizontal plane. Each support has a different footprint.","Place weight at the belt loops and buckle. Keep the span between them comparatively thin and uninterrupted.","tools","1912x2351"],
  ["Soft openings","Form","Unequal windows cut through a rounded wall. The shadow inside each opening follows its own depth.","Round the edge where the side panel meets the strap. Let the dark crossed cords show through the cut.","lace","688x847"],
  ["A second edge","Fibre","A short wrapped layer in a dusty mauve sits above longer, darker layers. The changing hems reveal how the outfit is assembled.","Use offsets between the leather tool case, linen apron and oxide skirt to show their order.","apron","1188x1461"],
  ["Cloth as a room","Fibre","One pale fabric appears loose overhead, pinned into little valleys along the wall and nearly flat on the floor.","Vary the gather with tension. Bunch the apron near its anchor points and let the grain flatten as it falls.","apron","1031x1268"],
  ["Continuous curve","Form","The plaster flows from wall to alcove to seat. A few coloured objects stand out against it.","Sweep one smooth band toward the centre fastener. Concentrate brighter colour in the recessed yarn and bell.","edge","735x904"],
  ["An irregular seam","Fibre","A long, irregular hide edge crosses the skirt. The dark seam changes width rather than forming a straight stripe.","Use a short line of visible repairs on one side only. Keep the rest of that panel free of marks.","repair","827x1018"],
  ["Silhouette test","Light","Dark heads interrupt a pale, almost featureless curve. The eye reads the outline long before the surface.","At dialogue size the horns, lifted claw and pale frame have to read first. Check detail at portrait size separately.","bell","1030x1266"],
  ["Shell over drape","Structure","A mottled, stiff collar rises above a dark volume of gathered cloth. A narrow strap falls free at one side.","Give the support a clean edge and the cloth beneath it a softer irregular grain. Put the strongest contrast where those two materials meet.","clasp","1200x1476"],
];
const regions = {
  sleeve: [17, 776, 294, 208, 'Gathered knit'],
  clasp: [373, 870, 473, 194, 'Focal point'],
  tools: [347, 1160, 517, 201, 'Working belt'],
  shell: [267, 772, 389, 248, 'Branching ribs'],
  brace: [806, 689, 250, 316, 'Carved bracer'],
  edge: [588, 733, 307, 313, 'Edge of the frame'],
  pouch: [183, 1173, 298, 290, 'Tool pouch'],
  apron: [317, 1248, 531, 218, 'Flax folds'],
  lace: [254, 947, 262, 268, 'Side lacing'],
  repair: [545, 1038, 206, 165, 'Hand repair'],
  bell: [135, 119, 340, 295, 'Horn and bell'],
};
const get = id => document.getElementById(id);
const tag = (type, text, css) => {
  const el = document.createElement(type);
  if (text) el.textContent = text;
  if (css) el.className = css;
  return el;
};
const two = n => String(n).padStart(2, '0');
const remote = n => 'https://www.instagram.com/p/Dhb2NBXgKBw/?img_index=' + n;
const file = n => '../../../reference/first-light/primitive-futurism/images/' + two(n) + '.jpg';
function detail(name) {
  const [x,y,w,h,title] = regions[name];
  const el = tag('div');
  el.setAttribute('role','img');
  el.setAttribute('aria-label', 'Sela · ' + title);
  el.style.setProperty('--ratio', w / h);
  Object.assign(el.style, {
    aspectRatio: w + '/' + h, backgroundColor: '#302a23',
    backgroundImage: 'url("' + get('master').getAttribute('src') + '")',
    backgroundSize: 100 * 1073 / w + '% auto',
    backgroundPosition: (100 * x / (1073 - w)) + '% ' + (100 * y / (1466 - h)) + '%',
    backgroundRepeat: 'no-repeat',
  });
  return el;
}
let showing = [];
const reader = get('reader');
function render(which) {
  const all = which === 'All';
  get('contact').replaceChildren();
  showing = [];
  for (const button of document.querySelectorAll('.filters button'))
    button.setAttribute('aria-pressed', button.textContent === which);
  plates.forEach(([name, group, observation, ,region], i) => {
    if (!all && group !== which) return;
    const number = i+1;
    showing.push(number);
    const tile = tag('button', null, 'plate');
    tile.setAttribute('aria-haspopup','dialog');
    const img = tag('img');
    img.alt = observation;
    img.onerror = () => {
      // A clean checkout always has the original costume and captions.
      // Label substitutes explicitly so no crop can be mistaken for a source.
      const fallback = tag('div',null,'tile');
      fallback.append(detail(region),tag('small','Sela study / source online ↗'));
      img.replaceWith(fallback);
    };
    img.src = file(number);
    const label = tag('b',two(number) + ' / ' + group);
    label.append(tag('span','↗'));
    tile.append(img,label,tag('em',name));
    tile.onclick = () => openPlate(number,showing);
    get('contact').append(tile);
  });
  get('count').textContent = two(showing.length) + ' plates';
}
let series = [], current;
function openPlate(number, choices) {
  series = choices;
  current = number;
  const [name,group,observation,design,crop,size] = plates[number-1];
  const img = get('ref');
  get('folio').textContent = two(number) + ' / ' + group + '   ·   ' + size.replace('x',' × ');
  get('plate-title').textContent = name;
  get('reading').textContent = observation;
  get('zoom').replaceChildren(detail(crop));
  // On a checkout without the private photograph, locate this exact crop
  // on the original costume. The right-hand close-up uses the same region.
  const [x,y,w,h] = regions[crop];
  Object.assign(get('region').style, {
    left: 100*x/1073 + '%', top: 100*y/1466 + '%',
    width: 100*w/1073 + '%', height: 100*h/1466 + '%',
  });
  get('translation').textContent = 'Sela / ' + regions[crop][4];
  get('design').textContent = design;
  get('index').textContent = two(series.indexOf(number)+1) + ' / ' + two(series.length);
  get('online').href = remote(number);
  get('full').href = file(number);
  get('full').setAttribute('aria-label','Open complete reference ' + number);
  img.alt = observation;
  img.hidden = false;
  get('absent').hidden = true;
  img.onerror = () => {
    img.hidden = true;
    get('absent').hidden = false;
    get('full').href = remote(number);
    get('full').setAttribute('aria-label','Open source slide ' + number + ' online');
  };
  img.src = file(number);
  if (!reader.open) reader.showModal();
  reader.scrollTop = 0;
}
const turn = amount => openPlate(series[(series.indexOf(current)+amount+series.length)%series.length],series);
get('next').onclick = () => turn(1);
get('prev').onclick = () => turn(-1);
get('close').onclick = () => reader.close();
reader.onkeydown = event => {
  if (event.key === 'ArrowLeft') turn(-1);
  if (event.key === 'ArrowRight') turn(1);
};
for (const which of ['All','Fibre','Structure','Form','Light']) {
  const item = tag('button',which);
  item.onclick = () => render(which);
  get('count').parentElement.append(item);
}
render('All');
const allSlides = showing;
for (const [num,zone] of [[4,'shell'],[7,'sleeve'],[16,'apron']]) {
  const item = tag('button',null,'detail');
  item.setAttribute('aria-haspopup','dialog');
  const windowFrame = detail(zone);
  const label = tag('b','Plate ' + two(num));
  label.append(tag('span','↗'));
  item.append(windowFrame,label,tag('em',regions[zone][4]));
  item.onclick = () => openPlate(num,allSlides);
  get('details').append(item);
}
