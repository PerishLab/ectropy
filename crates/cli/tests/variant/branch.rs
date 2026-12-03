use super::{Marks, agree, host, kinds, marks, read};

fn hit() -> Marks {
    vec![("block".to_string(), "depth over limit".to_string())]
}

fn count(path: &str, text: &str, kind: grammar::Kind) -> usize {
    fn walk(node: &kernel::Node, kind: grammar::Kind) -> usize {
        let own = usize::from(node.kind == kind);
        own + node.kids.iter().map(|kid| walk(kid, kind)).sum::<usize>()
    }
    let source = grammar::Source {
        path: path.to_string(),
        text: text.to_string(),
    };
    walk(&kernel::structure(&source), kind)
}

#[test]
fn rusts() {
    let clean = host("for x in xs { match x { Some(v) => { if *v > 0 { go(); } } None => {} } }");
    assert_eq!(marks(&clean), Marks::new());
    let deep = host(
        "for x in xs { match x { Some(v) => { if *v > 0 { if *v > 1 { go(); } } } None => {} } }",
    );
    assert_eq!(marks(&deep), hit());
    let extra = host("for x in xs { match x { Some(v) => { { if a { go(); } } } None => {} } }");
    assert_eq!(marks(&extra), hit());
    let shape = host("match v { Some(v) => Foo { a: 1 }, None => Foo { a: 0 } }");
    assert_eq!(marks(&shape), Marks::new());
    assert_eq!(kinds(&shape, grammar::Kind::Literal), 2);
    let closed = host("match v { Some(v) => |y| { if a { if b { go(); } } } }");
    assert_eq!(marks(&closed), hit());
    let bare = host("match v { Some(v) => if *v > 0 { go() }, None => 0 }");
    assert_eq!(marks(&bare), Marks::new());
    let held = host("match v { Some(v) => { go(); } None => {} }");
    let open = host("match v { Some(v) => go(), None => 0 }");
    assert_eq!(
        kinds(&held, grammar::Kind::Scope),
        kinds(&open, grammar::Kind::Scope)
    );
    let inner = host("match v { Some(v) => { { go(); } } }");
    assert_eq!(
        kinds(&inner, grammar::Kind::Scope),
        kinds(&held, grammar::Kind::Scope) + 1
    );
    let spell = "macro_rules! knot { ($($token:tt)*) => { 0 } }\n";
    let body = "for a in 0..1 { match a { _ => knot!(key => { if a == 0 { go(); } }) }; }";
    let comma = "for a in 0..1 { match a { _ => knot!(key, { if a == 0 { go(); } }) }; }";
    let arrowed = format!("{spell}{}", host(body));
    let listed = format!("{spell}{}", host(comma));
    assert_eq!(marks(&arrowed), hit());
    assert_eq!(marks(&listed), hit());
    assert_eq!(
        kinds(&arrowed, grammar::Kind::Scope),
        kinds(&listed, grammar::Kind::Scope)
    );
    let wraps = "pub fn host(a: bool, b: bool) -> u8 { loop { return match a { _ => (if a { if b { 1 } else { 2 } } else { 3 }) }; } }";
    let plain = "pub fn host(a: bool, b: bool) -> u8 { loop { return match a { _ => if a { if b { 1 } else { 2 } } else { 3 } }; } }";
    let cells = "pub fn host(a: bool, b: bool) -> [u8; 1] { loop { return match a { _ => [if a { if b { 1 } else { 2 } } else { 3 }] }; } }";
    let want = marks(plain);
    assert!(want.iter().any(|mark| mark.0 == "block"), "{want:?}");
    assert_eq!(marks(wraps), want);
    assert_eq!(marks(cells), want);
}

#[test]
fn scripts() {
    let deep = "if (a) { if (b) { go(); } }";
    for form in [
        format!("switch (a) {{ case 'a': {{ {deep} }} }}"),
        format!("switch (a) {{ case 'a': case 'b': {{ {deep} }} }}"),
        format!("switch (a) {{ case 'a': go(); break; default: {{ {deep} }} }}"),
    ] {
        let text = format!("export function host(a, b) {{ {form} }}");
        agree(&text, &Marks::new());
        agree(
            &format!("export function host(a, b) {{ if (a) {{ {form} }} }}"),
            &hit(),
        );
    }
    let extra = "export function host(a, b) { switch (a) { case 'a': { { if (a) { if (b) { go(); } } } } } }";
    agree(extra, &hit());
}

#[test]
fn pythons() {
    let clean = "def host(x, a, b):\n    match x:\n        case 1:\n            if a:\n                if b:\n                    go()\n        case 2:\n            go()\n";
    assert_eq!(read("host.py", clean), Marks::new());
    let deep = "def host(x, a, b):\n    match x:\n        case 1:\n            if a:\n                if b:\n                    if a:\n                        go()\n";
    assert_eq!(read("host.py", deep), hit());
    let nested = "def host(x, a):\n    match x:\n        case 1:\n            match a:\n                case 2:\n                    if a:\n                        go()\n";
    assert_eq!(read("host.py", nested), Marks::new());
    let inner = "def host(x, a, b):\n    match x:\n        case 1:\n            if a:\n                if b:\n                    go()\n";
    let open = "def host(x):\n    match x:\n        case 1: go()\n";
    assert_eq!(read("host.py", inner), Marks::new());
    assert_eq!(read("host.py", open), Marks::new());
    let renamed = "def host(a):\n    match a:\n        case 1: import os as alphaBeta\n";
    assert_eq!(
        read("host.py", renamed),
        vec![("word".to_string(), "alphaBeta".to_string())]
    );
    assert!(
        count("host.py", renamed, grammar::Kind::Item)
            > count("host.py", open, grammar::Kind::Item)
    );
    assert_eq!(
        count("host.py", renamed, grammar::Kind::Scope),
        count("host.py", open, grammar::Kind::Scope)
    );
}
