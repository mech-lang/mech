from pathlib import Path
from subprocess import run
import sys
s="common-index"
base=sys.argv[1]
parent=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/ranges/schedule.rs')
source=parent.read_text()
assert source==Path(base+'-schedule.rs').read_text()
Path("before-"+s+"-schedule.rs").write_text(source)
def patch(old,new):
    global source
    assert source.count(old)==1,old
    source=source.replace(old,new)
patch("impl Plan {",'''// The schedule bound is the minimum length of precisely the cursor
// streams. The one-based fixed reads have exactly the same admission
// predicate only when they use one index and cover that same set.
fn shared_fixed_index(reads: impl IntoIterator<Item = (u32, Address)>) -> Option<Limit> {
    let mut streams = BTreeSet::new();
    let mut fixed = BTreeSet::new();
    let mut index = None;
    for (source, address) in reads {
        match address {
            Address::Cursor => { streams.insert(source); }
            Address::Fixed(at) => {
                if index.is_some_and(|old| old != at) {
                    return None;
                }
                fixed.insert(source);
                index = Some(at);
            }
            Address::Indirect => return None,
        }
    }
    index.filter(|_| fixed.len() > 1 && fixed == streams)
}

impl Plan {''')
patch('''        let valid = b.ins().band(starting, cache.valid);
        require(b, valid, ordinary);''','''        let mut valid = b.ins().band(starting, cache.valid);
        let common = shared_fixed_index(fold.reads.iter().map(|r| (r.source.get(), r.address)))
            .map(|limit| limit.emit(b, words, fold));
        if let Some(index) = common {
            let at = b.ins().iadd_imm(index, -1);
            let inside = b.ins().icmp(IntCC::UnsignedLessThan, at, cache.bound);
            valid = b.ins().band(valid, inside);
        }
        require(b, valid, ordinary);''')
patch('''                let index = read.fixed()?.emit(b, words, fold);
                let (data, length) = cache.streams[&read.source.get()];
                let at = b.ins().iadd_imm(index, -1);
                let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                require(b, valid, ordinary);''','''                let limit = read.fixed()?;
                let (data, length) = cache.streams[&read.source.get()];
                let index = common.unwrap_or_else(|| {
                    let index = limit.emit(b, words, fold);
                    let at = b.ins().iadd_imm(index, -1);
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                    require(b, valid, ordinary);
                    index
                });''')
source+='''
#[test]
fn fixed_index_requires_the_complete_cursor_set() {
    use Address::{Cursor, Fixed, Indirect};
    let at = Limit::Carried(1);
    let reads = [(7, Cursor), (5, Fixed(at)), (5, Cursor), (7, Fixed(at))];
    assert_eq!(shared_fixed_index(reads), Some(at));
    let more = |r| shared_fixed_index(reads.into_iter().chain([r]));
    assert_eq!(more((7, Fixed(at))), Some(at));
    assert_eq!(more((7, Fixed(Limit::Constant(1)))), None);
    assert_eq!(more((5, Fixed(Limit::Carried(0)))), None);
    assert_eq!(more((3, Fixed(at))), None);
    assert_eq!(more((3, Cursor)), None);
    assert_eq!(more((7, Indirect)), None);
    assert_eq!(shared_fixed_index([(5, Fixed(at)), (5, Cursor)]), None);
    assert_eq!(shared_fixed_index([]), None);
}
'''
p=Path(s+'-schedule.rs')
p.write_text(source)
run(['rustfmt','--edition','2024','--config','skip_children=true',p],check=True)
