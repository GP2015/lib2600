use crate::build_src::cpu::{cycle::byte::ByteReg, instr::Flag};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BitReg {
    Rw,
    N,
    V,
    D,
    I,
    Z,
    C,
}

impl From<Flag> for BitReg {
    fn from(flag: Flag) -> Self {
        match flag {
            Flag::N => Self::N,
            Flag::V => Self::V,
            Flag::D => Self::D,
            Flag::I => Self::I,
            Flag::Z => Self::Z,
            Flag::C => Self::C,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BitVal {
    Lit(bool),
    Reg(BitReg),
    AslCarry(ByteReg),
    LsrCarry(ByteReg),
    RolCarry(ByteReg),
    RorCarry(ByteReg),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BitInstr {
    reg: BitReg,
    val: BitVal,
}

impl BitInstr {
    pub const fn new(reg: BitReg, val: BitVal) -> Self {
        Self { reg, val }
    }
}
