use crate::build_src::cpu::cycle::SubInstr;

pub trait IsSubInstr {
    type Reg;
    type Val;
    type Modif;

    fn new(reg: Self::Reg, val: Self::Val) -> Self;
    fn into_sub(self) -> SubInstr;
    fn modif(reg: Self::Reg, modif: Self::Modif) -> Self;
}
