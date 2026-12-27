"""Confirm delivery integrity and test the index, captions and video on both exports."""
from pathlib import Path
import json, os,sys,hashlib,subprocess as sp
from pypdf import PdfReader
D=Path(__file__).resolve().parent.parent
os.chdir(D)
receipt=json.loads(Path('delivery/receipt.json').read_text())
def run(*cmd):return sp.check_output(cmd)
result=[]
streams=[]
for item in receipt['files']:
    f=Path(item['file'])
    assert item['owner_only'] and f.stat().st_size==item['size'],f
    assert hashlib.sha256(f.read_bytes()).hexdigest()==item['sha256'],f
    if f.suffix=='.mp4':
        mv=json.loads(run('ffprobe','-v','error','-show_streams','-show_format','-of','json',str(f)))
        v,a,s=mv['streams']
        assert (v['codec_name'],v['color_space'],int(v['nb_frames']),v['r_frame_rate'],v['width'],v['height'])==('h264','bt709',720,'24/1',1080,1920)
        assert (a['codec_name'],a['sample_rate'],a['channels'],s['codec_name'])==('aac','48000',2,'mov_text')
        assert all(float(x['duration'])==30. for x in (v,a,s,mv['format']))
        run('ffmpeg','-xerror','-v','error','-i',str(f),'-f','null','-')
        words=run('ffmpeg','-v','error','-i',str(f),'-map','0:s:0','-f','srt','-').decode('utf-8')
        assert words.strip()==Path('Anemoia-Porchlight.en.srt').read_text().strip()
        streams.append(hashlib.sha256(run('ffmpeg','-v','error','-i',str(f),'-map','0:a:0','-c:a','copy','-f','adts','-')).hexdigest())
        result.append([f.name,720,30,v['color_space'],'48 kHz stereo','10 captions','verified'])
    else:
        reader=PdfReader(f)
        ids={p.indirect_reference.idnum:i+1 for i,p in enumerate(reader.pages)}
        assert len(ids)==14
        count=0; reachable={1};graph={};external=[]
        for i,p in enumerate(reader.pages,1):
            graph[i]=[]
            for ref in p['/Annots']:
                n=ref.get_object()
                if n.get('/Dest') is not None:
                    to=ids[n['/Dest'][0].idnum]
                    assert to!=i
                    graph[i].append(to)
                else:
                    url=n['/A']['/URI'];external.append(url)
                    assert url==receipt['files'][0]['drive_url'] or url.startswith('https://www.figma.com/design/')
                x,y,z,w=n['/Rect'];assert 0<=x<z<=1008 and 0<=y<w<=630
                count+=1
        for _ in range(15):
            for i in reachable.copy(): reachable.update(graph[i])
        assert count==68 and len(reachable)==14 and all(i in graph[2] for i in range(3,9))
        result.append([f.name,len(ids),count,'links',len(external),'external','verified'])
assert len(set(streams))==1 and len(streams)==2
sources=json.loads(Path('edit/sources.json').read_text())
cost=sum(g['estimated_credits'] for g in sources['generations'])
assert round(cost)==receipt['elevenlabs']['total']
print(json.dumps(result,indent=1))
print('One matched stereo stream',streams[0])
Path('delivery/checks.json').write_text(json.dumps({'results':result,'audio_hash':streams[0],'credits_reported':round(cost)},indent=2)+'\n')
