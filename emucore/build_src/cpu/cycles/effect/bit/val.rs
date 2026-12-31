use crate::build_src::cpu::cycles::effect::{
    IsReg, IsVal,
    bit::reg::BitReg,
    byte::{reg::ByteReg, val::ByteVal},
};
use alloc::boxed::Box;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum FlagFromByte {
    NFrom,
    ZFrom,
    CFromAsl,
    CFromLsr,
    CFromRol,
    CFromRor,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FlagFromArith {
    CFromAdc,
    VFromAdc,
    CFromSbc,
    VFromSbc,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum BitVal {
    Lit(bool),
    Reg(BitReg),
    FlagFromByte {
        flag: FlagFromByte,
        byte: Box<ByteVal>,
    },
    FlagFromArith {
        flag: FlagFromArith,
        acc: Box<ByteVal>,
        db: Box<ByteVal>,
        c: Box<Self>,
        d: Box<Self>,
    },
}

impl BitVal {
    pub fn flag_from_arith(flag: FlagFromArith) -> Self {
        Self::FlagFromArith {
            flag,
            acc: ByteReg::Acc.val_box(),
            db: ByteReg::Db.val_box(),
            c: BitReg::C.val_box(),
            d: BitReg::D.val_box(),
        }
    }
}

impl IsVal<BitReg> for BitVal {}

impl From<BitReg> for BitVal {
    fn from(reg: BitReg) -> Self {
        Self::Reg(reg)
    }
}
