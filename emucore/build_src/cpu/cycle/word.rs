use crate::build_src::cpu::cycle::{SubInstr, byte::ByteReg, sub_instr::IsSubInstr};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WordReg {
    ByteExt(ByteReg),
    Ptr,
    Addr,
    Pc,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WordModif {
    Add(isize, bool),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WordVal {
    Lit(usize),
    Reg(WordReg),
    RegModif(WordReg, WordModif),
}

impl WordVal {
    pub const fn stack() -> Self {
        Self::RegModif(WordReg::ByteExt(ByteReg::Sp), WordModif::Add(0x100, false))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WordInstr {
    pub reg: WordReg,
    pub val: WordVal,
}

impl IsSubInstr for WordInstr {
    type Reg = WordReg;
    type Val = WordVal;
    type Modif = WordModif;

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
        SubInstr::Word(self)
    }
}

impl WordInstr {
    pub fn inc(reg: WordReg, allow_page_cross: bool) -> Self {
        Self::new(
            reg,
            WordVal::RegModif(reg, WordModif::Add(1, allow_page_cross)),
        )
    }
}
