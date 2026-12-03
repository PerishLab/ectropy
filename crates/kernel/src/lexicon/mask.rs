use grammar::{Role, Roles};

const PATH: u16 = Roles::bit(Role::Path);
const NOMINAL: u16 = Roles::bit(Role::Nominal);
const INTERFACE: u16 = Roles::bit(Role::Interface);
const EXPOSED: u16 = Roles::bit(Role::Exposed);
const FIELD: u16 = Roles::bit(Role::Field);
const FLAG: u16 = Roles::bit(Role::Flag);
const RAW: u16 = Roles::bit(Role::Raw);
const COMMAND: u16 = Roles::bit(Role::Command);

const SHELF: u16 = PATH | NOMINAL | INTERFACE;
const DRAFT: u16 = SHELF | EXPOSED;
const ADJECTIVE: u16 = SHELF | COMMAND;
const ALL: u16 = u16::MAX;

pub fn refused(name: &str) -> bool {
    mask(name) != 0
}

pub(crate) fn refusal(name: &str, roles: Roles) -> Option<&'static str> {
    if roles.has(Role::Adopted) {
        return None;
    }
    let bits = mask(name);
    if bits == ALL {
        return Some("placeholder name");
    }
    [
        (Role::Path, "drawer or draft name in a path"),
        (Role::Nominal, "vague or positional type name"),
        (Role::Interface, "vague interface name"),
        (Role::Exposed, "draft name in an exposed declaration"),
        (Role::Field, "ordinal field name"),
        (Role::Flag, "name obscures a boolean"),
        (Role::Raw, "name obscures a raw integer array"),
        (Role::Command, "adjective names a mutating command"),
    ]
    .into_iter()
    .find(|(role, _)| roles.has(*role) && bits & Roles::bit(*role) != 0)
    .map(|(_, note)| note)
}

fn mask(name: &str) -> u16 {
    let name = name.trim_matches('_');
    if !(2..=12).contains(&name.len()) {
        return 0;
    }
    match name.to_ascii_lowercase().as_str() {
        "util" | "utils" | "helper" | "helpers" | "manager" | "managers" | "handler"
        | "handlers" | "processor" | "processors" | "misc" | "todo" | "fixme" => ALL,
        "legacy" | "types" | "thing" | "things" | "common" | "contexts" | "by" | "at" | "on"
        | "of" | "to" | "per" | "via" | "from" | "into" | "with" | "onto" | "under" | "without" => {
            SHELF
        }
        "context" | "info" => SHELF | RAW,
        "object" | "objects" => NOMINAL | INTERFACE,
        "pair" | "triple" | "quad" | "purge" | "drain" | "delete" | "remove" | "unlink"
        | "append" | "insert" | "mutate" | "assign" | "destroy" | "allocate" | "overwrite" => {
            NOMINAL
        }
        "src" => DRAFT & !PATH,
        "ok" | "op" | "buf" | "cur" | "idx" | "pos" | "off" | "dst" | "acc" | "res" | "ret"
        | "got" | "hit" | "bad" | "tok" | "tab" | "sig" | "hdr" | "cmd" | "exp" | "imp" | "sym"
        | "sec" | "seg" | "val" | "arg" | "num" | "str" | "ptr" | "blk" | "loc" | "tmp"
        | "dest" | "rets" | "toks" | "cmds" | "exps" | "imps" | "syms" | "segs" | "decl"
        | "expr" | "stmt" | "vals" | "args" | "temp" | "sects" | "params" => DRAFT,
        "bare" | "same" | "safe" | "valid" | "ready" | "dirty" | "stale" | "alive" | "legal"
        | "equal" | "known" | "strict" | "unsafe" | "needed" | "absent" | "invalid" | "illegal"
        | "mutable" | "unknown" | "present" | "healthy" | "corrupt" | "explicit" | "implicit"
        | "nonempty" | "optional" | "immutable" | "reachable" | "mandatory" | "unreachable" => {
            ADJECTIVE
        }
        "first" | "second" | "third" => FIELD,
        "mode" | "kind" | "form" | "rule" | "role" | "size" | "phase" | "stage" | "count"
        | "width" | "depth" | "index" | "limit" | "quota" | "arity" | "level" | "radix"
        | "status" | "length" | "height" | "offset" | "budget" | "version" | "capacity" => FLAG,
        "state" => FLAG | RAW,
        "data" => RAW,
        _ => 0,
    }
}
