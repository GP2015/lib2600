use crate::build_src::cpu::cycles::effect::{IsReg, IsVal, byte::reg::ByteReg, word::reg::WordReg};
use alloc::boxed::Box;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum WordVal {
    Lit(usize),
    Reg(WordReg),
    IncWrapping(Box<Self>),
    IncCrossing(Box<Self>),
    AddLit(Box<Self>, isize),
}

impl From<WordReg> for WordVal {
    fn from(reg: WordReg) -> Self {
        Self::Reg(reg)
    }
}

impl IsVal<WordReg> for WordVal {}

impl WordVal {
    pub fn stack_addr() -> Self {
        let sp_box = Box::new(ByteReg::Sp.val());
        let sp_word_box = Box::new(WordReg::ByteExt(sp_box).val());
        Self::AddLit(sp_word_box, 0x100)
    }
}
