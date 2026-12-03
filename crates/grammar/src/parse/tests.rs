use crate::{Kind, Source, read};

fn measured(path: &str, text: &str) -> usize {
    read(&Source {
        path: path.into(),
        text: text.into(),
    })
    .1
}

#[test]
fn rust() {
    let text = "#![allow(dead_code)]\n\nuse one::two;\npub use three::{\n    five,\n    six,\n};\npub(crate) use seven::eight;\npub(super) mod apple;\nmod berry;\n#[arg(\n    long,\n)]\n#[inline] fn call() { println!(\"hello\"); }\nmod garden {\n    #![allow(unused)]\n    pub(in crate) use fruit::pear;\n    fn grow() {}\n}\n";
    assert_eq!(measured("lib.rs", text), 4);
    assert_eq!(
        measured("lib.rs", "#[inline]\npub use std::fmt; fn call() {}\n"),
        1
    );
}

#[test]
fn fields() {
    let text = "#[derive(Clone)]\nstruct Apple {\n    #[serde(\n        skip,\n    )]\n    seed: u8,\n}\nenum Tree {\n    #[cfg(test)]\n    Apple,\n    #[cfg(test)] Pear,\n}\n";
    assert_eq!(measured("lib.rs", text), 7);
    assert_eq!(measured("lib.rs", "fn call() {\n    vec![0];\n}\n"), 3);
    let text = "struct Apple(\n    #[column]\n    u8,\n);\nenum Tree {\n    Apple(\n        #[column]\n        u8,\n    ),\n}\n";
    assert_eq!(measured("lib.rs", text), 8);
}

#[test]
fn raw() {
    let text = "const TEXT: &str = r#\"\nuse fake::port;\n#[inline]\n   \n\"#;\n";
    assert_eq!(measured("lib.rs", text), 5);
    let text = "#[doc = r#\"\n   \nuse fake::port;\n\"#]\nfn call() {}\n";
    assert_eq!(measured("lib.rs", text), 5);
}

#[test]
fn web() {
    let text = "import {\n  tool,\n} from 'kit'\nimport 'side';\nexport {tool} from 'kit';\nexport *\n  from 'kit'\nexport * as kit from 'kit';\n\n@seal\nexport class Box {\n  @watch(\n    true,\n  )\n  @own value = 1;\n}\nexport {Box};\n";
    assert_eq!(measured("box.ts", text), 4);
    assert_eq!(measured("box.ts", "@seal class Box {}\n"), 1);
    assert_eq!(
        measured("box.ts", "import 'side'; const value = import('kit');\n"),
        1
    );
    assert_eq!(measured("box.js", "export * from 'kit';\n"), 0);
    assert_eq!(measured("box.ts", "import kit = require('kit');\n"), 0);
    assert_eq!(
        measured(
            "box.ts",
            "import type from 'kit';\nimport type Tool from 'kit';\n"
        ),
        0
    );
    assert_eq!(
        measured(
            "box.svelte",
            "<script lang=\"ts\">\nimport 'side'\nexport * from 'kit'\nlet value = 1;\n</script>\n<p>import 'markup';</p>\n"
        ),
        4
    );
}

#[test]
fn python() {
    let text = "import os, sys\nfrom . import (\n    fruit as pear,\n    tool,\n)\nfrom ..core import *\n\n@watch(\n    True,\n)\n@seal\ndef call():\n    import math;\n    return 1\n";
    assert_eq!(measured("lib.py", text), 2);
    assert_eq!(measured("lib.py", "import os; print(os)\n"), 1);
    assert_eq!(measured("lib.py", "import os; import sys;\n"), 0);
    assert_eq!(measured("lib.py", "@alone\n"), 1);
}

#[test]
fn literals() {
    let text = "text = '''\nfrom fake import fruit\n@seal\n\n'''\n\n";
    assert_eq!(measured("lib.py", text), 5);
    let text = "const text = `\nimport 'fake'\n\n${value}\nexport * from 'fake'\n\n`;\n";
    assert_eq!(measured("lib.ts", text), 7);
}

#[test]
fn comments() {
    assert_eq!(
        measured(
            "lib.rs",
            "use std::{\n    /* use fake; */\n    fmt,\n}; // wiring\n/*\n#[inline]\n\n*/\n"
        ),
        5
    );
    assert_eq!(measured("lib.py", "import os  # keep\n# @decorator\n"), 2);
    assert_eq!(measured("lib.ts", "/*\nimport 'fake'\n*/\n"), 3);
}

#[test]
fn gaps() {
    let text = "#[arg(\n    long,\n";
    let source = Source {
        path: "lib.rs".into(),
        text: text.into(),
    };
    let (node, lines) = read(&source);
    assert_eq!(lines, 2);
    assert!(node.kids.iter().any(|child| child.kind == Kind::Loose));
    assert_eq!(measured("lib.rs", "use fake\n"), 1);
    assert_eq!(measured("lib.ts", "export * from\n"), 1);
    assert_eq!(measured("lib.py", "@seal\n$\n"), 2);
}

#[test]
fn blank() {
    let text = " \r\nfn call() {\r\n\t\r\n}\r\n\u{2003}\r\n";
    assert_eq!(
        measured("lib.rs", text),
        measured("lib.rs", "fn call() {\n}\n")
    );
    assert_eq!(measured("lib.rs", ""), 0);
}

#[test]
fn opaque() {
    let text = "const TEXT: &str = r#########\"\nuse fake::port;\n\n#[inline]\n\"#########;\n";
    assert_eq!(measured("lib.rs", text), 5);
    let text = "/* outer /* nested */\nuse fake::port;\n#[inline]\n*/\n";
    assert_eq!(measured("lib.rs", text), 4);
    let text = "text = '''\n\\'''\nimport fake\n\n'''\n";
    assert_eq!(measured("lib.py", text), 5);
}

#[test]
fn recovery() {
    assert_eq!(
        measured("lib.rs", "(\nuse fake::port;\n)\nuse real::port;\n"),
        3
    );
    assert_eq!(measured("lib.rs", "#[arg(\nuse fake::port;\n"), 2);
    assert_eq!(measured("lib.rs", "/*\nuse fake::port;\n"), 2);
    assert_eq!(measured("lib.py", "value = '''\nimport fake\n"), 2);
    assert_eq!(measured("lib.ts", "/*\nimport 'fake'\n"), 2);
    assert_eq!(measured("lib.ts", "const text = `\nimport 'fake'\n"), 2);
}
