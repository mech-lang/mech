from pathlib import Path
import sys
p=Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs")
base=p/"row_recurrence.rs"
text=base.read_text()
old='use cranelift_frontend::FunctionBuilder;'
assert text.count(old)==1
text=text.replace(old,old+'\n\n#[path = "packed_score_row.rs"]\nmod packed_score_row;')
old="""        b.ins()
            .jump(body, &[ordinal.into(), diagonal.into(), left.into()]);

        b.switch_to_block(body);"""
new="""        if self.uses_packed_scores() {
            self.emit_packed_scores(
                b, [ordinal, diagonal, left], previous_scores, current_scores,
                direction_base, columns.data, row_byte, body, resume,
            );
        } else {
            b.ins().jump(body, &[ordinal.into(), diagonal.into(), left.into()]);
        }

        b.switch_to_block(body);"""
assert text.count(old)==1
base.write_text(text.replace(old,new))
(p/"packed_score_row.rs").write_text(Path(sys.argv[1]).read_text())
