use crate::build_src::cpu::cycles::effect::{
    IsReg, IsVal,
    bit::{reg::BitReg, val::BitVal},
    byte::reg::ByteReg,
};
use alloc::boxed::Box;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ByteEffect {
    Inc,
    Dec,
    Asl,
    Lsr,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ByteFlagEffect {
    Rol,
    Ror,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum BytePairEffect {
    And,
    Or,
    Eor,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ArithEffect {
    Adc,
    Sbc,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ByteVal {
    Reg(ByteReg),
    ByteEffect {
        effect: ByteEffect,
        val: Box<Self>,
    },
    ByteFlagEffect {
        effect: ByteFlagEffect,
        val: Box<Self>,
        flag: Box<BitVal>,
    },
    BytePairEffect {
        effect: BytePairEffect,
        vals: [Box<Self>; 2],
    },
    ArithEffect {
        effect: ArithEffect,
        val: Box<Self>,
        db: Box<Self>,
        c: Box<BitVal>,
        d: Box<BitVal>,
    },
}

impl ByteVal {
    pub fn rotate(effect: ByteFlagEffect, val: Self) -> Self {
        Self::ByteFlagEffect {
            effect,
            val: Box::new(val),
            flag: BitReg::C.val_box(),
        }
    }

    pub fn gate(effect: BytePairEffect) -> Self {
        Self::BytePairEffect {
            effect,
            vals: [ByteReg::Acc.val_box(), ByteReg::Db.val_box()],
        }
    }

    pub fn arith(effect: ArithEffect, val: Self) -> Self {
        Self::ArithEffect {
            effect,
            val: Box::new(val),
            db: ByteReg::Db.val_box(),
            c: BitReg::C.val_box(),
            d: BitReg::D.val_box(),
        }
    }
}

impl IsVal<ByteReg> for ByteVal {}

impl From<ByteReg> for ByteVal {
    fn from(reg: ByteReg) -> Self {
        Self::Reg(reg)
    }
}
