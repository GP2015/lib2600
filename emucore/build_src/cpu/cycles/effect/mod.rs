pub mod bit;
pub mod byte;
pub mod word;

use crate::build_src::cpu::cycles::effect::{bit::BitInstr, byte::ByteInstr, word::WordInstr};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Effect {
    Bit(BitInstr),
    Byte(ByteInstr),
    Word(WordInstr),
}

pub trait IsEffect {
    type Reg;
    type Val;
    type Modif;

    fn new(reg: Self::Reg, val: Self::Val) -> Self;
    fn into_sub(self) -> Effect;
    fn modif(reg: Self::Reg, modif: Self::Modif) -> Self;
}
