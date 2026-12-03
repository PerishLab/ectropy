use super::{LIMIT, STEMS, atom, joined, refused};
use crate::config::Config;
use crate::{Finding, Node};
use grammar::{Kind, Role, Source};
use std::collections::BTreeSet;

const QUOTA: usize = 20;

pub(crate) fn validate(terms: &[String]) -> Result<(), String> {
    if terms.len() > QUOTA {
        return Err(format!(
            "terms has {} entries; maximum is {QUOTA}",
            terms.len()
        ));
    }
    let mut seen = BTreeSet::new();
    for term in terms {
        if !seen.insert(term) {
            return Err(format!("duplicate term `{term}`"));
        }
        spelling(term)?;
    }
    for term in terms {
        if joined(term, terms) {
            return Err(format!("term `{term}` is a compound word"));
        }
    }
    Ok(())
}

fn spelling(term: &str) -> Result<(), String> {
    if !(2..=LIMIT).contains(&term.len()) || !term.bytes().all(|byte| byte.is_ascii_lowercase()) {
        return Err(format!(
            "term {term:?} must contain 2 to {LIMIT} lowercase ASCII letters"
        ));
    }
    if refused(term) {
        return Err(format!("term `{term}` is reserved by a word role"));
    }
    if atom(term) || STEMS.contains(&term) {
        return Err(format!("term `{term}` is built into the word lexicon"));
    }
    Ok(())
}

pub struct Usage<'a> {
    pending: Vec<&'a str>,
}

impl<'a> Usage<'a> {
    pub fn new(config: &'a Config) -> Self {
        Self {
            pending: config.file.terms.iter().map(String::as_str).collect(),
        }
    }

    pub fn observe(&mut self, source: &Source, node: &Node, config: &Config) {
        if self.pending.is_empty() {
            return;
        }
        for name in config.file.module.names(&source.path) {
            self.record(name);
        }
        self.visit(node, &source.text);
    }

    pub fn findings<'b>(self, manifest: &'b str) -> impl Iterator<Item = Finding> + use<'a, 'b> {
        self.pending.into_iter().map(move |term| {
            Finding::word(
                manifest,
                &format!("unused term `{term}`; see ectropy cookbook structure.word"),
            )
        })
    }

    fn visit(&mut self, node: &Node, text: &str) {
        if self.pending.is_empty() {
            return;
        }
        if node.kind == Kind::Word && !node.roles.has(Role::Adopted) {
            self.record(text.get(node.span.start..node.span.end).unwrap_or(""));
        }
        for kid in &node.kids {
            self.visit(kid, text);
        }
    }

    fn record(&mut self, name: &str) {
        self.pending.retain(|term| !name.eq_ignore_ascii_case(term));
    }
}
