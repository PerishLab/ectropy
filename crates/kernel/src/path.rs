use crate::Finding;
use crate::config::{Config, Module};
use crate::lexicon::refusal;
use crate::recovery::{FANOUT, code};
use crate::scan::compound;
use grammar::{Role, Roles};
use std::collections::{BTreeMap, BTreeSet};

pub fn depth(path: &str, config: &Config) -> Option<Finding> {
    if config.exempt(path, "path") {
        return None;
    }
    let Some(depth) = config.file.module.depth(path) else {
        return Some(Finding::path(path, "outside declared module roots"));
    };
    if depth > config.file.limit.path {
        return Some(Finding::path(
            path,
            &format!("depth {depth} over limit {}", config.file.limit.path),
        ));
    }
    None
}

pub fn word(path: &str, config: &Config) -> Vec<Finding> {
    config
        .file
        .module
        .names(path)
        .filter_map(|name| named(name, path, &config.file.terms))
        .collect()
}

impl Module {
    pub(crate) fn names<'a>(&self, path: &'a str) -> impl Iterator<Item = &'a str> {
        let parts = self.tail(path).unwrap_or_default();
        let length = parts.len();
        parts
            .into_iter()
            .enumerate()
            .flat_map(move |(index, part)| atoms(part, index + 1 == length))
    }
}

fn atoms(part: &str, file: bool) -> Vec<&str> {
    let mut parts: Vec<&str> = part.split('.').filter(|atom| !atom.is_empty()).collect();
    if file && parts.len() > 1 && source(parts.last().copied().unwrap_or("")) {
        parts.pop();
    }
    parts
}

pub fn source(extension: &str) -> bool {
    grammar::Reader::named(extension).is_some()
}

fn named(name: &str, path: &str, terms: &[String]) -> Option<Finding> {
    let flat = name.replace('-', "_");
    if compound(&flat, terms) {
        return Some(Finding::word(path, name));
    }
    let mut roles = Roles::default();
    roles.add(Role::Path);
    let note = refusal(&flat, roles)?;
    Some(Finding::word(path, &format!("{name}: {note}")))
}

pub fn length(path: &str, lines: usize, config: &Config) -> Option<Finding> {
    if config.exempt(path, "file") {
        return None;
    }
    if lines > config.file.limit.file {
        return Some(Finding::file(
            path,
            &format!("length {lines} over limit {}", config.file.limit.file),
        ));
    }
    None
}

pub fn fanout(paths: &[String], config: &Config) -> Vec<Finding> {
    let mut seats: BTreeMap<String, Children<'_>> = BTreeMap::new();
    for path in paths {
        let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
        for end in 1..parts.len() {
            let seat = parts[..end].join("/");
            let child = parts[end];
            let kids = seats.entry(seat).or_default();
            if end + 1 < parts.len() {
                kids.dirs.insert(child);
            } else if !entry(child) {
                kids.files.insert(child);
            }
        }
    }
    let limit = config.file.limit.fanout;
    let mut findings = Vec::new();
    for (seat, kids) in seats {
        if config.exempt(&seat, "fanout") {
            continue;
        }
        let count = kids.slots(&seat);
        if count > limit {
            findings.push(Finding::fanout(
                &seat,
                &format!(
                    "fanout {count} over limit {limit}; see: ectropy cookbook {}",
                    code(FANOUT)
                ),
            ));
        }
    }
    findings
}

#[derive(Default)]
struct Children<'a> {
    dirs: BTreeSet<&'a str>,
    files: BTreeSet<&'a str>,
}

impl Children<'_> {
    fn slots(&self, seat: &str) -> usize {
        let count = self.dirs.len() + self.files.len();
        if seat == "tests" || seat.ends_with("/tests") {
            return count;
        }
        let facades = self
            .files
            .iter()
            .filter_map(|name| name.strip_suffix(".rs"))
            .filter(|stem| self.dirs.contains(stem))
            .count();
        count - facades
    }
}

fn entry(name: &str) -> bool {
    matches!(
        name,
        "mod.rs"
            | "lib.rs"
            | "main.rs"
            | "index.ts"
            | "index.mts"
            | "index.cts"
            | "index.tsx"
            | "index.js"
            | "index.mjs"
            | "index.cjs"
            | "index.jsx"
            | "__init__.py"
    )
}
