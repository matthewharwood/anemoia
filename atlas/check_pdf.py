"""Check generated PDFs against the reader, writing only proof/pdf.json. Requires PyMuPDF."""
from collections import Counter
from functools import lru_cache
from hashlib import sha256
from pathlib import Path
import json
import re
import pymupdf as pdf

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / 'reader/catalog.js'
FOLDER = ROOT.parent / 'output/pdf'
ART = ROOT / 'reader/img'
EPS = .03  # PDF points, allowance for coordinate rounding
frames = json.loads(SOURCE.read_text().strip().removeprefix('const atlas=').removesuffix(';'))['frames']
all_ids = [f'{i:02d}-{j:02d}' for i in range(1, 9) for j in range(1, 52)]
if [x['id'] for x in frames] != all_ids:
    raise ValueError('The reader must contain 408 pages in volume order.')
issues = Counter()
examples = []


def check(ok, where, what, detail=''):
    if ok:
        return
    issues[what] += 1
    if len(examples) < 16:
        examples.append([where, what, str(detail)[:120]])


def box(n):
    return pdf.Rect(n['x']*.6, n['y']*.6, (n['x']+n['w'])*.6, (n['y']+n['h'])*.6)


def match(a, b):
    return max(abs(x-y) for x, y in zip(a, b)) <= EPS


def clean(text):
    return ''.join(text.split())


@lru_cache(None)
def artwork(key):
    return sha256((ART / (key + '.jpg')).read_bytes()).digest()


def audit(volume):
    path = FOLDER / ('Anemoia.pdf' if volume == 0 else f'Anemoia-{volume:02d}.pdf')
    selected = [f for f in frames if not volume or f['b'] == volume]
    ids = {f['id']: i for i, f in enumerate(selected)}
    data = Counter()
    image_hashes = {}
    with pdf.open(path) as doc:
        data['pages'] = len(doc)
        check(len(doc) == len(selected), path.name, 'page count', len(doc))
        toc = doc.get_toc()
        data['bookmarks'] = len(toc)
        check(len(toc) == len(selected), path.name, 'outline length')
        for idx, (page, fr) in enumerate(zip(doc, selected)):
            where = f'{path.name} {idx+1}'
            check(match(page.rect, (0, 0, 864, 540)), where, 'paper size')
            safe = page.rect + (-EPS, -EPS, EPS, EPS)
            if idx < len(toc):
                check(toc[idx][2] == idx+1, where, 'bookmark destination', toc[idx])
                if fr['p'] != 1:
                    check(toc[idx][1] == fr['title'], where, 'bookmark title', toc[idx])
            nodes = fr['nodes']
            expected = clean(''.join(n['s'] for n in nodes if n['t']=='t'))
            actual = clean(page.get_text('text', clip=pdf.INFINITE_RECT()))
            data['textCharacters'] += len(actual)
            check(actual == expected and bool(actual), where, 'text mismatch', (len(actual), len(expected)))
            for span in page.get_texttrace():
                check(safe.contains(pdf.Rect(span['bbox'])), where, 'text bounds', span['bbox'])
            drawings = page.get_drawings(extended=True)
            clips = [d['scissor'] for d in drawings if d['type']=='clip']
            rects = [d['rect'] for d in drawings if d['type']=='f']
            expected_rects = [page.rect] + [box(n) for n in nodes if n['t']=='r']
            data['vectorRects'] += len(rects)
            check(len(rects)==len(expected_rects), where, 'vector count')
            for r, goal in zip(rects,expected_rects):
                check(match(r,goal) and safe.contains(r), where, 'vector bounds', r)
            # ReportLab draws named JPEG objects in content-stream order, with one clip apiece.
            names = re.findall(rb'/([^\s]+)\s+Do\b', page.read_contents())
            objects = {r[7]: r[0] for r in page.get_images()}
            images = page.get_image_info()
            expected_images = [n for n in nodes if n['t']=='i']
            data['images'] += len(images)
            check(len(names)==len(clips)==len(images)==len(expected_images)>0, where, 'image count')
            for name, clip, img, n in zip(names, clips, images, expected_images):
                xref = objects[name.decode()]
                if xref not in image_hashes:
                    image_hashes[xref] = sha256(doc.extract_image(xref)['image']).digest()
                check(image_hashes[xref]==artwork(n['k']),where,'image bytes',n['k'])
                check(match(clip,box(n)) and safe.contains(clip), where, 'image clip', clip)
                visible = pdf.Rect(img['bbox']) & clip
                check(visible.get_area() > 0 and safe.contains(visible), where, 'image bounds', visible)
            links = page.get_links()
            check(len(links)==len(fr['links']), where, 'link count')
            for l, goal in zip(links,fr['links']):
                dest = goal['to']
                check(match(l['from'],box(goal)) and safe.contains(l['from']),where,'link bounds',l['from'])
                if dest in ids:
                    data['internalLinks'] += 1
                    ok = l['kind']==pdf.LINK_GOTO and l['page']==ids[dest]
                else:
                    data['siblingLinks'] += 1
                    book, p = dest.split('-')
                    other = f'Anemoia-{book}.pdf'
                    ok = dest in all_ids and (FOLDER/other).exists() and (
                        (l['kind']==pdf.LINK_GOTOR and l.get('file')==other and l.get('page')==int(p)-1)
                        or (l.get('uri') == f'{other}#page={int(p)}'))
                check(ok, where, 'link destination', (dest, l))
    return {'file':path.name, 'sha256':sha256(path.read_bytes()).hexdigest(), **data}


def main():
    editions = [audit(i) for i in range(9)]
    result = {'passed':not issues, 'catalogSha256':sha256(SOURCE.read_bytes()).hexdigest(),
              'checks':'Page and outline order, resolved links and boxes, text ignoring spaces and line breaks, text bounds, clipped artwork and exact JPEG bytes, filled rectangles',
              'editions':editions,'issues':dict(issues),'examples':examples}
    (ROOT/'proof').mkdir(exist_ok=True)
    (ROOT/'proof/pdf.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(result,ensure_ascii=False))
    return int(bool(issues))


if __name__ == '__main__':
    raise SystemExit(main())
