use super::{Env, LIMITS, Mock, bundle, channel, invoke, publish, put, text};
use std::collections::BTreeMap;

#[test]
fn overlay() {
    let (listener, source) = Mock::open();
    let mut routes = BTreeMap::new();
    let pointer = publish(&mut routes, &source, &bundle("v0.164.0", LIMITS));
    channel(&mut routes, &pointer);
    let _server = Mock::start(listener, routes);
    let home = tempfile::tempdir().expect("home");
    let root = tempfile::tempdir().expect("root");
    let env = Env {
        home: home.path(),
        source: Some(&source),
        config: None,
        mark: None,
    };
    let arg = root.path().to_str().expect("path");
    put(
        root.path(),
        "plumb.toml",
        "[identity]\nns = 'probe'\n[ectropy]\nterms = ['qzarn', 'qzex']\n",
    );
    put(
        root.path(),
        "crates/lib/src/main.rs",
        "mod atlas;\nuse atlas::Qzarn;\nfn main() { let qzex: Qzarn = Qzarn; let _ = qzex; }\n",
    );
    put(
        root.path(),
        "crates/lib/src/atlas.rs",
        "pub struct Qzarn;\n",
    );
    let output = invoke(&env, &[arg]);
    assert!(
        output.status.success(),
        "{}{}",
        text(&output.stdout),
        text(&output.stderr)
    );
    assert_eq!(text(&output.stdout), "clean\n");

    put(
        root.path(),
        "crates/lib/src/plumb.toml",
        "[ectropy]\nterms = ['helper']\n",
    );
    put(
        root.path(),
        "crates/lib/src/atlas.rs",
        "use outside::Qzarn;\n",
    );
    let output = invoke(&env, &[arg]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = text(&output.stdout);
    assert!(
        stdout.contains("plumb.toml word unused term `qzarn`"),
        "{stdout}"
    );
    assert!(stdout.contains("by law: word=1\n"), "{stdout}");

    put(root.path(), "plumb.toml", "[ectropy]\nterms = ['helper']\n");
    let output = invoke(&env, &[arg]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("plumb.toml [ectropy]: term `helper` is reserved"));
}
