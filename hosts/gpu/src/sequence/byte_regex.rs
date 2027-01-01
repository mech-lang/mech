//! Split literal byte replacements only where no match can cross the cut.
//! A conservative first/last/follow analysis includes every adjacent pair
//! inside any possible match, independent of greediness and alternation order.
//! When a pair is absent, the original regex can search either side separately.
//! Assertions and zero-width matches need context and use the sequential path.
use rayon::prelude::*;
use regex::bytes::Regex;
use regex_syntax::hir::{Class, Hir, HirKind};

#[derive(Clone, Copy, Default)]
struct Bytes([u64; 4]);

impl Bytes {
    fn add(&mut self, byte: u8) {
        self.0[usize::from(byte / 64)] |= 1 << (byte % 64);
    }
    fn has(self, byte: u8) -> bool {
        self.0[usize::from(byte / 64)] & (1 << (byte % 64)) != 0
    }
    fn include(&mut self, other: Self) {
        for (a, b) in self.0.iter_mut().zip(other.0) {
            *a |= b;
        }
    }
}

struct Ends {
    first: Bytes,
    last: Bytes,
    nullable: bool,
}

struct Follow(Vec<Bytes>);

impl Follow {
    fn join(&mut self, left: Bytes, right: Bytes) {
        for byte in 0..=u8::MAX {
            if left.has(byte) {
                self.0[usize::from(byte)].include(right);
            }
        }
    }

    fn visit(&mut self, hir: &Hir) -> Option<Ends> {
        let mut first = Bytes::default();
        let mut last = Bytes::default();
        match hir.kind() {
            HirKind::Empty => {}
            HirKind::Literal(literal) => {
                first.add(*literal.0.first()?);
                last.add(*literal.0.last()?);
                for pair in literal.0.windows(2) {
                    self.0[usize::from(pair[0])].add(pair[1]);
                }
            }
            HirKind::Class(Class::Bytes(class)) => {
                for range in class.ranges() {
                    for byte in range.start()..=range.end() {
                        first.add(byte);
                    }
                }
                last = first;
            }
            HirKind::Class(Class::Unicode(class)) => {
                // The parser can canonicalize pure ASCII alternations to a
                // Unicode class even in byte mode. Every member is one byte.
                for range in class.ranges() {
                    if !range.end().is_ascii() {
                        return None;
                    }
                    for byte in range.start() as u8..=range.end() as u8 {
                        first.add(byte);
                    }
                }
                last = first;
            }
            HirKind::Look(_) => return None,
            HirKind::Capture(group) => return self.visit(&group.sub),
            HirKind::Repetition(rep) => {
                let inner = self.visit(&rep.sub)?;
                if rep.max.is_none_or(|n| n >= 2) {
                    self.join(inner.last, inner.first);
                }
                first = inner.first;
                last = inner.last;
            }
            HirKind::Alternation(arms) => {
                for arm in arms {
                    let inner = self.visit(arm)?;
                    first.include(inner.first);
                    last.include(inner.last);
                }
            }
            HirKind::Concat(parts) => {
                let mut empty_prefix = true;
                for part in parts {
                    let next = self.visit(part)?;
                    self.join(last, next.first);
                    if empty_prefix {
                        first.include(next.first);
                    }
                    empty_prefix &= next.nullable;
                    if !next.nullable {
                        last = Bytes::default();
                    }
                    last.include(next.last);
                }
            }
        }
        Some(Ends {
            first,
            last,
            nullable: hir.properties().minimum_len()? == 0,
        })
    }

    fn compile(regex: &Regex) -> Option<Self> {
        // Bound additional planning work independently of the regex engine.
        if regex.as_str().len() > 4096 {
            return None;
        }
        let hir = regex_syntax::ParserBuilder::new()
            .utf8(false)
            .unicode(false)
            .build()
            .parse(regex.as_str())
            .ok()?;
        let mut plan = Self(vec![Bytes::default(); 256]);
        if plan.visit(&hir)?.nullable {
            return None;
        }
        Some(plan)
    }

    fn split<'a>(&self, input: &'a [u8], target: usize) -> Vec<&'a [u8]> {
        let mut parts = Vec::new();
        let mut start = 0;
        for offset in (target..input.len()).step_by(target) {
            // Only examine a short window. If it is dense, coalesce chunks.
            let end = input.len().min(offset + target.min(4096));
            if let Some(cut) =
                (offset..end).find(|&i| !self.0[usize::from(input[i - 1])].has(input[i]))
            {
                parts.push(&input[start..cut]);
                start = cut;
            }
        }
        parts.push(&input[start..]);
        parts
    }
}

fn append(regex: &Regex, input: &[u8], replacement: &[u8], out: &mut Vec<u8>) {
    let mut end = 0;
    for m in regex.find_iter(input) {
        out.extend_from_slice(&input[end..m.start()]);
        out.extend_from_slice(replacement);
        end = m.end();
    }
    out.extend_from_slice(&input[end..]);
}

pub(super) fn replace(
    regex: &Regex,
    input: &[u8],
    replacement: &[u8],
    output: &mut Vec<u8>,
    pool: Option<&rayon::ThreadPool>,
) -> Result<(), String> {
    if let Some(pool) = pool.filter(|p| p.current_num_threads() > 1 && input.len() >= 1 << 20)
        && let Some(plan) = Follow::compile(regex)
    {
        let target = input
            .len()
            .div_ceil(4 * pool.current_num_threads())
            .max(256 << 10);
        let parts = plan.split(input, target);
        if parts.len() > 1 {
            let buffers = pool.install(|| {
                parts
                    .par_iter()
                    .map_init(
                        || regex.clone(),
                        |matcher, chunk| {
                            let mut buffer = Vec::new();
                            buffer.try_reserve(chunk.len()).map_err(|e| e.to_string())?;
                            append(matcher, chunk, replacement, &mut buffer);
                            Ok::<_, String>(buffer)
                        },
                    )
                    .collect::<Result<Vec<_>, _>>()
            })?;
            let length = buffers
                .iter()
                .try_fold(0usize, |sum, b| sum.checked_add(b.len()))
                .ok_or("replacement output exceeds addressable storage")?;
            output.try_reserve(length).map_err(|e| e.to_string())?;
            for buffer in buffers {
                output.extend_from_slice(&buffer);
            }
            return Ok(());
        }
    }
    output.try_reserve(input.len()).map_err(|e| e.to_string())?;
    append(regex, input, replacement, output);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::bytes::{NoExpand, RegexBuilder};

    fn compile(pattern: &str) -> Regex {
        RegexBuilder::new(pattern).unicode(false).build().unwrap()
    }

    #[test]
    fn every_permitted_cut_preserves_leftmost_nonoverlapping_search() {
        let mut text = Vec::new();
        for i in 0..729usize {
            let mut n = i;
            for _ in 0..6 {
                text.push(b"ab|"[n % 3]);
                n /= 3;
            }
        }
        for pattern in [
            r"a",
            r"aab|a",
            r"ab|ba",
            r"(?:a?b)+",
            r"a(?:b|a?b)?a",
            r"[ab]{2,4}?",
            r"\|[^|]+\|",
            r"b[^a]*a|a",
            r"(ab|a)(b?)(a|b)",
            r"(ab)*a",
            r"[^b]a*[^a]",
        ] {
            let regex = compile(pattern);
            let plan = Follow::compile(&regex).unwrap_or_else(|| panic!("{pattern}"));
            for target in [1, 2, 3, 7, 17, 123] {
                let mut out = Vec::new();
                for chunk in plan.split(&text, target) {
                    append(&regex, chunk, b"$1", &mut out);
                }
                assert_eq!(
                    out,
                    regex.replace_all(&text, NoExpand(b"$1")).into_owned(),
                    "{pattern} at {target}"
                );
            }
        }
    }

    #[test]
    fn assertions_and_empty_matches_keep_context() {
        for pattern in [r"^a", r"x$", r"\ba", r"a*", r"(x|)", r"(?u:\w+)"] {
            assert!(Follow::compile(&compile(pattern)).is_none(), "{pattern}");
        }
    }

    #[test]
    fn parallel_replacement_keeps_binary_bytes_and_source_order() {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(3)
            .build()
            .unwrap();
        let input = b"a\xffab|text|X\n\x00\r\n".repeat(100_000);
        for pattern in [r"a\xFF|ab", r"\|[^|]*\|", r"(?m)^.", r"(?s:.+)", r"(X)?"] {
            let regex = compile(pattern);
            let mut out = Vec::new();
            replace(&regex, &input, b"$0\x00", &mut out, Some(&pool)).unwrap();
            assert_eq!(
                out,
                regex.replace_all(&input, NoExpand(b"$0\x00")).into_owned()
            );
        }
    }
}
