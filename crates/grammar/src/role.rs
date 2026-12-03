#[derive(Clone, Copy)]
pub enum Role {
    Path,
    Nominal,
    Interface,
    Exposed,
    Field,
    Flag,
    Raw,
    Command,
    Adopted,
    Restricted,
}

#[derive(Clone, Copy, Default)]
pub struct Roles(u16);

impl Roles {
    pub const fn bit(role: Role) -> u16 {
        1 << role as u16
    }

    pub fn has(self, role: Role) -> bool {
        self.0 & Self::bit(role) != 0
    }

    pub fn add(&mut self, role: Role) {
        self.0 |= Self::bit(role);
    }
}
