use plumb::cookbook::Code;

pub const BLOCK: &str = "structure.block";
pub const BURR: &str = "structure.burr";
pub const COMBINATION: &str = "structure.combination";
pub const EMBED: &str = "structure.embed";
pub const FANOUT: &str = "structure.fanout";
pub const PARAM: &str = "structure.param";
pub const REACH: &str = "structure.reach";
pub const RECEIVER: &str = "structure.receiver";
pub const SCHEMA: &str = "structure.schema";
pub const SHADOW: &str = "structure.shadow";
pub const TUPLE: &str = "structure.tuple";
pub const WORD: &str = "structure.word";

pub const CODES: &[&str] = &[
    BLOCK,
    BURR,
    COMBINATION,
    EMBED,
    FANOUT,
    PARAM,
    REACH,
    RECEIVER,
    SCHEMA,
    SHADOW,
    TUPLE,
    WORD,
];

pub(crate) fn code(raw: &'static str) -> Code {
    assert!(CODES.contains(&raw), "undeclared recovery code");
    Code::new(raw).expect("valid recovery code")
}
