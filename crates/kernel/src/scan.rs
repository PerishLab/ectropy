mod exec;
mod marker;
mod name;
mod parameter;
mod shapes;
mod tuple;

pub(crate) use name::compound;

use crate::config::Config;
use crate::lexicon::refusal;
use crate::recovery::{COMBINATION, EMBED, REACH, SHADOW, code};
use crate::{Finding, Node};
use grammar::{Kind, Source};

pub(crate) fn run(source: &Source, node: &Node, config: &Config) -> Vec<Finding> {
    let mut scan = Scan {
        source,
        config,
        marked: marker::spans(node, &source.text),
        findings: Vec::new(),
    };
    scan.laws(node);
    scan.receiver(node);
    scan.temps();
    scan.execs();
    scan.findings
}

struct Scan<'a> {
    source: &'a Source,
    config: &'a Config,
    marked: Vec<std::ops::Range<usize>>,
    findings: Vec<Finding>,
}

impl<'a> Scan<'a> {
    fn laws(&mut self, node: &Node) {
        self.block(node);
        self.markup(node);
        self.comment(node);
        self.coverage(node);
        self.single(node);
        self.grant(node);
        self.ignore(node);
        self.dispatch(node);
        self.combination(node);
        self.arity(node);
        self.burr(node);
        self.shadow(node);
        self.tuple(node);
        self.reach(node);
        for kid in &node.kids {
            self.laws(kid);
        }
    }

    fn shadow(&mut self, node: &Node) {
        if node.kind != Kind::Literal || self.config.exempt(&self.source.path, "shadow") {
            return;
        }
        let (copied, total) = crate::shadow::mirrored(self.word(node));
        let dense = copied >= 4 && copied * 5 >= total * 4;
        let whole = copied >= 3 && copied == total;
        if dense || whole {
            let note = format!(
                "{copied} of {total} fields copied bare from one root, the twin is redundant; see: ectropy cookbook {}",
                code(SHADOW)
            );
            self.mark(node.span.start, "shadow", &note);
        }
    }

    fn reach(&mut self, node: &Node) {
        if node.kind != Kind::Link || !climbs(self.word(node)) {
            return;
        }
        let note = format!(
            "relative path climbs into a src tree; name the package through its exports; see: ectropy cookbook {}",
            code(REACH)
        );
        self.mark(node.span.start, "reach", &note);
    }

    fn dispatch(&mut self, node: &Node) {
        if self.config.exempt(&self.source.path, "dispatch") {
            return;
        }
        for at in 2..node.kids.len() {
            if self.table(&node.kids[at - 2..=at], node.kids.get(at + 1)) {
                let name = self.word(&node.kids[at]);
                self.mark(node.kids[at].span.start, "dispatch", name);
            }
        }
    }

    fn combination(&mut self, node: &Node) {
        if node.kind != Kind::Decision || self.config.exempt(&self.source.path, "combination") {
            return;
        }
        let count = node.kids.len();
        if count <= self.config.file.limit.combination {
            return;
        }
        let note = format!(
            "{count} decision atoms over limit {}, the boolean expression carries an anonymous combination model; see: ectropy cookbook {}",
            self.config.file.limit.combination,
            code(COMBINATION)
        );
        self.mark(node.span.start, "combination", &note);
    }

    fn table(&self, run: &[Node], after: Option<&Node>) -> bool {
        let [first, gap, next] = run else {
            return false;
        };
        let kinds = (first.kind, gap.kind, next.kind);
        if !matches!(kinds, (Kind::Probe, Kind::Scope, Kind::Probe)) {
            return false;
        }
        let end = after.map_or(next.span.end, |node| node.span.start);
        self.word(first) == self.word(next)
            && self.key(first.span.end, gap.span.start) != self.key(next.span.end, end)
            && self.linked(gap.span.end, next.span.start)
    }

    fn key(&self, from: usize, to: usize) -> &str {
        let text = self.source.text.get(from..to).unwrap_or("");
        text.trim_start_matches(|glyph: char| glyph.is_whitespace() || glyph == '=')
            .trim_end_matches(|glyph: char| glyph.is_whitespace() || matches!(glyph, ')' | ':'))
    }

    fn linked(&self, from: usize, to: usize) -> bool {
        let gap: String = self
            .source
            .text
            .get(from..to)
            .unwrap_or("")
            .chars()
            .filter(|glyph| !glyph.is_whitespace() && *glyph != '(')
            .collect();
        gap == "if" || gap == "elseif" || gap == "elif"
    }

    fn grant(&mut self, node: &Node) {
        self.claim(node, Kind::Test, "test");
        self.claim(node, Kind::Style, "style");
        self.claim(node, Kind::Environment, "environment");
        self.claim(node, Kind::Lock, "lock");
        self.claim(node, Kind::Process, "process");
        self.claim(node, Kind::Embed, "embed");
    }

    fn claim(&mut self, node: &Node, kind: Kind, syntax: &str) {
        if node.kind != kind {
            return;
        }
        if self.config.banned(&self.source.path, syntax) {
            let note = format!("{syntax} syntax banned in this path");
            self.mark(node.span.start, "ban", &note);
            return;
        }
        if !self.config.granted(&self.source.path, syntax) {
            let note = match syntax {
                "environment" => "environment syntax outside granted paths, route through declared application configuration inputs; Rust: radicula-config with explicit prefix/get".to_string(),
                "embed" => format!("embed syntax outside granted paths, test code never embeds repository files; see: ectropy cookbook {}", code(EMBED)),
                _ => format!("{syntax} syntax outside granted paths"),
            };
            self.mark(node.span.start, "grant", &note);
            return;
        }
        if kind == Kind::Embed && self.tested(node) {
            let note = format!(
                "embed syntax inside test code, a test marker outranks the grant; see: ectropy cookbook {}",
                code(EMBED)
            );
            self.mark(node.span.start, "grant", &note);
        }
    }

    fn tested(&self, node: &Node) -> bool {
        self.marked
            .iter()
            .any(|span| span.contains(&node.span.start))
    }

    fn coverage(&mut self, node: &Node) {
        if node.kind == Kind::Loose && !self.noise(node) {
            self.mark(node.span.start, "coverage", "unparsed region");
        }
    }

    fn noise(&self, node: &Node) -> bool {
        let word = self.word(node);
        !word.is_empty()
            && word
                .chars()
                .all(|glyph| glyph.is_whitespace() || matches!(glyph, ';' | ','))
    }

    fn single(&mut self, node: &Node) {
        if node.kind != Kind::Word {
            return;
        }
        let name = self.word(node);
        if compound(name, &self.config.file.terms) {
            self.mark(node.span.start, "word", name);
        } else if let Some(note) = refusal(name, node.roles) {
            self.mark(node.span.start, "word", &format!("{name}: {note}"));
        }
    }

    fn block(&mut self, node: &Node) {
        if node.depth > self.config.file.limit.block
            && node.kind == Kind::Scope
            && !self.config.exempt(&self.source.path, "block")
        {
            self.mark(node.span.start, "block", "depth over limit");
        }
    }

    fn markup(&mut self, node: &Node) {
        if node.depth > self.config.file.limit.markup
            && node.kind == Kind::Markup
            && !self.config.exempt(&self.source.path, "markup")
        {
            self.mark(node.span.start, "markup", "depth over limit");
        }
    }

    fn comment(&mut self, node: &Node) {
        if node.kind == Kind::Comment
            && !self.config.file.comment.allow
            && !self.config.exempt(&self.source.path, "comment")
        {
            self.mark(node.span.start, "comment", "denied by default");
        }
    }

    fn word(&self, node: &Node) -> &'a str {
        self.source
            .text
            .get(node.span.start..node.span.end)
            .unwrap_or("")
    }

    fn ignore(&mut self, node: &Node) {
        let exempt = self.config.exempt(&self.source.path, "ignore");
        if let Some(at) = shapes::ignore(node, self.word(node), exempt) {
            self.mark(at, "ignore", shapes::IGNORE);
        }
    }
    fn temps(&mut self) {
        if self.config.exempt(&self.source.path, "tempdir") {
            return;
        }
        for at in shapes::temps(&self.source.path, &self.source.text) {
            if exec::tested(&self.source.path, &self.marked, at) {
                self.mark(at, "tempdir", shapes::TEMPDIR);
            }
        }
    }

    fn execs(&mut self) {
        if !self.config.exempt(&self.source.path, "exec") {
            for at in exec::find(&self.source.path, &self.source.text, &self.marked) {
                self.mark(at, "exec", exec::NOTE);
            }
        }
    }

    fn mark(&mut self, at: usize, law: &str, note: &str) {
        let (line, col) = place(&self.source.text, at);
        self.findings.push(Finding {
            law: law.to_string(),
            path: self.source.path.clone(),
            line,
            col,
            note: note.to_string(),
        });
    }
}

fn place(text: &str, at: usize) -> (usize, usize) {
    let at = at.min(text.len());
    let head = &text[..at];
    let line = head.matches('\n').count() + 1;
    let start = head.rfind('\n').map(|nl| nl + 1).unwrap_or(0);
    (line, at - start + 1)
}

fn climbs(value: &str) -> bool {
    let mut parts = value.split('/');
    parts.any(|part| part == "..") && parts.any(|part| part == "src")
}
