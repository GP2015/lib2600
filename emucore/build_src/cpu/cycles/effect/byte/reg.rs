use crate::build_src::cpu::{
    cycles::effect::{IsReg, byte::val::ByteVal},
    instr::InstrReg,
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ByteReg {
    Hold0,
    Hold1,
    Db,
    Pch,
    Pcl,
    Sp,
    Acc,
    X,
    Y,
    Sr,
}

impl IsReg<ByteVal> for ByteReg {}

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
