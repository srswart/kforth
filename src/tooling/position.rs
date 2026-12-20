/// Positions are zero-based. The character unit is negotiated by the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub character: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    #[default]
    Utf16,
    Utf32,
}

// Keep the empty line at EOF and count a CRLF pair as one indivisible break.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut next = Some(0);
    std::iter::from_fn(move || {
        let start = next.take()?;
        let rest = &text[start..];
        let Some(length) = rest.find(['\r', '\n']) else {
            return Some((start, rest));
        };
        let end = start + length;
        next = Some(
            end + if text[end..].starts_with("\r\n") {
                2
            } else {
                1
            },
        );
        Some((start, &text[start..end]))
    })
}

impl Encoding {
    fn units(self, c: char) -> usize {
        match self {
            Self::Utf8 => c.len_utf8(),
            Self::Utf16 => c.len_utf16(),
            Self::Utf32 => 1,
        }
    }

    /// Reject byte offsets inside a character or between CR and LF.
    pub fn position(self, text: &str, byte: usize) -> Option<Position> {
        let (line, (start, content)) = lines(text)
            .enumerate()
            .find(|(_, (start, s))| byte <= start + s.len())?;
        let prefix = content.get(..byte.checked_sub(start)?)?;
        Some(Position {
            line,
            character: prefix.chars().map(|c| self.units(c)).sum(),
        })
    }

    /// Reject out-of-range positions and partial UTF-8 or UTF-16 characters.
    pub fn offset(self, text: &str, at: Position) -> Option<usize> {
        let (start, content) = lines(text).nth(at.line)?;
        let mut remaining = at.character;
        for (byte, c) in content.char_indices() {
            if remaining == 0 {
                return Some(start + byte);
            }
            remaining = remaining.checked_sub(self.units(c))?;
        }
        (remaining == 0).then_some(start + content.len())
    }
}
