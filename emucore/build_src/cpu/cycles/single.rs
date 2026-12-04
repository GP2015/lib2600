use crate::build_src::cpu::cycles::effect::{
    Effect, IsEffect,
    bit::{BitInstr, BitReg, BitVal},
    byte::{ByteInstr, ByteModif, ByteReg, ByteVal},
    word::{WordInstr, WordReg, WordVal},
};
use alloc::{vec, vec::Vec};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Cycle {
    pub rising: Vec<Effect>,
    pub falling: Vec<Effect>,
}

impl Cycle {
    pub fn write(addr_val: WordVal, db_val: ByteVal) -> Self {
        Self {
            rising: vec![
                Effect::Word(WordInstr::new(WordReg::Addr, addr_val)),
                Effect::Byte(ByteInstr::new(ByteReg::Db, db_val)),
                Effect::Bit(BitInstr::new(BitReg::Rw, BitVal::Lit(false))),
            ],
            falling: Vec::new(),
        }
    }

    pub fn read(addr_val: WordVal, db_to: Option<ByteReg>) -> Self {
        Self {
            rising: vec![
                Effect::Word(WordInstr::new(WordReg::Addr, addr_val)),
                Effect::Bit(BitInstr::new(BitReg::Rw, BitVal::Lit(true))),
            ],
            falling: db_to.map_or_else(Vec::new, |reg| {
                vec![Effect::Byte(ByteInstr::new(reg, ByteVal::Reg(ByteReg::Db)))]
            }),
        }
    }

    pub fn with<T: IsEffect>(mut self, s: T) -> Self {
        self.falling.push(s.into_sub());
        self
    }

    pub fn read_pc(db_to: Option<ByteReg>, inc_pc: bool) -> Self {
        let mut cyc = Self::read(WordVal::Reg(WordReg::Pc), db_to);
        if inc_pc {
            cyc.falling
                .push(Effect::Word(WordInstr::inc(WordReg::Pc, true)));
        }
        cyc
    }

    pub fn stack_push(val: ByteVal, dec_sp: bool) -> Self {
        let mut cyc = Self::write(WordVal::stack(), val);
        if dec_sp {
            cyc.falling
                .push(Effect::Byte(ByteInstr::modif(ByteReg::Sp, ByteModif::Dec)));
        }
        cyc
    }

    pub fn stack_pull(reg: ByteReg, inc_sp: bool) -> Self {
        let mut cyc = Self::read(WordVal::stack(), Some(reg));
        if inc_sp {
            cyc.falling
                .push(Effect::Byte(ByteInstr::modif(ByteReg::Sp, ByteModif::Inc)));
        }
        cyc
    }
}
