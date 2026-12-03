pub mod config;
pub mod law;
pub mod lexicon;
pub mod path;
pub mod recovery;
mod scan;
pub mod schema;
mod shadow;

use config::Config;
use grammar::{Cst, Kind, Roles, Source, Span};

pub struct Node {
    pub kind: Kind,
    pub roles: Roles,
    pub depth: usize,
    pub span: Span,
    pub kids: Vec<Node>,
}

pub struct Finding {
    pub law: String,
    pub path: String,
    pub line: usize,
    pub col: usize,
    pub note: String,
}

impl Finding {
    fn word(path: &str, name: &str) -> Finding {
        Finding {
            law: "word".to_string(),
            path: path.to_string(),
            line: 0,
            col: 0,
            note: name.to_string(),
        }
    }

    fn file(path: &str, note: &str) -> Finding {
        Finding {
            law: "file".to_string(),
            path: path.to_string(),
            line: 0,
            col: 0,
            note: note.to_string(),
        }
    }

    fn fanout(path: &str, note: &str) -> Finding {
        Finding {
            law: "fanout".to_string(),
            path: path.to_string(),
            line: 0,
            col: 0,
            note: note.to_string(),
        }
    }

    pub fn gap(path: &str) -> Finding {
        Finding {
            law: "coverage".to_string(),
            path: path.to_string(),
            line: 0,
            col: 0,
            note: "recognized source outside every scan include".to_string(),
        }
    }

    fn path(path: &str, note: &str) -> Finding {
        Finding {
            law: "path".to_string(),
            path: path.to_string(),
            line: 0,
            col: 0,
            note: note.to_string(),
        }
    }
}

pub fn structure(source: &Source) -> Node {
    lift(&grammar::parse(source), 0, 0)
}

pub fn inspect(source: &Source) -> (Node, usize) {
    let (cst, lines) = grammar::read(source);
    (lift(&cst, 0, 0), lines)
}

fn lift(cst: &Cst, scopes: usize, markups: usize) -> Node {
    let blocks = scopes + usize::from(cst.kind == Kind::Scope);
    let layers = markups + usize::from(cst.kind == Kind::Markup);
    Node {
        kind: cst.kind,
        roles: cst.roles,
        depth: axis(cst.kind, blocks, layers),
        span: Span {
            start: cst.span.start,
            end: cst.span.end,
        },
        kids: cst
            .kids
            .iter()
            .map(|kid| lift(kid, blocks, layers))
            .collect(),
    }
}

fn axis(kind: Kind, blocks: usize, layers: usize) -> usize {
    if kind == Kind::Markup { layers } else { blocks }
}

pub fn check(source: &Source, node: &Node, config: &Config) -> Vec<Finding> {
    scan::run(source, node, config)
}
