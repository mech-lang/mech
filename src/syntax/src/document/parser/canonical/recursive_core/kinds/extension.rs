//! Discriminator for extended kirbies. The enclosing annotation rule owns
//! the left and right delimiter. Keep the nested spelling lossless (including
//! spaces around unit operators) until kind arguments can be resolved.
use super::Parser;
use alloc::vec::Vec;

#[derive(Default)]
pub(super) struct Probe {
    offset: u32,
    delimiters: Vec<u8>,
    extended: bool,
    axis_depth: usize,
    axes_left: u8,
}
pub(super) enum Decision {
    Ordinary,
    Extended(u32),
    NeedInput,
    More,
}

impl Probe {
    pub fn advance(&mut self, parser: &Parser<'_>, final_input: bool) -> Decision {
        let c = parser.cursor();
        let at = self.offset;
        let Some(mut b) = c.byte_at(at) else {
            return if final_input {
                Decision::Ordinary
            } else {
                Decision::NeedInput
            };
        };
        if !final_input && matches!(b, b'*' | b'/' | b'|' | b'_') && c.byte_at(at + 1).is_none() {
            return Decision::NeedInput;
        }
        let prev = if at == 0 {
            0
        } else {
            c.byte_at(at - 1).unwrap_or_default()
        };
        let mut width = 1;
        if b == 0xe2 && c.byte_at(at + 1) == Some(0x9f) {
            match c.byte_at(at + 2) {
                Some(0xa8) => {
                    b = b'<';
                    width = 3;
                }
                Some(0xa9) => {
                    b = b'>';
                    width = 3;
                }
                _ => (),
            }
        }
        if at == 0 && matches!(b, b'+' | b'=' | b'-' | b' ' | b'\n' | b'\t') {
            return Decision::Ordinary;
        }
        match b {
            b'>' if prev == b'=' => self.extended |= c.byte_at(0) != Some(b'('),
            b'>' if self.delimiters.is_empty() => {
                return if self.extended {
                    Decision::Extended(at)
                } else {
                    Decision::Ordinary
                };
            }
            b'(' | b'[' | b'{' | b'<' => {
                if b == b'(' && (prev.is_ascii_alphanumeric() || prev == b'-')
                    || b == b'<' && self.delimiters.last() == Some(&b')')
                {
                    self.extended = true;
                }
                if self.delimiters.len() as u32
                    >= parser
                        .state
                        .config
                        .limits
                        .max_nesting
                        .saturating_sub(parser.nesting())
                {
                    return Decision::Ordinary;
                }
                self.delimiters.push(match b {
                    b'(' => b')',
                    b'[' => b']',
                    b'{' => b'}',
                    _ => b'>',
                });
            }
            b')' | b']' | b'}' | b'>' => {
                if self.delimiters.pop() != Some(b) {
                    return Decision::Ordinary;
                }
                if self.delimiters.len() < self.axis_depth {
                    self.axes_left = 0;
                }
            }
            b':' if prev == b']' => {
                self.axis_depth = self.delimiters.len();
                self.axes_left = 2;
            }
            // In a tuple the first comma separates matrix axes. After
            // the second, a name starts a sibling kind, not a size witness.
            b',' if self.delimiters.len() == self.axis_depth
                && self.delimiters.last() == Some(&b')') =>
            {
                self.axes_left = self.axes_left.saturating_sub(1);
            }
            // Keep ordinary table kinds and nested dynamic wildcards in
            // the structural grammar. Only the padded table form and a
            // binder, axis wildcard or product require the extended parser.
            b'|' if matches!(prev, b' ' | b'\t')
                || matches!(c.byte_at(at + 1), Some(b' ' | b'\t')) =>
            {
                self.extended = true
            }
            // Empty kinds and digit separators belong to the structural
            // grammar. Only a separator after a unit starts a quantity.
            b'_' if at == 0
                || matches!(
                    prev,
                    b':' | b',' | b' ' | b'\t' | b'[' | b'{' | b'(' | b'<' | b'_'
                )
                || prev.is_ascii_digit()
                    && c.byte_at(at + 1).is_some_and(|n| n.is_ascii_digit()) =>
            {
                ()
            }
            b'@' | b'!' | b'_' | b'^' | b'+' => self.extended = true,
            b'*' if self.axes_left != 0
                || !matches!(
                    c.byte_at(at + 1),
                    Some(b'>' | b'?' | b',' | b')' | b']' | b'}' | b':' | 0xe2)
                ) =>
            {
                self.extended = true
            }
            b'/' if prev == b' ' || c.byte_at(at + 1) == Some(b' ') => self.extended = true,
            b'\n' if self.delimiters.is_empty() => return Decision::Ordinary,
            // A dependent axis starts with a name. Letters inside 2u8
            // and 1<count> are part of an ordinary typed integer extent.
            b if b.is_ascii_alphabetic()
                && self.axes_left != 0
                && matches!(prev, b':' | b',' | b' ' | b'\t') =>
            {
                self.extended = true
            }
            _ => (),
        }
        self.offset += width;
        Decision::More
    }
}
