use super::{Seat, run, text};
use std::fs;
use std::process::Output;

const ROOT: &str = "ectropy.toml";

fn scan(seat: &Seat) -> Output {
    run(&[seat.path().to_str().expect("path")])
}

#[test]
fn quota() {
    let seat = Seat::new();
    let words: Vec<_> = ('a'..='u').map(|glyph| format!("qzx{glyph}")).collect();
    let source: String = words[..20]
        .iter()
        .map(|term| format!("fn {term}() {{}}\n"))
        .collect();
    fs::write(seat.path().join("book.rs"), source).expect("source");
    fs::write(
        seat.path().join(ROOT),
        format!("terms = {:?}\n", &words[..20]),
    )
    .expect("config");
    let output = scan(&seat);
    assert!(
        output.status.success(),
        "{}{}",
        text(&output.stdout),
        text(&output.stderr)
    );
    assert_eq!(text(&output.stdout), "clean\n");

    fs::write(seat.path().join(ROOT), format!("terms = {words:?}\n")).expect("config");
    let output = scan(&seat);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("terms has 21 entries; maximum is 20"));
}

#[test]
fn declarations() {
    let seat = Seat::new();
    for (terms, note) in [
        ("['qzarn', 'qzarn']", "duplicate term `qzarn`"),
        ("['config']", "`config` is built into"),
        ("['delivery']", "`delivery` is built into"),
        ("['huffman']", "`huffman` is built into"),
        ("['distances']", "`distances` is built into"),
        ("['mappings']", "`mappings` is built into"),
        ("['violations']", "`violations` is built into"),
        ("['generators']", "`generators` is built into"),
        ("['descendants']", "`descendants` is built into"),
        ("['backend']", "`backend` is built into"),
        ("['redis']", "`redis` is built into"),
        ("['inodes']", "`inodes` is built into"),
        ("['uint']", "`uint` is built into"),
        ("['idx']", "`idx` is reserved by a word role"),
        ("['manager']", "`manager` is reserved by a word role"),
        ("['ready']", "`ready` is reserved by a word role"),
        ("['filename']", "`filename` is a compound word"),
        ("['maxage']", "`maxage` is a compound word"),
        ("['readback']", "`readback` is a compound word"),
        ("['workdir']", "`workdir` is a compound word"),
        ("['qzarncode', 'qzarn']", "`qzarncode` is a compound word"),
        ("['qz_arn']", "lowercase ASCII letters"),
        ("['qz-arn']", "lowercase ASCII letters"),
        ("['Qzarn']", "lowercase ASCII letters"),
        ("['żarn']", "lowercase ASCII letters"),
        ("['q']", "lowercase ASCII letters"),
        (
            "['qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq']",
            "lowercase ASCII letters",
        ),
    ] {
        fs::write(seat.path().join(ROOT), format!("terms = {terms}\n")).expect("config");
        let output = scan(&seat);
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{terms}: {stderr}");
        assert!(
            stderr.contains(ROOT) && stderr.contains(note),
            "{terms}: {stderr}"
        );
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn splits() {
    let seat = Seat::new();
    fs::write(
        seat.path().join("qzarncode.rs"),
        "struct Qzarn;\nfn qzarncode() {}\nfn qzx() {}\n",
    )
    .expect("source");
    let output = scan(&seat);
    assert_eq!(text(&output.stdout), "clean\n");
    assert!(output.status.success());

    fs::write(seat.path().join(ROOT), "terms = ['qzarn']\n").expect("config");
    let output = scan(&seat);
    let stdout = text(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("qzarncode.rs word qzarncode"), "{stdout}");
    assert!(
        stdout.contains("qzarncode.rs:2:4 word qzarncode"),
        "{stdout}"
    );
    assert!(stdout.contains("by law: word=2\n"), "{stdout}");
}

#[test]
fn ownership() {
    let seat = Seat::new();
    fs::write(
        seat.path().join(ROOT),
        "terms = ['qzarn', 'qzex']\n[scan]\nexclude = ['skip/**']\n[comment]\nallow = true\n",
    )
    .expect("config");
    let skip = seat.path().join("skip");
    fs::create_dir(&skip).expect("dir");
    fs::write(skip.join("qzarn.rs"), "fn qzex() {}\n").expect("excluded source");
    fs::write(
        seat.path().join("atlas.rs"),
        "use ext::qzarn;\nunsafe extern \"C\" { fn qzex(); }\nfn call() { qzarn(); }\n// qzarn qzex\n",
    )
    .expect("rust");
    fs::write(
        seat.path().join("atlas.ts"),
        "export { qzarn } from 'ext';\ndeclare interface Qzex { 'qzarn'(): void }\nconst text = 'qzex';\n",
    )
    .expect("typescript");
    let output = scan(&seat);
    let stdout = text(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains("ectropy.toml word unused term `qzarn`"),
        "{stdout}"
    );
    assert!(
        stdout.contains("ectropy.toml word unused term `qzex`"),
        "{stdout}"
    );
    assert!(stdout.contains("by law: word=2\n"), "{stdout}");

    fs::write(seat.path().join("alias.rs"), "use ext::item as qzarn;\n").expect("alias");
    fs::write(seat.path().join("qzex.rs"), "fn run() {}\n").expect("path atom");
    let output = scan(&seat);
    assert!(
        output.status.success(),
        "{}{}",
        text(&output.stdout),
        text(&output.stderr)
    );
    assert_eq!(text(&output.stdout), "clean\n");
}
