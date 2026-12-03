pub struct Law {
    pub name: &'static str,
    pub note: &'static str,
    pub exempt: bool,
}

pub const LAWS: &[Law] = &[
    Law {
        name: "ban",
        note: "banned syntax inside declared paths; narrow the ban itself",
        exempt: false,
    },
    Law {
        name: "block",
        note: "scope depth past the block limit",
        exempt: true,
    },
    Law {
        name: "burr",
        note: "a named underscore parameter accepted but unused",
        exempt: true,
    },
    Law {
        name: "combination",
        note: "a Boolean expression over more decision atoms than the limit",
        exempt: true,
    },
    Law {
        name: "comment",
        note: "a comment where policy disallows it",
        exempt: true,
    },
    Law {
        name: "coverage",
        note: "an unparsed region, or recognized source outside every scan include; a clean result cannot cover unread terrain",
        exempt: false,
    },
    Law {
        name: "dispatch",
        note: "adjacent equality branches repeating one subject against distinct literals",
        exempt: true,
    },
    Law {
        name: "exec",
        note: "an executable written in-process and made executable in one test function; use plumb::testing::executable or plumb::testing::link",
        exempt: true,
    },
    Law {
        name: "fanout",
        note: "a scanned directory with more children than the limit",
        exempt: true,
    },
    Law {
        name: "file",
        note: "a source file exceeding the structural line limit, skipping blanks outside multiline literals and lines containing only module wiring or metadata",
        exempt: true,
    },
    Law {
        name: "grant",
        note: "reserved syntax outside granted paths, or embed syntax inside test code; widen the grant itself",
        exempt: false,
    },
    Law {
        name: "ignore",
        note: "#[ignore] without a reason; write #[ignore = \"...\"]",
        exempt: true,
    },
    Law {
        name: "markup",
        note: "markup element depth past the markup limit",
        exempt: true,
    },
    Law {
        name: "param",
        note: "a function with more parameters than the limit",
        exempt: true,
    },
    Law {
        name: "path",
        note: "nesting past the path limit below the owning module root",
        exempt: true,
    },
    Law {
        name: "reach",
        note: "a relative path climbing into a src tree instead of naming the package",
        exempt: false,
    },
    Law {
        name: "receiver",
        note: "a fourth free function sharing one receiver in a file",
        exempt: true,
    },
    Law {
        name: "schema",
        note: "an exact four-or-wider record field set repeated more than the limit",
        exempt: true,
    },
    Law {
        name: "shadow",
        note: "a literal densely copied bare from one source root",
        exempt: true,
    },
    Law {
        name: "tempdir",
        note: "a temporary directory named only by a literal or in-process counter; use tempfile::tempdir()",
        exempt: true,
    },
    Law {
        name: "tuple",
        note: "a positional product with more positions than the limit",
        exempt: true,
    },
    Law {
        name: "word",
        note: "a compound name, a name disallowed in its path or declaration role, or an unused root term",
        exempt: false,
    },
];

pub fn find(name: &str) -> Option<&'static Law> {
    LAWS.iter().find(|law| law.name == name)
}
