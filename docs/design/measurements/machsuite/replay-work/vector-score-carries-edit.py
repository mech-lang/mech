"""Keep both score recurrences in vector registers through the complete-group loop."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/packed_score_row.rs")
code = path.read_text()

def replace(before, after):
    global code
    assert code.count(before) == 1, before
    code = code.replace(before, after)

replace(
    """        let compute = b.create_block();
        let finish = b.create_block();""",
    """        let compute = b.create_block();
        let replay = b.create_block();
        let finish = b.create_block();""",
)
replace(
    """        let prior_diagonal = b.append_block_param(packed, types::I32);
        let prior_left = b.append_block_param(packed, types::I32);""",
    """        // The last lane of each carried vector supplies the next group.
        let prior_diagonal = b.append_block_param(packed, types::I32X4);
        let prior_left = b.append_block_param(packed, types::I32X4);""",
)
replace(
    """        let left_narrow = b.ins().ireduce(types::I32, left);""",
    """        let left_narrow = b.ins().ireduce(types::I32, left);
        let diagonal_seed = b.ins().splat(types::I32X4, diagonal_narrow);
        let left_seed = b.ins().splat(types::I32X4, left_narrow);""",
)
replace("diagonal_narrow.into(), left_narrow.into()", "diagonal_seed.into(), left_seed.into()")
replace(
    """        let wide_d = b.ins().sextend(types::I64, prior_diagonal);
        let wide_l = b.ins().sextend(types::I64, prior_left);
        b.ins().brif(
            failed,
            scalar,
            &[at.into(), wide_d.into(), wide_l.into()],
            compute,
            &[],
        );""",
    """        b.ins().brif(failed, replay, &[], compute, &[]);
        b.switch_to_block(replay);
        b.seal_block(replay);
        let diagonal = b.ins().extractlane(prior_diagonal, (LANES - 1) as u8);
        let left = b.ins().extractlane(prior_left, (LANES - 1) as u8);
        let diagonal = b.ins().sextend(types::I64, diagonal);
        let left = b.ins().sextend(types::I64, left);
        b.ins().jump(scalar, &[at.into(), diagonal.into(), left.into()]);""",
)
replace(
    """        let diagonal = b.ins().splat(types::I32X4, prior_diagonal);
        let diagonal = prepend(b, diagonal, up, 1);""",
    """        let diagonal = prepend(b, prior_diagonal, up, 1);""",
)
replace(
    """        let left = b.ins().splat(types::I32X4, prior_left);""",
    """        let carried_left = b.ins().extractlane(prior_left, (LANES - 1) as u8);
        let left = b.ins().splat(types::I32X4, carried_left);""",
)
replace(
    """        let nd = b.ins().extractlane(up, (LANES - 1) as u8);
        let nl = b.ins().extractlane(scores, (LANES - 1) as u8);
        let full = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, limit);
        b.ins().brif(
            full,
            packed,
            &[next.into(), nd.into(), nl.into()],
            finish,
            &[],
        );""",
    """        let full = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, limit);
        b.ins().brif(
            full,
            packed,
            &[next.into(), up.into(), scores.into()],
            finish,
            &[],
        );""",
)
replace(
    """        let nd = b.ins().sextend(types::I64, nd);
        let nl = b.ins().sextend(types::I64, nl);""",
    """        let nd = b.ins().extractlane(up, (LANES - 1) as u8);
        let nl = b.ins().extractlane(scores, (LANES - 1) as u8);
        let nd = b.ins().sextend(types::I64, nd);
        let nl = b.ins().sextend(types::I64, nl);""",
)
path.write_text(code)
