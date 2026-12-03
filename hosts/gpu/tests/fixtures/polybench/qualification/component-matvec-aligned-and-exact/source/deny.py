"""Exercise checked replay when the first or second aligned result is denied."""
import shutil
from common import *

unit = '''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static REMAINING: AtomicUsize = AtomicUsize::new(0);

struct DenyAligned;
unsafe impl GlobalAlloc for DenyAligned {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.align() == 16 && (layout.size() == 304 || layout.size() == 336)
            && REMAINING.load(Relaxed) != 0 && REMAINING.fetch_sub(1, Relaxed) == 1
        {
            return std::ptr::null_mut();
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: DenyAligned = DenyAligned;
'''

host = (HERE/'inputs-host.rs').read_text()
host = host.replace('fn main() {',unit+'\nfn main() {')
host = host.replace('        let status = unsafe {','''
        let denial = match label {
            "first" => 1,
            "second" => 2,
            _ => 0,
        };
        REMAINING.store(denial, Relaxed);
        let status = unsafe {''')
host = host.replace('        assert_eq!(before, loans);','''
        assert_eq!(REMAINING.load(Relaxed), 0);
        assert_eq!(before, loans);
        assert_eq!(status.status, 0);
        assert_eq!(heap.counters.live_payload_bytes, (output[1] + output[7]) * 8);
''')
receipt = {}
for name in ('bicg','mvt'):
    for form in ('original','decoded'):
        src = HERE/'edge-B'/name/form
        out = HERE/'allocation-denial'/name/form
        out.mkdir(parents=True)
        for item in ('entry.o','layout.rs'):
            shutil.copyfile(src/item,out/item)
        shutil.copytree(src/'compact_runtime',out/'compact_runtime')
        (out/'main.rs').write_text(host)
        subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort',
                        '-C','link-arg=entry.o','main.rs','-o','worker'],cwd=out,check=True)
        case, = [p.split(' ',1)[1] for p in (src/'system.stdin').read_text().splitlines()
                 if p.startswith('exact-six-column-tail ')]
        labels = ['first','second','retry']
        input_text = ''.join(label+' '+case+'\n' for label in labels)
        (out/'call.stdin').write_text(input_text)
        result = subprocess.run([out/'worker'],input=input_text,text=True,cwd=out,
                                capture_output=True)
        (out/'call.stdout').write_text(result.stdout)
        (out/'call.stderr').write_text(result.stderr)
        assert result.returncode==0 and not result.stderr,(name,form,result)
        values = {label:[] for label in labels}
        counts = {}
        for line in result.stdout.splitlines():
            tag,label,*items = line.split()
            if tag == 'storage':
                counts[label] = list(map(int,items))
            else:
                values[label].append((tag,items))
        assert values['first'] == values['second'] == values['retry']
        assert counts['retry'][0:3] == [2,640,0] and counts['retry'][3]==640
        assert counts['first'][0] < counts['second'][0]
        key = name+'/'+form
        receipt[key] = {'object_sha256':sha(out/'entry.o'),
                        'output_sha256':sha(out/'call.stdout'),'logical_counts':counts}
        print(key,counts,flush=True)
write(HERE/'allocation-denial.json',receipt)
