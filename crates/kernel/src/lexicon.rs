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
    "allowlist",
    "api",
    "backbuffer",
    "backend",
    "backfill",
    "backlink",
    "backlog",
    "backoff",
    "backpressure",
    "bandwidth",
    "builtin",
    "bytewise",
    "changelog",
    "checklist",
    "ciphertext",
    "config",
    "cooldown",
    "css",
    "cutoff",
    "datagram",
    "dns",
    "doctest",
    "elseif",
    "fieldset",
    "filesystem",
    "frontend",
    "fullscreen",
    "goaway",
    "hostname",
    "html",
    "http",
    "https",
    "huffman",
    "inode",
    "ip",
    "iterator",
    "javascript",
    "js",
    "json",
    "jsx",
    "keyframe",
    "keyword",
    "lifecycle",
    "lookahead",
    "loopback",
    "markdown",
    "markup",
    "multiline",
    "namespace",
    "openapi",
    "openssh",
    "overscan",
    "param",
    "passthrough",
    "plaintext",
    "postorder",
    "powershell",
    "python",
    "ratelimit",
    "readme",
    "readonly",
    "realtime",
    "redis",
    "rollout",
    "rollover",
    "rollup",
    "roundtrip",
    "rustup",
    "scss",
    "sql",
    "ssh",
    "stderr",
    "stdin",
    "stdout",
    "stylesheet",
    "subnet",
    "subtree",
    "superclass",
    "svelte",
    "svg",
    "swapchain",
    "symlink",
    "taskbar",
    "tcp",
    "timeout",
    "timestamp",
    "tls",
    "toml",
    "toolchain",
    "ts",
    "tsx",
    "typescript",
    "udp",
    "uri",
    "url",
    "username",
    "uuid",
    "varint",
    "viewport",
    "wakeup",
    "warmup",
    "wasm",
    "webhook",
    "webpage",
    "websocket",
    "workbench",
    "worktree",
    "xml",
    "yaml",
];
const HEADWORDS: &[&str] = &[
    "alphabetic",
    "anywhere",
    "append",
    "ashore",
    "asset",
    "attention",
    "binding",
    "bitmap",
    "bookmark",
    "caret",
    "cargo",
    "castaway",
    "clipboard",
    "companion",
    "complex",
    "concord",
    "concurrent",
    "congestion",
    "consonant",
    "contender",
    "cookbook",
    "cutover",
    "database",
    "delivery",
    "desktop",
    "digest",
    "downstream",
    "elsewhere",
    "errand",
    "everyone",
    "everywhere",
    "falsehood",
    "farewell",
    "finding",
    "firewall",
    "firmware",
    "foreseen",
    "forever",
    "garbage",
    "gateway",
    "genesis",
    "handoff",
    "hardware",
    "heartbeat",
    "homeward",
    "hypothesis",
    "inactive",
    "inbox",
    "incomplete",
    "indices",
    "intact",
    "interesting",
    "intermediate",
    "internet",
    "inverse",
    "invisible",
    "itself",
    "keyboard",
    "knowledge",
    "leeway",
    "leftward",
    "legend",
    "lighthouse",
    "lineage",
    "linear",
    "login",
    "logout",
    "mailbox",
    "mapping",
    "membership",
    "midpoint",
    "milestone",
    "millisecond",
    "myself",
    "nanosecond",
    "offline",
    "onion",
    "online",
    "ordinate",
    "outage",
    "outbox",
    "outdated",
    "outgoing",
    "outstanding",
    "overall",
    "overdrawn",
    "overdue",
    "overlaid",
    "overridden",
    "overrun",
    "oversize",
    "panicking",
    "parabola",
    "participant",
    "passage",
    "password",
    "person",
    "placeholder",
    "rationale",
    "relationship",
    "rightward",
    "setting",
    "setup",
    "shortcut",
    "shutdown",
    "sidecar",
    "sighting",
    "software",
    "statistic",
    "stubborn",
    "submission",
    "subscription",
    "subset",
    "substrate",
    "symmetry",
    "thousand",
    "threshold",
    "throughput",
    "timeline",
    "timezone",
    "today",
    "tombstone",
    "topic",
    "transmit",
    "transparent",
    "underline",
    "unmanaged",
    "upstream",
    "usage",
    "vendor",
    "watchdog",
    "watermark",
    "whitespace",
    "withdraw",
    "withheld",
    "workflow",
    "workload",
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
    let (mut reached, mut wide) = ([false; LIMIT + 1], [false; LIMIT + 1]);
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
    let known = stored(part) || form::inflected(part);
    known || STEMS.contains(&part) || terms.iter().any(|term| term == part)
}

fn stored(key: &str) -> bool {
    static INDEX: OnceLock<Vec<&str>> = OnceLock::new();
    let atoms = INDEX.get_or_init(|| ATOMS.lines().collect());
    atoms.binary_search(&key).is_ok()
        || TECHNICAL.binary_search(&key).is_ok()
        || HEADWORDS.binary_search(&key).is_ok()
}
