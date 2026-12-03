mod form;
mod mask;
mod terms;

pub(crate) use mask::refusal;
pub use mask::refused;
pub use terms::Usage;
pub(crate) use terms::validate;

use std::sync::OnceLock;

const ATOMS: &str = include_str!("lexicon/atoms.txt");
const LIMIT: usize = 32;
const TECHNICAL: &[&str] = &[
    "abi",
    "api",
    "config",
    "css",
    "dns",
    "elseif",
    "html",
    "http",
    "https",
    "ip",
    "javascript",
    "js",
    "json",
    "jsx",
    "keyword",
    "markdown",
    "markup",
    "param",
    "python",
    "readonly",
    "scss",
    "sql",
    "ssh",
    "stderr",
    "stdin",
    "stdout",
    "svelte",
    "svg",
    "symlink",
    "tcp",
    "tls",
    "toml",
    "ts",
    "tsx",
    "typescript",
    "udp",
    "uri",
    "url",
    "uuid",
    "wasm",
    "websocket",
    "xml",
    "yaml",
];
const HEADWORDS: &[&str] = &[
    "binding",
    "combination",
    "finding",
    "generation",
    "inherent",
    "setting",
    "threshold",
];
const STEMS: &[&str] = &[
    "bool", "buf", "cmd", "dir", "err", "hdr", "idx", "int", "len", "mut", "num", "opt", "pos",
    "ptr", "pub", "sec", "seg", "str", "sym", "uint", "var",
];

pub fn atom(word: &str) -> bool {
    stored(word) || form::known(word)
}

pub fn compound(name: &str) -> bool {
    joined(name, &[])
}

pub(crate) fn joined(name: &str, terms: &[String]) -> bool {
    let size = name.len();
    if !(5..=LIMIT).contains(&size) || !name.bytes().all(|byte| byte.is_ascii_lowercase()) {
        return false;
    }
    if atom(name) {
        return false;
    }

    let mut reached = [false; LIMIT + 1];
    let mut wide = [false; LIMIT + 1];
    reached[0] = true;
    for start in 0..size - 1 {
        if !reached[start] {
            continue;
        }
        for end in start + 2..=size {
            if end - start == size || !piece(&name[start..end], terms) {
                continue;
            }
            reached[end] = true;
            wide[end] |= wide[start] || end - start >= 3;
        }
    }
    wide[size]
}

fn piece(part: &str, terms: &[String]) -> bool {
    atom(part) || STEMS.contains(&part) || terms.iter().any(|term| term == part)
}

fn stored(key: &str) -> bool {
    static INDEX: OnceLock<Vec<&str>> = OnceLock::new();
    INDEX
        .get_or_init(|| ATOMS.lines().collect())
        .binary_search(&key)
        .is_ok()
        || TECHNICAL.binary_search(&key).is_ok()
        || HEADWORDS.binary_search(&key).is_ok()
}
