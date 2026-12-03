mod fanout;
mod roles;
mod terms;
mod terrain;

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Seat(PathBuf);

impl Seat {
    fn new() -> Self {
        let name = format!(
            "ectropy-cli-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).expect("create temp root");
        fs::write(path.join("ectropy.toml"), "").expect("write empty config");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove temp root");
    }
}

fn command() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ectropy"));
    cmd.env_remove("PLUMB_CONFIGURATION")
        .env_remove("PLUMB_DEPOT_MARK")
        .env_remove("PLUMB_RULES_SOURCE");
    cmd
}

fn run(args: &[&str]) -> Output {
    command().args(args).output().expect("run ectropy")
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("utf8")
}

#[test]
fn malformed() {
    let seat = Seat::new();
    fs::write(seat.path().join("ectropy.toml"), "[limit\n").expect("write config");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("cannot parse"));
    assert!(!text(&output.stdout).contains("clean"));
}

#[test]
fn unreadable() {
    let seat = Seat::new();
    fs::write(seat.path().join("fault.rs"), [0xff, 0xfe]).expect("write source");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("cannot read"));
    assert!(!text(&output.stdout).contains("clean"));
}

#[test]
fn empty() {
    let seat = Seat::new();
    fs::write(
        seat.path().join("ectropy.toml"),
        "[scan]\ninclude = []\nexclude = []\n",
    )
    .expect("write config");
    fs::write(seat.path().join("fault.rs"), [0xff, 0xfe]).expect("write source");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).is_empty());
    let stdout = text(&output.stdout);
    assert!(stdout.contains("fault.rs coverage"), "{stdout}");
    assert!(stdout.contains("1 error"), "{stdout}");
}

#[test]
fn css() {
    let seat = Seat::new();
    fs::write(
        seat.path().join("ectropy.toml"),
        "[scan]\ninclude = [\"**/*.css\"]\n[[ban]]\nsyntax = \"style\"\npaths = [\"**/*.css\"]\n",
    )
    .expect("write config");
    fs::write(seat.path().join("app.css"), ".app { color: red; }\n").expect("write css");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stdout).contains(" ban style syntax banned"));
}

#[test]
fn svelte() {
    let seat = Seat::new();
    fs::write(
        seat.path().join("BadName.svelte"),
        "<script lang=\"ts\">let count = 0;</script><button>{count}</button>\n",
    )
    .expect("write svelte");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(stdout.contains("BadName.svelte"), "{stdout}");
    assert!(stdout.contains(" word BadName"), "{stdout}");
    assert!(!stdout.contains(" coverage "), "{stdout}");
}

#[test]
fn python() {
    let seat = Seat::new();
    fs::write(
        seat.path().join("vessel.py"),
        "def read_file(source):\n    return source\n",
    )
    .expect("write python");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(stdout.contains(" word read_file"), "{stdout}");
    assert!(!stdout.contains(" coverage "), "{stdout}");
}

#[test]
fn tuple() {
    let seat = Seat::new();
    fs::write(
        seat.path().join("row.py"),
        "def read():\n    return 1, 2, 3, 4\n",
    )
    .expect("write tuple");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(stdout.contains("row.py:2:5 tuple 4 positions"), "{stdout}");
}

#[test]
fn schema() {
    let seat = Seat::new();
    for name in ["a", "b", "c"] {
        fs::write(
            seat.path().join(format!("{name}.rs")),
            format!("struct {name} {{ one: u8, two: u8, three: u8, four: u8 }}\n"),
        )
        .expect("write schema");
    }
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(
        stdout.contains("a.rs:1:1 schema 3 records repeat 4 fields"),
        "{stdout}"
    );
}

#[test]
fn configured() {
    let seat = Seat::new();
    let source = seat.path().join("crates/lib/src");
    fs::create_dir_all(&source).expect("create source");
    fs::write(
        seat.path().join("ectropy.toml"),
        "[scan]\ninclude = [\"crates/**/*.rs\"]\n",
    )
    .expect("write config");
    fs::write(source.join("fault.rs"), "fn bad_name() {}\n").expect("write source");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stdout).contains("crates/lib/src/fault.rs:1:4 word bad_name"),
        "{}",
        text(&output.stdout)
    );
}

#[test]
fn error() {
    let seat = Seat::new();
    fs::write(seat.path().join("fault.rs"), "fn read_file() {}\n").expect("write source");
    let root = seat.path().to_str().expect("path");
    let output = run(&[root]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(stdout.contains(" word read_file"), "{stdout}");
    assert!(stdout.contains("1 error"), "{stdout}");
    assert!(stdout.contains("by law: word=1"), "{stdout}");
}

#[test]
fn coverage() {
    let seat = Seat::new();
    fs::write(seat.path().join("fault.rs"), "@\n").expect("write source");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(stdout.contains(" coverage unparsed region"), "{stdout}");
    assert!(stdout.contains("1 error"), "{stdout}");
}

#[test]
fn retired() {
    let strict = run(&["--strict", "."]);
    assert_eq!(strict.status.code(), Some(2));
    assert!(text(&strict.stderr).contains("unexpected argument '--strict'"));
    let debt = run(&["--debt", "."]);
    assert_eq!(debt.status.code(), Some(2));
    assert!(text(&debt.stderr).contains("unexpected argument '--debt'"));
    let help = run(&["--help"]);
    let stdout = text(&help.stdout);
    assert!(!stdout.contains("--strict"), "{stdout}");
    assert!(!stdout.contains("--debt"), "{stdout}");
}

#[test]
fn ordered() {
    let seat = Seat::new();
    fs::write(seat.path().join("z.rs"), "fn z() {}\n").expect("write z");
    fs::write(seat.path().join("a.rs"), "fn a() {}\n").expect("write a");
    let root = seat.path().to_str().expect("path");
    let first = run(&["shape", root]);
    let second = run(&["shape", root]);
    assert!(first.status.success());
    assert_eq!(first.stdout, second.stdout);
    let rows: Vec<serde_json::Value> = text(&first.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid json"))
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "a.rs");
    assert_eq!(rows[1]["path"], "z.rs");
}

#[test]
fn legacy() {
    let output = run(&["--json", "--vocabulary"]);
    assert_eq!(output.status.code(), Some(2));
}

#[cfg(unix)]
#[test]
fn symlink() {
    use std::os::unix::fs::symlink;

    let seat = Seat::new();
    let outside = Seat::new();
    fs::write(outside.path().join("fault.rs"), "fn bad_name() {}\n").expect("write source");
    symlink(outside.path(), seat.path().join("outside")).expect("link directory");
    let output = run(&[seat.path().to_str().expect("path")]);
    assert!(output.status.success());
    assert_eq!(text(&output.stdout), "clean\n");
}

#[test]
fn pipe() {
    let seat = Seat::new();
    for at in 0..1000 {
        fs::write(
            seat.path().join(format!("file{at}.rs")),
            format!("fn seat{at}() {{}}\n"),
        )
        .expect("write source");
    }
    let mut child = command()
        .args(["shape", seat.path().to_str().expect("path")])
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn ectropy");
    let stdout = child.stdout.take().expect("stdout");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    reader.read_line(&mut line).expect("read first line");
    drop(reader);
    let status = child.wait().expect("wait ectropy");
    assert!(status.success());
}
