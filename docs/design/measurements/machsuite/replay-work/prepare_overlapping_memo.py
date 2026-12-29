from pathlib import Path
for kind in ('paired','packed'):
 s=Path('verify_consecutive_'+kind+'.py').read_text()
 s=s.replace('in 0..96','in 0..128').replace('match kind % 24','match kind % 32').replace('match kind / 24','match kind / 32').replace("['cases']==96","['cases']==128")
 mark='            _ => {}\n        }\n        match kind / 32'
 assert s.count(mark)==1
 s=s.replace(mark,'''            24 => {lengths[0]=3;seeds[1]=(-0.0f64).to_bits();},
            25 => {lengths[0]=3;seeds[2]=2.0f64.to_bits();},
            26 => {lengths[0]=3;keys[2][2]=1;},
            27 => {lengths[0]=7;points[0..8].copy_from_slice(&[1,2,3,4,5,6,7,8]);},
            28 => {lengths[26]=10;points[0..4].copy_from_slice(&[268,269,270,1]);},
            29 => {lengths[0]=3;points.swap(1,2);},
            30 => {lengths[0]=3;points[2]=0;},
            31 => {lengths[26]=10;points[0..4].copy_from_slice(&[268,269,270,271]);},
'''+mark)
 if kind=='packed':
  s=s.replace('lengths[26]=10;points[0..4].copy_from_slice(&[268,269,270,1])','lengths[35]=10;points[0..4].copy_from_slice(&[358,359,360,1])').replace('lengths[26]=10;points[0..4].copy_from_slice(&[268,269,270,271])','lengths[35]=10;points[0..4].copy_from_slice(&[358,359,360,361])')
 Path('verify_overlapping_'+kind+'.py').write_text(s)
Path('check_overlapping_memo.py').write_text(Path('check_consecutive_memo.py').read_text().replace('verify_consecutive_','verify_overlapping_').replace('==96','==128'))
