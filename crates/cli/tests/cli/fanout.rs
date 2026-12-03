use super::{Seat, run, text};
use std::fs;

impl Seat {
    fn put(&self, path: &str) {
        let path = self.path().join(path);
        fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
        fs::write(path, "").expect("write source");
    }

    fn fill(&self, dir: &str, count: usize) {
        for index in 0..count {
            self.put(&format!("{dir}/child{index}.rs"));
        }
    }

    fn clean(&self) {
        let output = run(&[self.path().to_str().expect("path")]);
        assert_eq!(text(&output.stdout), "clean\n");
        assert!(output.status.success(), "{}", text(&output.stderr));
    }

    fn overflow(&self, dir: &str) {
        let output = run(&[self.path().to_str().expect("path")]);
        let stdout = text(&output.stdout);
        assert_eq!(output.status.code(), Some(1), "{stdout}");
        assert!(
            stdout.contains(&format!("{dir} fanout fanout 11 over limit 10;")),
            "{stdout}"
        );
        assert!(stdout.contains("by law: fanout=1\n"), "{stdout}");
    }
}

#[test]
fn entries() {
    let seat = Seat::new();
    seat.fill("src", 10);
    for entry in [
        "mod.rs",
        "lib.rs",
        "main.rs",
        "index.ts",
        "index.mts",
        "index.cts",
        "index.tsx",
        "index.js",
        "index.mjs",
        "index.cjs",
        "index.jsx",
        "__init__.py",
    ] {
        seat.put(&format!("src/{entry}"));
    }
    seat.clean();
    seat.put("src/extra.rs");
    seat.overflow("src");
}

#[test]
fn directories() {
    for name in ["mod", "index", "mod.rs"] {
        let seat = Seat::new();
        seat.fill("src", 10);
        seat.put(&format!("src/{name}/mod.rs"));
        seat.overflow("src");
    }
}

#[test]
fn facade() {
    for dir in ["src", "tests/group"] {
        let seat = Seat::new();
        seat.fill(dir, 9);
        seat.put(&format!("{dir}/vessel.rs"));
        seat.put(&format!("{dir}/vessel/part.rs"));
        seat.clean();
        seat.put(&format!("{dir}/extra.rs"));
        seat.overflow(dir);
    }
}

#[test]
fn integration() {
    for dir in ["tests", "member/tests"] {
        let seat = Seat::new();
        seat.fill(dir, 9);
        seat.put(&format!("{dir}/vessel.rs"));
        seat.put(&format!("{dir}/vessel/part.rs"));
        seat.overflow(dir);
    }
}

#[test]
fn foreign() {
    for extension in ["ts", "py", "svelte"] {
        let seat = Seat::new();
        seat.fill("src", 9);
        seat.put(&format!("src/vessel.{extension}"));
        seat.put("src/vessel/part.rs");
        seat.overflow("src");
    }
}

#[test]
fn siblings() {
    let seat = Seat::new();
    seat.fill("src", 9);
    seat.put("src/vessel.ts");
    seat.put("src/vessel.svelte");
    seat.overflow("src");
}

#[test]
fn suffix() {
    let seat = Seat::new();
    seat.fill("src", 9);
    seat.put("src/vessel.rs/part.rs");
    seat.put("src/vessel/part.rs");
    seat.overflow("src");
}
