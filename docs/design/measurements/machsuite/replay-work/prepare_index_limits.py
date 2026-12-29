from pathlib import Path
s=Path('verify_overlapping_paired.py').read_text().replace("'-memo-paired'","'-index-limits'")
s=s.replace("for kind in 0..128","for kind in 0..396")
s=s[:s.index('        match kind % 32')] + '''        // All cursor addresses are far below even the shortest fixed stream.
        // Cross each final valid position by one, then test the invalid
        // sentinels on empty and reached ranges, including after memo hits.
        let which=kind%3;
        let n=(260+(kind/3)%11) as u64;
        let position=[0usize, 2, 9][(kind/33)%3];
        let mode=kind/99;
        points[position] = match mode {
            0 => n,
            1 => n+1,
            2 => 0,
            _ => u64::MAX,
        };
        if position==9 { lengths.fill(0); }
''' +s[s.index('        let mut input = [0; INPUT_WORDS];'):]
s=s.replace('        let expected: Option<Vec<_>> = (0..12).map(|i| reference(', '''        let slot = [PORT_XS, PORT_YS, PORT_ZS][which];
        input[slot+1]=n;
        input[slot+3]=n;
        let expected: Option<Vec<_>> = (0..12).map(|i| if position!=9 && (points[i]==0 || points[i]>n) { None } else { reference(''').replace('        )).collect();','        ) }).collect();')
s=s.replace("==128","==396")
s+="""
for form in verified:
    result=(out/form/'B/outcomes.txt').read_text().splitlines()
    assert len([x for x in result if x.split()[1]=='0'])==198
    assert all(int(x.split()[2])>0 for x in result if x.split()[1]!='0')
"""
Path('verify_index_limits.py').write_text(s)
