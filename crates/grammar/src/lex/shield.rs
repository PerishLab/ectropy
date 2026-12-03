use super::Slot;

#[derive(Clone, Copy)]
pub(super) enum Shield {
    Rust,
    Python,
    Web,
}

impl Shield {
    pub(super) fn broken(self, glyph: u8) -> bool {
        matches!(
            (self, glyph),
            (Self::Rust, b'"') | (Self::Web, b'"' | b'\'' | b'`')
        )
    }

    pub(super) fn at(self, bytes: &[u8]) -> Option<(&'static str, Slot, usize)> {
        match self {
            Self::Rust if bytes.starts_with(b"/*") => Some(comment(bytes, true)),
            Self::Rust => raw(bytes),
            Self::Python => triple(bytes),
            Self::Web if bytes.starts_with(b"/*") => Some(comment(bytes, false)),
            Self::Web => None,
        }
    }
}

fn comment(bytes: &[u8], nested: bool) -> (&'static str, Slot, usize) {
    let mut depth = 1;
    let mut at = 2;
    while at + 1 < bytes.len() {
        match &bytes[at..at + 2] {
            b"/*" if nested => depth += 1,
            b"*/" => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return ("BLOCK_CMT", Slot::Comment, at);
        }
    }
    ("BROKEN", Slot::Loose, bytes.len())
}

fn raw(bytes: &[u8]) -> Option<(&'static str, Slot, usize)> {
    let tail = bytes
        .strip_prefix(b"br")
        .or_else(|| bytes.strip_prefix(b"cr"))
        .or_else(|| bytes.strip_prefix(b"r"))?;
    let width = tail.iter().take_while(|&&byte| byte == b'#').count();
    let hashes = &tail[..width];
    let body = tail[width..].strip_prefix(b"\"")?;
    let start = bytes.len() - body.len();
    let close = body
        .iter()
        .enumerate()
        .find(|&(at, &byte)| byte == b'"' && body[at + 1..].starts_with(hashes));
    Some(match close {
        Some((at, _)) => ("RAW0", Slot::Emit, start + at + 1 + width),
        None => ("BROKEN", Slot::Loose, bytes.len()),
    })
}

fn triple(bytes: &[u8]) -> Option<(&'static str, Slot, usize)> {
    let start = bytes
        .iter()
        .take(2)
        .take_while(|&&byte| b"rRbBuUfF".contains(&byte))
        .count();
    let (name, quote) = match bytes.get(start..start + 3)? {
        b"\"\"\"" => ("TRIPLE2", b"\"\"\""),
        b"'''" => ("TRIPLE1", b"'''"),
        _ => return None,
    };
    let mut at = start + 3;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            _ if bytes[at..].starts_with(quote) => return Some((name, Slot::Emit, at + 3)),
            _ => at += 1,
        }
    }
    Some(("BROKEN", Slot::Loose, bytes.len()))
}
