use crate::build_src::cpu::cycles::effect::{IsReg, byte::val::ByteVal, word::val::WordVal};
use alloc::boxed::Box;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum WordReg {
    ByteExt(Box<ByteVal>),
    Ptr,
    Addr,
    Pc,
}

impl IsReg<WordVal> for WordReg {}
