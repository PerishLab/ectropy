use super::{Seat, run, text};
use std::fs;

fn scan(path: &str, source: &str, spots: &[&str]) {
    let seat = Seat::new();
    let file = seat.path().join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, source).unwrap();
    let output = run(&[seat.path().to_str().unwrap()]);
    let stdout = text(&output.stdout);
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    if spots.is_empty() {
        assert_eq!(output.status.code(), Some(0), "{stdout}");
        assert_eq!(stdout, "clean\n");
        return;
    }
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    let rows: Vec<_> = stdout.lines().take(spots.len()).collect();
    assert_eq!(rows, spots, "{stdout}");
    assert!(
        stdout.contains(&format!("\nby law: word={}\n", spots.len())),
        "{stdout}"
    );
}

#[test]
fn drawers() {
    scan(
        "common/temp.rs",
        "mod types;\nmod atlas { mod context {} }\n",
        &[
            "common/temp.rs word common: drawer or draft name in a path",
            "common/temp.rs word temp: drawer or draft name in a path",
            "common/temp.rs:1:5 word types: drawer or draft name in a path",
            "common/temp.rs:2:17 word context: drawer or draft name in a path",
        ],
    );
    scan("src/atlas.rs", "mod atlas;\nmod raster {}\n", &[]);
    scan(
        "atlas.ts",
        "export { readFile } from 'ext';\n",
        &["atlas.ts:1:10 word readFile"],
    );
    scan(
        "atlas.py",
        "import tools as todo\n",
        &["atlas.py:1:17 word todo: placeholder name"],
    );
}

#[test]
fn atoms() {
    scan(
        "delivery/knowledge.rs",
        "pub fn append() {}\npub struct Pack { pub cargo: u8, pub formation: u16, pub huffman: u8 }\n",
        &[],
    );
    scan("formation/cargo.rs", "fn delivery() {}\n", &[]);
    scan("huffman/append.rs", "fn knowledge() {}\n", &[]);
    scan("lifecycle/namespace.rs", "fn timeout() {}\n", &[]);
    scan(
        "interaction/bitmap.rs",
        "mod orchestration;\nfn bookmark() {}\nfn collector() {}\nfn desktop() {}\nfn downstream() {}\nfn inspector() {}\nfn membership() {}\nfn production() {}\nfn removal() {}\nfn subscription() {}\nfn substrate() {}\nfn termination() {}\nfn topic() {}\nfn transaction() {}\n",
        &[],
    );
    scan(
        "violations/datagram.rs",
        "fn inode() {}\nfn inodes() {}\nfn iterator() {}\nfn mapping() {}\nfn mappings() {}\nfn subnet() {}\nfn violation() {}\n",
        &[],
    );
    scan(
        "backend/generator.rs",
        "fn generators() {}\nfn interruptions() {}\nfn invalidation() {}\nfn descendants() {}\nfn interactive() {}\nfn consistent() {}\nfn persistent() {}\nfn regression() {}\nfn documentation() {}\nfn validators() {}\nfn accessors() {}\nfn statistics() {}\nfn transmitted() {}\nfn keyframes() {}\nfn redis() {}\nfn openapi() {}\nfn varint() {}\nfn rustup() {}\n",
        &[],
    );
    scan(
        "atlas.rs",
        "fn haspending() {}\nfn isbusy() {}\nfn maxage() {}\nfn readback() {}\nfn inflight() {}\nfn workdir() {}\nfn keyfile() {}\nstruct Gate { phase: bool }\n",
        &[
            "atlas.rs:1:4 word haspending",
            "atlas.rs:2:4 word isbusy",
            "atlas.rs:3:4 word maxage",
            "atlas.rs:4:4 word readback",
            "atlas.rs:5:4 word inflight",
            "atlas.rs:6:4 word workdir",
            "atlas.rs:7:4 word keyfile",
            "atlas.rs:8:15 word phase: name obscures a boolean",
        ],
    );
}

#[test]
fn rust() {
    scan(
        "atlas.rs",
        "struct Pair { first: u8, second: u8 }
struct Args { item: u8 }
struct Frame { data: [usize; 4], count: bool }
pub fn tok() {}
fn valid(item: &mut u8) { *item = 1; }
fn size() -> bool { true }
pub struct Page { tok: u8, pub idx: u8 }
pub use ext::node as op;
pub trait Service { fn tok(); }
",
        &[
            "atlas.rs:1:8 word Pair: vague or positional type name",
            "atlas.rs:1:15 word first: ordinal field name",
            "atlas.rs:1:26 word second: ordinal field name",
            "atlas.rs:2:8 word Args: vague or positional type name",
            "atlas.rs:3:16 word data: name obscures a raw integer array",
            "atlas.rs:3:34 word count: name obscures a boolean",
            "atlas.rs:4:8 word tok: draft name in an exposed declaration",
            "atlas.rs:5:4 word valid: adjective names a mutating command",
            "atlas.rs:6:4 word size: name obscures a boolean",
            "atlas.rs:7:32 word idx: draft name in an exposed declaration",
            "atlas.rs:8:22 word op: draft name in an exposed declaration",
            "atlas.rs:9:24 word tok: draft name in an exposed declaration",
        ],
    );
}

#[test]
fn typescript() {
    scan(
        "atlas.ts",
        "export interface Types {}
type Triple = [number, number, number];
interface Screen { first: number; count: boolean }
export function op() {}
export class View { public tok() {} }
const mode: boolean = false;
export { node as idx } from 'ext';
export class Log { idx = 0; private tok = 0; protected buf = 0; #op = 0; }
",
        &[
            "atlas.ts:1:18 word Types: vague interface name",
            "atlas.ts:2:6 word Triple: vague or positional type name",
            "atlas.ts:3:20 word first: ordinal field name",
            "atlas.ts:3:35 word count: name obscures a boolean",
            "atlas.ts:4:17 word op: draft name in an exposed declaration",
            "atlas.ts:5:28 word tok: draft name in an exposed declaration",
            "atlas.ts:6:7 word mode: name obscures a boolean",
            "atlas.ts:7:18 word idx: draft name in an exposed declaration",
            "atlas.ts:8:20 word idx: draft name in an exposed declaration",
        ],
    );
}

#[test]
fn javascript() {
    scan(
        "atlas.js",
        "class Helper {}
class Quad {}
class Frame { first = 1; }
export const tok = 1;
",
        &[
            "atlas.js:1:7 word Helper: placeholder name",
            "atlas.js:2:7 word Quad: vague or positional type name",
            "atlas.js:3:15 word first: ordinal field name",
            "atlas.js:4:14 word tok: draft name in an exposed declaration",
        ],
    );
}

#[test]
fn python() {
    scan(
        "atlas.py",
        "class Pair:
    first: int
    count: bool
class Helper:
    pass
class Params:
    pass
def mode() -> bool:
    return False
",
        &[
            "atlas.py:1:7 word Pair: vague or positional type name",
            "atlas.py:2:5 word first: ordinal field name",
            "atlas.py:3:5 word count: name obscures a boolean",
            "atlas.py:4:7 word Helper: placeholder name",
            "atlas.py:6:7 word Params: vague or positional type name",
            "atlas.py:8:5 word mode: name obscures a boolean",
        ],
    );
}

#[test]
fn domains() {
    scan(
        "atlas.rs",
        "use ext::helper;
pub struct State { tok: u8, data: Vec<u64>, count: usize }
struct Input { span: u64 }
struct Output { lock: u8 }
enum Progress { Ready }
enum Shape { Pair(u8, u8) }
pub(crate) fn tok() {}
fn ready(item: &mut u8) -> bool { *item == 0 }
fn valid(item: &u8) { check(item); }
fn from() -> u8 { 1 }
fn span() {}
fn lock() {}
unsafe extern \"C\" { fn manager(); }
impl ext::Contract for State { fn helper(&self) { let op = 1; } }
",
        &[],
    );
    scan(
        "atlas.ts",
        "import { helper } from 'ext';
export { manager } from 'ext';
declare interface Context { 'first': number; \"helper\"(): void }
interface Input { data: number[]; count: number }
type Output = { index: number };
class State { override helper() { const op = 1; } }
class Progress { span = 0; }
const routes = { \"helper\"() { const idx = 1; }, manager: 1 };
function first() {}
function lock() {}
const mode: boolean | number = 1;
",
        &[],
    );
    scan(
        "atlas.js",
        "import { helper } from 'ext';
export class State { override helper() { const src = 1; } }
class Input {}
class Output {}
class Progress {}
const routes = { 'manager': () => {}, helper: 1 };
const count = false;
function lock() {}
",
        &[],
    );
    scan(
        "atlas.py",
        "from ext import helper
class State(Base):
    data: list[int]
    count: int
    @override
    def manager(self):
        tmp = 1
        return tmp
class Input:
    pass
class Output:
    pass
class Progress:
    pass
def first():
    return True
def lock():
    return None
",
        &[],
    );
}

#[test]
fn ownership() {
    scan(
        "atlas.rs",
        "impl ext::Contract for State { fn helper(&self) { let todo = 1; } }\n",
        &["atlas.rs:1:55 word todo: placeholder name"],
    );
    scan(
        "atlas.ts",
        "const routes = { 'helper'() { const todo = 1; } };\n",
        &["atlas.ts:1:37 word todo: placeholder name"],
    );
    scan(
        "atlas.py",
        "class State(Base):\n    @override\n    def manager(self):\n        todo = 1\n",
        &["atlas.py:4:9 word todo: placeholder name"],
    );
}

#[test]
fn vocabulary() {
    for word in ["UTIL", "Pair", "idx", "args", "params", "state", "_tok"] {
        assert!(kernel::lexicon::refused(word), "{word}");
    }
    for word in [
        "input", "output", "progress", "span", "lock", "slice", "seal",
    ] {
        assert!(!kernel::lexicon::refused(word), "{word}");
    }
}
