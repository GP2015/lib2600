use crate::build_src::cpu::{
    cycle::{SubInstr, bit::BitReg, sub_instr::IsSubInstr},
    instr::InstrReg,
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ByteReg {
    Hold0,
    Hold1,
    Hold2,
    Db,
    Pch,
    Pcl,
    Sp,
    Acc,
    X,
    Y,
    Sr,
}

impl From<InstrReg> for ByteReg {
    fn from(instr_reg: InstrReg) -> Self {
        match instr_reg {
            InstrReg::Acc => Self::Acc,
            InstrReg::X => Self::X,
            InstrReg::Y => Self::Y,
            InstrReg::Sp => Self::Sp,
            InstrReg::Sr => Self::Sr,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ByteModif {
    Inc,
    Dec,
    Asl,
    Lsr,
    Rol(BitReg),
    Ror(BitReg),
    And(ByteReg),
    Or(ByteReg),
    Eor(ByteReg),
    Adc(ByteReg, BitReg),
    Sbc(ByteReg, BitReg),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ByteVal {
    Lit(usize),
    Reg(ByteReg),
    RegModif(ByteReg, ByteModif),
    SrWithB(bool),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ByteInstr {
    pub reg: ByteReg,
    pub val: ByteVal,
}

impl IsSubInstr for ByteInstr {
    type Reg = ByteReg;
    type Val = ByteVal;
    type Modif = ByteModif;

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
        SubInstr::Byte(self)
    }
}
