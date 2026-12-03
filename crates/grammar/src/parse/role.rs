use crate::{Cst, Kind, Role};

pub(super) fn word(tag: &str) -> Option<Role> {
    Some(match tag {
        "module" => Role::Path,
        "nominal" => Role::Nominal,
        "interface" => Role::Interface,
        "flag" => Role::Flag,
        "raw" => Role::Raw,
        "command" => Role::Command,
        "adopted" => Role::Adopted,
        _ => return None,
    })
}

pub(super) fn decorate(tag: &str, kids: &mut [Cst]) {
    match tag {
        "property" => paint(kids, Role::Field),
        "public" => paint(kids, Role::Exposed),
        "exposed" => expose(kids, true),
        "visible" => expose(kids, false),
        "surface" => {
            expose(kids, true);
            for item in items(kids) {
                expose(&mut item.kids, true);
            }
        }
        "hidden" => {
            for item in items(kids) {
                paint(&mut item.kids, Role::Restricted);
            }
        }
        _ => {}
    }
}

fn paint(kids: &mut [Cst], role: Role) {
    for kid in kids.iter_mut().filter(|kid| kid.kind == Kind::Word) {
        kid.roles.add(role);
    }
}

fn expose(kids: &mut [Cst], fields: bool) {
    for item in items(kids) {
        let contract = !fields && item.kids.iter().any(|kid| kid.roles.has(Role::Interface));
        if contract {
            expose(&mut item.kids, true);
        }
        for word in item.kids.iter_mut().filter(|kid| kid.kind == Kind::Word) {
            if (fields || !word.roles.has(Role::Field)) && !word.roles.has(Role::Restricted) {
                word.roles.add(Role::Exposed);
            }
        }
    }
}

fn items(kids: &mut [Cst]) -> impl Iterator<Item = &mut Cst> {
    kids.iter_mut().filter(|kid| kid.kind == Kind::Item)
}
