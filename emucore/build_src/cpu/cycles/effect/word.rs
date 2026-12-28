use crate::build_src::cpu::cycles::effect::{
    Effect, IsEffect,
    byte::{ByteReg, ByteVal},
};
use alloc::boxed::Box;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum WordReg {
    ByteExt(Box<ByteVal>),
    Ptr,
    Addr,
    Pc,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WordModif {
    Add(isize, bool),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum WordVal {
    Lit(usize),
    Reg(WordReg),
    RegModif(WordReg, WordModif),
}

impl WordVal {
    pub fn stack() -> Self {
        Self::RegModif(
            WordReg::ByteExt(Box::new(ByteVal::Reg(ByteReg::Sp))),
            WordModif::Add(0x100, false),
        )
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct WordInstr {
    pub reg: WordReg,
    pub val: WordVal,
}

impl IsEffect for WordInstr {
    type Reg = WordReg;
    type Val = WordVal;
    type Modif = WordModif;

    fn new(reg: Self::Reg, val: Self::Val) -> Self {
        Self { reg, val }
    }

    fn modif(reg: Self::Reg, modif: Self::Modif) -> Self {
        Self {
            reg: reg.clone(),
            val: Self::Val::RegModif(reg, modif),
        }
    }

    fn into_sub(self) -> Effect {
        Effect::Word(self)
    }
}

impl WordInstr {
    pub fn inc(reg: WordReg, allow_page_cross: bool) -> Self {
        Self::new(
            reg.clone(),
            WordVal::RegModif(reg, WordModif::Add(1, allow_page_cross)),
        )
    }
}
