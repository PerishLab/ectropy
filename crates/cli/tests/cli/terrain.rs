use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

const RUST: &str = "[scan]\ninclude = [\"crates/**/*.rs\"]\n";

const SCRIPTS: [&str; 6] = ["js", "mjs", "cjs", "jsx", "mts", "cts"];

struct Seat(PathBuf);

impl Seat {
    fn new(config: &str) -> Self {
        let name = format!(
            "ectropy-terrain-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).expect("create temp root");
        let seat = Self(path);
        seat.put("ectropy.toml", config);
        seat.put("crates/a/src/lib.rs", "fn main() {}\n");
        seat
    }

    fn put(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
        fs::write(path, text).expect("write file");
    }

    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ectropy"))
            .arg(self.path())
            .env_remove("PLUMB_CONFIGURATION")
            .env_remove("PLUMB_DEPOT_MARK")
            .env_remove("PLUMB_RULES_SOURCE")
            .output()
            .expect("run ectropy")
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn outside() {
    let seat = Seat::new(RUST);
    seat.put("crates/a/x.ts", "let count = 0;\n");
    let output = seat.run();
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(
        stdout.contains("crates/a/x.ts coverage recognized source outside every scan include"),
        "{stdout}"
    );
    assert!(stdout.contains("1 error"), "{stdout}");
    assert!(stdout.contains("by law: coverage=1"), "{stdout}");
}

#[test]
fn control() {
    let seat = Seat::new(RUST);
    let output = seat.run();
    assert!(output.status.success());
    assert_eq!(text(&output.stdout), "clean\n");
}

#[test]
fn exclude() {
    let seat = Seat::new("[scan]\ninclude = [\"crates/**/*.rs\"]\nexclude = [\"crates/a/x.ts\"]\n");
    seat.put("crates/a/x.ts", "let count = 0;\n");
    assert_eq!(text(&seat.run().stdout), "clean\n");
}

#[test]
fn silent() {
    let seat = Seat::new(RUST);
    seat.put("crates/a/x.toml", "[a]\n");
    seat.put("crates/a/README.md", "# a\n");
    seat.put("AGENTS.md", "# agents\n");
    for dir in ["target", "node_modules", ".local", "dist"] {
        for extension in SCRIPTS.iter().chain(&["ts"]) {
            seat.put(&format!("crates/a/{dir}/x.{extension}"), "let count = 0;\n");
        }
    }
    assert_eq!(text(&seat.run().stdout), "clean\n");
}

#[test]
fn scripts() {
    let seat = Seat::new(RUST);
    for extension in SCRIPTS {
        seat.put(&format!("tools/x.{extension}"), "let count = 0;\n");
    }
    let output = seat.run();
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    for extension in SCRIPTS {
        let gap =
            format!("tools/x.{extension} coverage recognized source outside every scan include");
        assert!(stdout.contains(&gap), "{stdout}");
    }
    assert!(stdout.contains("by law: coverage=6"), "{stdout}");
}

#[test]
fn read() {
    let seat = Seat::new("");
    for extension in SCRIPTS {
        seat.put(
            &format!("tools/x.{extension}"),
            "export const alphaBeta = 0;\n",
        );
    }
    let output = seat.run();
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    for extension in SCRIPTS {
        assert!(
            stdout.contains(&format!("tools/x.{extension}:1:14 word alphaBeta")),
            "{stdout}"
        );
    }
    assert!(stdout.contains("by law: word=6"), "{stdout}");
}

#[test]
fn whole() {
    let seat = Seat::new("");
    seat.put("tools/x.ts", "let count = 0;\n");
    seat.put("crates/a/src/card.css", ".card {\n  color: red;\n}\n");
    assert_eq!(text(&seat.run().stdout), "clean\n");
}

#[test]
fn atoms() {
    let seat = Seat::new("");
    seat.put(
        "crates/a/src/typescript.rs",
        "fn metadata() {}\nfn distances() {}\nfn websocket() {}\nfn idx() {}\nfn zzqzx() {}\nfn onat() {}\nfn atongo() {}\nfn file2name() {}\n",
    );
    let output = seat.run();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text(&output.stdout), "clean\n");
}

#[test]
fn fused() {
    let seat = Seat::new("");
    let edge = format!("{}on", "cat".repeat(10));
    let over = "cat".repeat(11);
    seat.put(
        "src/keyfile/username.rs",
        &format!("fn oncat() {{}}\nfn pathcable() {{}}\nfn {edge}() {{}}\nfn {over}() {{}}\n"),
    );
    seat.put(
        "tools/view.ts",
        "export const incode = 1;\nexport const jsonpath = 2;\n",
    );
    seat.put(
        "tools/view.py",
        "def filldistancesstep():\n    return 1\n\ndef toolchain():\n    return 2\n\nfilename = 3\nfilepath = 4\n",
    );
    let output = seat.run();
    let stdout = text(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    for hit in [
        "username.rs word keyfile",
        "username.rs word username",
        "username.rs:1:4 word oncat",
        "username.rs:2:4 word pathcable",
        &format!("username.rs:3:4 word {edge}"),
        "view.py:1:5 word filldistancesstep",
        "view.py:4:5 word toolchain",
        "view.py:7:1 word filename",
        "view.py:8:1 word filepath",
        "view.ts:1:14 word incode",
        "view.ts:2:14 word jsonpath",
        "by law: word=11\n",
    ] {
        assert!(stdout.contains(hit), "{stdout}");
    }
    assert!(!stdout.contains(&over), "{stdout}");
}

#[test]
fn contracts() {
    let seat = Seat::new("");
    seat.put(
        "crates/a/src/lib.rs",
        "use host::filename;\nimpl Contract for Client { fn username(&self) {} }\nunsafe extern \"C\" { fn filepath(); }\n",
    );
    seat.put(
        "tools/view.ts",
        "import { filename } from 'host';\nconst config = { 'hascode'() {} };\n",
    );
    assert_eq!(text(&seat.run().stdout), "clean\n");

    seat.put(
        "crates/a/src/lib.rs",
        "use host::filename as keyfile;\nimpl Contract for Client { fn username(&self) { let hascode = 1; } }\n",
    );
    let output = seat.run();
    let stdout = text(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("word keyfile"), "{stdout}");
    assert!(stdout.contains("word hascode"), "{stdout}");
    assert!(stdout.contains("by law: word=2\n"), "{stdout}");
}

#[test]
fn boundary() {
    let seat = Seat::new(
        "[scan]\ninclude = [\"crates/**/*.rs\"]\n[[boundary]]\npaths = [\"crates/**\"]\nallow = [\"coverage\"]\nnote = \"probe\"\n",
    );
    seat.put("crates/a/x.ts", "let count = 0;\n");
    let output = seat.run();
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("admits no exemption"));
}

#[test]
fn retired() {
    for (config, expected) in [
        ("[vocabulary]\n", "unknown field"),
        (
            "[[vocabulary.term]]\nname = \"two_words\"\ndescription = \"valid\"\n",
            "unknown field",
        ),
        ("[word]\n", "unknown field"),
        ("[word]\nsingle = false\n", "unknown field"),
        ("[word]\nsingle = true\n", "unknown field"),
        (
            "[[boundary]]\npaths = [\"crates/**\"]\nallow = [\"word\"]\nnote = \"probe\"\n",
            "admits no exemption",
        ),
    ] {
        let seat = Seat::new(config);
        let output = seat.run();
        assert_eq!(output.status.code(), Some(2), "{config}");
        assert!(!text(&output.stdout).contains("clean"), "{config}");
        let stderr = text(&output.stderr);
        assert!(stderr.contains(expected), "{config}: {stderr}");
    }
}

#[test]
fn vocabulary() {
    let seat = Seat::new(RUST);
    seat.put("crates/a/src/lib.rs", "fn alpha() { let beta = 1; }\n");
    let output = Command::new(env!("CARGO_BIN_EXE_ectropy"))
        .args(["vocabulary", seat.path().to_str().expect("path")])
        .env_remove("PLUMB_CONFIGURATION")
        .env_remove("PLUMB_DEPOT_MARK")
        .env_remove("PLUMB_RULES_SOURCE")
        .output()
        .expect("run ectropy vocabulary");
    assert!(output.status.success(), "{}", text(&output.stderr));
    let stdout = text(&output.stdout);
    assert!(stdout.contains("alpha 1"), "{stdout}");
    assert!(stdout.contains("beta 1"), "{stdout}");
}

#[test]
fn length() {
    let seat = Seat::new("[limit]\nfile = 2\n");
    for (path, text) in [
        (
            "crates/a/src/lib.rs",
            "#![allow(dead_code)]\nuse std::fmt;\nmod fruit;\n\n#[arg(\n    long,\n)]\n#[inline] fn one() {}\n\nfn two() {}\n",
        ),
        (
            "tool.ts",
            "import 'kit';\nexport * from 'kit';\n\n@seal\nclass Box {}\nconst value = 1;\n",
        ),
        (
            "tool.py",
            "import os\nfrom fruit import (\n    pear,\n)\n\n@seal\ndef call():\n    return 1\n",
        ),
    ] {
        seat.put(path, text);
    }
    let output = seat.run();
    assert!(output.status.success(), "{}", text(&output.stdout));
    seat.put(
        "crates/a/src/lib.rs",
        "use std::fmt;\n\nconst TEXT: &str = r#\"\n\nuse fake::port;\n\"#;\n",
    );
    seat.put(
        "tool.ts",
        "import 'kit';\n@seal class Box {}\n// keep\nconst value = 1;\n",
    );
    seat.put(
        "tool.py",
        "import os\n@seal\ndef call():\n    return 1\n@lost\n",
    );
    let output = seat.run();
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    for entry in [
        "crates/a/src/lib.rs file length 4 over limit 2",
        "tool.ts file length 3 over limit 2",
        "tool.py file length 3 over limit 2",
        "tool.py:5:1 coverage unparsed region",
    ] {
        assert!(stdout.contains(entry), "{stdout}");
    }
}

#[test]
fn signature() {
    let seat = Seat::new("[limit]\nfile = 0\n");
    for source in ["fn foo {}", "fn foo ;"] {
        seat.put("crates/a/src/lib.rs", source);
        let output = seat.run();
        let stdout = text(&output.stdout);
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{source}: {stderr}");
        assert!(
            stdout.contains("crates/a/src/lib.rs:1:8 coverage unparsed region"),
            "{source}: {stdout}"
        );
        assert!(stdout.contains("file length 1 over limit 0"), "{stdout}");
    }
}
