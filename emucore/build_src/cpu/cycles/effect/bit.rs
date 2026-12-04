use crate::build_src::cpu::{
    cycles::effect::{
        Effect, IsEffect,
        byte::{ByteReg, ByteVal},
    },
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
    AslCarry(ByteReg),
    LsrCarry(ByteReg),
    RolCarry(ByteReg),
    RorCarry(ByteReg),
    AdcCarry(ByteReg, BitReg),
    SbcCarry(ByteReg, BitReg),
    CheckN(ByteVal),
    CheckZ(ByteVal),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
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
