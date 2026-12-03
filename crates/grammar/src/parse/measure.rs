use crate::lex::{Slot, Token};
use crate::{Cst, Kind, Span};

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Code,
    Header,
    Literal,
}

pub fn run(root: &mut Cst, text: &str, tokens: &[Token], comments: &[Span]) -> usize {
    let mut marks = vec![Mark::Code; text.len()];
    let mut gaps = Vec::new();
    gather(root, &mut marks, &mut gaps);
    shelter(tokens, &gaps, &mut marks);
    for span in gaps.iter().chain(comments) {
        marks[span.start..span.end].fill(Mark::Code);
    }
    for token in tokens {
        let span = token.start..token.end;
        if matches!(token.kind, Slot::Emit) && text.as_bytes()[span.clone()].contains(&b'\n') {
            marks[span].fill(Mark::Literal);
        }
    }
    let mut start = 0;
    text.split_inclusive('\n')
        .filter(|line| {
            let end = start + line.len();
            let count = occupied(line, &marks[start..end]);
            start = end;
            count
        })
        .count()
}

fn gather(node: &mut Cst, marks: &mut [Mark], gaps: &mut Vec<Span>) {
    match node.kind {
        Kind::Header => marks[node.span.start..node.span.end].fill(Mark::Header),
        Kind::Loose if node.span.start < node.span.end => gaps.push(Span {
            start: node.span.start,
            end: node.span.end,
        }),
        _ => {}
    }
    for child in &mut node.kids {
        gather(child, marks, gaps);
    }
    if node.kids.iter().any(|child| child.kind == Kind::Header) {
        let kids = std::mem::take(&mut node.kids);
        for mut child in kids {
            if child.kind == Kind::Header {
                node.kids.append(&mut child.kids);
            } else {
                node.kids.push(child);
            }
        }
    }
}

fn shelter(tokens: &[Token], gaps: &[Span], marks: &mut [Mark]) {
    if gaps.is_empty() {
        return;
    }
    let mut gaps: Vec<_> = gaps.iter().collect();
    gaps.sort_unstable_by_key(|span| span.start);
    let mut gaps = gaps.into_iter().peekable();
    let mut end = 0;
    let mut fence = Fence::default();
    for token in tokens {
        while let Some(span) = gaps.next_if(|span| span.start <= token.start) {
            end = end.max(span.end);
        }
        fence.step(token, token.start < end, marks);
    }
    fence.close(marks.len(), marks);
}

#[derive(Default)]
struct Fence {
    stack: Vec<&'static str>,
    start: Option<usize>,
}

impl Fence {
    fn step(&mut self, token: &Token, gap: bool, marks: &mut [Mark]) {
        let name = token.name.as_str();
        let close = match name {
            "LPAREN" => "RPAREN",
            "LBRACK" => "RBRACK",
            "LBRACE" => "RBRACE",
            "THEAD" => "TTAIL",
            "INDENT" => "DEDENT",
            _ => return self.shut(token, marks),
        };
        if gap || self.start.is_some() {
            self.start.get_or_insert(token.start);
            self.stack.push(close);
        }
    }

    fn shut(&mut self, token: &Token, marks: &mut [Mark]) {
        if self.stack.last().copied() != Some(token.name.as_str()) {
            return;
        }
        self.stack.pop();
        if self.stack.is_empty() {
            self.close(token.end, marks);
        }
    }

    fn close(&mut self, end: usize, marks: &mut [Mark]) {
        if let Some(start) = self.start.take() {
            marks[start..end].fill(Mark::Code);
        }
    }
}

fn occupied(line: &str, marks: &[Mark]) -> bool {
    line.char_indices()
        .any(|(at, glyph)| marks[at] == Mark::Code && !glyph.is_whitespace())
        || marks.contains(&Mark::Literal)
}
