from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/ranges")
schedule = root / "schedule.rs"
origins = root / "schedule/origins.rs"

def edit(path, before, after):
    text = path.read_text()
    assert text.count(before) == 1, (path, before)
    path.write_text(text.replace(before, after))

edit(schedule, """        let origins = origins
            .filter(|_| grid.supports_adjacent_origins())
            .map(|count| origins::Memo::reserve(b, count));""", """        let origins = origins
            .filter(|_| grid.supports_adjacent_origins())
            .map(|count| {
                // The origin proof gives every fixed read the same one-based
                // index. Intersect its stable descriptor bounds once.
                let fixed_bound = reads
                    .iter()
                    .filter(|read| read.fixed().is_some())
                    .map(|read| streams[&read.source.get()].1)
                    .reduce(|a, c| b.ins().umin(a, c))
                    .expect("paired fixed reads");
                origins::Memo::reserve(b, count, fixed_bound)
            });""")
edit(schedule, """        let fixed = fold
            .reads
            .iter()
            .map(|read| {
                let index = read.fixed()?.emit(b, words, fold);
                let (data, length) = cache.streams[&read.source.get()];
                let at = b.ins().iadd_imm(index, -1);
                let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                require(b, valid, ordinary);
                Some(cell_pointer(b, data, index))
            })
            .collect::<Vec<_>>();""", """        let origins = cache.origins.as_ref().map(|memo| {
            let pair = paired::OriginPair::prove(fold).expect("proved adjacent origins");
            let origin = words.read(b, fold.captures[&pair.origin.get()]);
            memo.check_origin(b, origin, ordinary);
            (memo, pair, origin)
        });
        let fixed = fold
            .reads
            .iter()
            .map(|read| {
                let fixed = read.fixed()?;
                let (data, length) = cache.streams[&read.source.get()];
                let index = if let Some((_, _, origin)) = &origins {
                    *origin
                } else {
                    let index = fixed.emit(b, words, fold);
                    let at = b.ins().iadd_imm(index, -1);
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                    require(b, valid, ordinary);
                    index
                };
                Some(cell_pointer(b, data, index))
            })
            .collect::<Vec<_>>();""")
edit(schedule, """        let paired = cache.origins.as_ref().map(|memo| {
            let pair = paired::OriginPair::prove(fold).expect("proved adjacent origins");
            let single = b.create_block();""", """        let paired = origins.map(|(memo, pair, origin)| {
            let single = b.create_block();""")
edit(schedule, """                b, grid, cache, fold, &pair, words, records, &seed, &pointers, single, finish,""", """                b, grid, cache, fold, &pair, origin, records, &seed, &pointers, single, finish,""")

edit(origins, """    accumulators: usize,
}

impl Memo {
    pub(super) fn reserve(b: &mut FunctionBuilder<'_>, accumulators: usize) -> Self {""", """    accumulators: usize,
    fixed_bound: Value,
}

impl Memo {
    pub(super) fn reserve(
        b: &mut FunctionBuilder<'_>,
        accumulators: usize,
        fixed_bound: Value,
    ) -> Self {""")
edit(origins, """        let memo = Self { slot, accumulators };""", """        let memo = Self {
            slot,
            accumulators,
            fixed_bound,
        };""")
edit(origins, """    pub(super) fn invalidate(&self, b: &mut FunctionBuilder<'_>) {""", """    pub(super) fn check_origin(&self, b: &mut FunctionBuilder<'_>, origin: Value, ordinary: Block) {
        // Zero underflows the one-based index and fails this unsigned test,
        // including when the memo's zero sentinel is present.
        let at = b.ins().iadd_imm(origin, -1);
        let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, self.fixed_bound);
        require(b, valid, ordinary);
    }

    pub(super) fn invalidate(&self, b: &mut FunctionBuilder<'_>) {""")
edit(origins, """        words: &Words,""", """        origin: Value,""")
edit(origins, """        let origin = words.read(b, fold.captures[&pair.origin.get()]);
""", "")
