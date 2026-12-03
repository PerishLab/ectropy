use crate::parse::syntax;
use crate::{Cst, Kind, Source, Span, braces, hook, sheet};
use crate::{claim, format};
use std::sync::OnceLock;

const RUST: &str = include_str!("../grammars/rust.g4");
const PYTHON: &str = include_str!("../grammars/python.g4");
const TS: &str = include_str!("../grammars/ts.g4");
const JSX: &str = include_str!("../grammars/jsx.g4");
const SVELTE: &str = include_str!("../grammars/svelte.g4");

pub(crate) fn rust() -> &'static (Vec<format::Rule>, Vec<format::Rule>) {
    static CELL: OnceLock<(Vec<format::Rule>, Vec<format::Rule>)> = OnceLock::new();
    CELL.get_or_init(|| split(format::load(&[RUST, syntax::RUST].concat())))
}

pub(crate) fn python() -> &'static (Vec<format::Rule>, Vec<format::Rule>) {
    static CELL: OnceLock<(Vec<format::Rule>, Vec<format::Rule>)> = OnceLock::new();
    CELL.get_or_init(|| split(format::load(&[PYTHON, syntax::PYTHON].concat())))
}

pub(crate) fn ts() -> &'static (Vec<format::Rule>, Vec<format::Rule>) {
    static CELL: OnceLock<(Vec<format::Rule>, Vec<format::Rule>)> = OnceLock::new();
    CELL.get_or_init(|| split(format::load(&[TS, syntax::WEB].concat())))
}

pub(crate) fn tsx() -> &'static (Vec<format::Rule>, Vec<format::Rule>) {
    static CELL: OnceLock<(Vec<format::Rule>, Vec<format::Rule>)> = OnceLock::new();
    CELL.get_or_init(|| split(format::load(&[TS, JSX, syntax::WEB].concat())))
}

pub(crate) fn svelte() -> &'static (Vec<format::Rule>, Vec<format::Rule>) {
    static CELL: OnceLock<(Vec<format::Rule>, Vec<format::Rule>)> = OnceLock::new();
    CELL.get_or_init(|| split(format::load(&[TS, SVELTE, syntax::WEB].concat())))
}

fn split(all: Vec<format::Rule>) -> (Vec<format::Rule>, Vec<format::Rule>) {
    let mut lexers = Vec::new();
    let mut parsers = Vec::new();
    for rule in all {
        route(rule, &mut lexers, &mut parsers);
    }
    (lexers, parsers)
}

fn route(rule: format::Rule, lexers: &mut Vec<format::Rule>, parsers: &mut Vec<format::Rule>) {
    if upper(&rule.name) {
        lexers.push(rule);
        return;
    }
    parsers.push(rule);
}

fn upper(name: &str) -> bool {
    name.chars()
        .next()
        .map(|c| c.is_ascii_uppercase())
        .unwrap_or(false)
}

pub(crate) fn web(rules: &(Vec<format::Rule>, Vec<format::Rule>), source: &Source) -> (Cst, usize) {
    let (mut root, lines) = braces(source, rules);
    dialect(&mut root, &source.text);
    claim::web(&mut root, source, rules);
    (root, lines)
}

pub(crate) fn swatch(end: usize) -> Cst {
    Cst {
        kind: Kind::Root,
        roles: Default::default(),
        span: Span { start: 0, end },
        kids: vec![Cst {
            kind: Kind::Style,
            roles: Default::default(),
            span: Span { start: 0, end },
            kids: Vec::new(),
        }],
    }
}

fn dialect(node: &mut Cst, text: &str) {
    hook(node, text);
    sheet(node, text);
    language(node, text);
    for kid in &mut node.kids {
        dialect(kid, text);
    }
}

fn language(node: &mut Cst, text: &str) {
    if node.kind != Kind::Style {
        return;
    }
    for kid in &mut node.kids {
        if kid.kind == Kind::Literal && !supported(kid, text) {
            kid.kind = Kind::Loose;
        }
    }
}

fn supported(node: &Cst, text: &str) -> bool {
    let body = text.get(node.span.start..node.span.end).unwrap_or("");
    let Some(value) = body
        .strip_prefix("lang")
        .and_then(|rest| rest.trim_start().strip_prefix('='))
    else {
        return true;
    };
    matches!(
        value.trim(),
        "css"
            | "scss"
            | "less"
            | "\"css\""
            | "'css'"
            | "\"scss\""
            | "'scss'"
            | "\"less\""
            | "'less'"
    )
}
