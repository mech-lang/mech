"""Verify the diagonal overwrite evidence and optionally rerun each linked native worker."""
import argparse, hashlib, json, os, subprocess, tarfile, tempfile
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--replay', action='store_true', help='requires Apple Silicon macOS')
options = parser.parse_args()
base = Path(__file__).resolve().parent
sha = lambda b: hashlib.sha256(b).hexdigest()
def parse(data):
    rows = {}
    for line in data.decode().splitlines():
        kind, name, *v = line.split()
        row = rows.setdefault(name, {'out': [], 'work': {}})
        if kind == 'out':
            row[kind].append({'shape': list(map(int, v[:2])), 'bits': v[2:]})
        elif kind == 'work':
            row[kind][v[0]] = list(map(int, v[1:]))
        else:
            row[kind] = list(map(int, v))
    return rows

with tempfile.TemporaryDirectory() as temporary:
    root = Path(temporary)
    with tarfile.open(base/'raw.tar.gz') as archive:
        for entry in archive:
            path = Path(entry.name)
            assert entry.isfile() and not path.is_absolute() and '..' not in path.parts
            dest = root/path
            assert not dest.exists()
            dest.parent.mkdir(exist_ok=True, parents=True)
            dest.write_bytes(archive.extractfile(entry).read())
            if entry.mode & 0o111: dest.chmod(0o700)
    read = lambda p: json.loads(p.read_bytes())
    manifest = read(root/'MANIFEST.json')
    assert manifest == {str(p.relative_to(root)): sha(p.read_bytes()) for p in root.rglob('*') if p.is_file() and p.name != 'MANIFEST.json'}
    src = read(base/'source.json')
    assert all(manifest['compiler/'+name] == digest for name, digest in src['files'].items())
    previous = {}
    counts = {}
    object_hashes = {}
    executions = 0
    for arm, physical, variants in [
        ('previous', 'selected-baseline-work', 'validation-previous'),
        ('candidate', 'corrected-work', 'validation-candidate-corrected'),
    ]:
        report = read(root/physical/'report.json')
        assert report['compiler_sha256'] == src[arm+'_driver']
        counts[arm] = 0
        for case, initial in [('correlation', (46,56928,6944,17280)), ('covariance',(5,20160,0,13440))]:
            for form in ['original','decoded']:
                for mode in ['score','work']:
                    label = form+'-'+mode
                    meta = report['cases'][case][label]
                    folder = root/physical/case/label
                    assert sha((folder/'entry.o').read_bytes()) == meta['object_sha256'] == read(folder/'entry.metadata.json')['object_sha256']
                    assert sha((folder/'worker').read_bytes()) == meta['worker_sha256']
                    digest_key = (arm,case,mode)
                    assert object_hashes.setdefault(digest_key,meta['object_sha256']) == meta['object_sha256']
                    if case=='covariance': assert meta['object_sha256']==object_hashes['previous',case,mode]
                    expected = (11,29376,0,14560) if arm=='candidate' and case=='correlation' else initial
                    h=meta['heap_totals']
                    assert tuple(h[k] for k in ('payload_requests','requested_bytes','heap_copy_bytes','peak_payload_bytes')) == expected
                    assert h['live_payload_bytes']==6272 and meta['output_cells']==784
                    stdout=(folder/'run.stdout').read_bytes()
                    words=stdout.splitlines(keepends=True)[:-1]
                    assert sha(b''.join(words))==meta['liveouts_sha256']
                    assert previous.setdefault((case,'words'),words)==words
                    if mode=='work' and case=='correlation':
                        direct=meta['source_work']
                        if arm=='previous':
                            assert [(direct[k]['payload_requests'],direct[k]['requested_bytes']) for k in ['61','64','34']]==[(28,7168),(6,14112),(1,6272)]
                        else:
                            assert (direct['38']['phase_calls'],direct['38']['materialized_cells'])==(1,28)
                            assert all(k not in direct for k in ('61','64','34'))
                    if options.replay:
                        proc=subprocess.run([folder/'worker'],capture_output=True,check=True)
                        assert proc.stdout==stdout and proc.stderr==(folder/'run.stderr').read_bytes()
                        executions+=1
        report=read(root/variants/'report.json')
        for case_form, meta in report.items():
            case,form=case_form.split('/')
            folder=root/variants/case/form
            assert meta['driver']==src[arm+'_driver']
            assert sha((folder/'entry.o').read_bytes())==meta['object']
            assert sha((folder/'worker').read_bytes())==meta['worker']
            assert meta['object']==report[case+'/original']['object']
            for tag, group in meta['measurements'].items():
                buf=(folder/(tag+'.stdout')).read_bytes()
                records=parse(buf)
                assert len(records)==len(group['trials'])
                for name, row in records.items():
                    status, out, work = (row[k] for k in ('status','out','work'))
                    ref=group['trials'][name]
                    assert ref['status']==status and ref['result_sha']==sha(json.dumps(out,sort_keys=True).encode())
                    assert ref['requests']==sum(v[0] for v in work.values())
                    key=(case,form,tag,name)
                    if arm=='previous': previous[key]=row
                    else:
                        old=previous[key]
                        assert (status,out)==(old['status'],old['out'])
                        if group['args']: assert row==old
                        events={k:v[4] for k,v in work.items() if v[5]}
                        if tag=='ordinary':
                            if case=='sole-use' and (name.startswith('exact-') or name in ('nan-fill','signed-zero-fill','hold','while-retained','retry')):
                                assert len(events)==1 and list(events.values())==[min(out[0]['shape'])]
                            if case in ('escaped','borrowed','transposed-read'):assert not events
                            if case=='correlation' and name in ('fixture','retry'):assert events=={'38':28}
                        else:assert not events
                if tag=='retained-bounded':
                    assert records['hold']['status']==[0,0] and records['hold']['out']
                    assert all(records[k]['status'][0]!=0 and not records[k]['out'] for k in ('intervening-fail','while-retained'))
                    if case=='sole-use': assert records['retry']['status']==[0,0]
                counts[arm]+=len(records)
                if options.replay:
                    proc=subprocess.run([folder/'worker',*map(str,group['args'])],input=(folder/(tag+'.input')).read_bytes(),capture_output=True,check=True)
                    assert proc.stdout==buf and proc.stderr==(folder/(tag+'.stderr')).read_bytes()
                    executions+=1
    assert counts=={'previous':240,'candidate':240}
    q=read(base/'qualification.json')
    assert q['dynamic_native_calls']==counts
    print(f"{len(manifest)} archived files verified. Both source forms passed all 480 dynamic native cases, 16 fixture lane/form checks and exact site/owner assertions.")
    if options.replay:print(f"{executions} native worker invocations replayed with byte-identical stdout and stderr.")
