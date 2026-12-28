use crate::build_src::cpu::{
    cycles::effect::{Effect, IsEffect, byte::ByteVal},
    instr::Flag,
};
use alloc::boxed::Box;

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

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum BitVal {
    Lit(bool),
    Reg(BitReg),
    AslCarry(Box<ByteVal>),
    LsrCarry(Box<ByteVal>),
    RolCarry(Box<ByteVal>),
    RorCarry(Box<ByteVal>),
    AdcCarry(Box<ByteVal>, Box<Self>),
    SbcCarry(Box<ByteVal>, Box<Self>),
    CheckN(Box<ByteVal>),
    CheckZ(Box<ByteVal>),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BitInstr {
    pub reg: BitReg,
    pub val: BitVal,
}

impl IsEffect for BitInstr {
    type Reg = BitReg;
    type Val = BitVal;
    type Modif = !;

    fn new(reg: Self::Reg, val: Self::Val) -> Self {
        Self { reg, val }
    }

    fn modif(_: Self::Reg, _: Self::Modif) -> Self {
        unreachable!()
    }

    fn into_sub(self) -> Effect {
        Effect::Bit(self)
    }
}
