use crate::build_src::cpu::{
    cycle::{
        SubInstr,
        byte::{ByteReg, ByteVal},
        sub_instr::IsSubInstr,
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
    Reg(BitReg),
    RegModif(BitReg, !),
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

impl IsSubInstr for BitInstr {
    type Reg = BitReg;
    type Val = BitVal;
    type Modif = !;

    fn new(reg: Self::Reg, val: Self::Val) -> Self {
        Self { reg, val }
    }

    fn modif(reg: Self::Reg, modif: Self::Modif) -> Self {
        Self {
            reg,
            val: Self::Val::RegModif(reg, modif),
        }
    }

    fn into_sub(self) -> SubInstr {
        SubInstr::Bit(self)
    }
}
