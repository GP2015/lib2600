use crate::build_src::cpu::{
    cycles::effect::{IsReg, bit::val::BitVal},
    instr::Flag,
};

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

impl IsReg<BitVal> for BitReg {}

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
