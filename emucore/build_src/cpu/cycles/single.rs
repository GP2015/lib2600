use crate::build_src::cpu::cycles::effect::{
    Effect, EffectEnum, IsReg, IsVal,
    bit::{
        reg::BitReg,
        val::{BitVal, FlagFromByte},
    },
    byte::{
        reg::ByteReg,
        val::{ByteEffect, ByteVal},
    },
    word::{reg::WordReg, val::WordVal},
};
use alloc::{boxed::Box, vec, vec::Vec};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Cycle {
    pub rising: Vec<EffectEnum>,
    pub falling: Vec<EffectEnum>,
}

impl Cycle {
    pub fn with(mut self, effect: impl Into<EffectEnum>) -> Self {
        self.falling.push(effect.into());
        self
    }

    pub fn with_new<R, V>(self, reg: R, val: V) -> Self
    where
        R: IsReg<V>,
        V: IsVal<R>,
        Effect<R, V>: Into<EffectEnum>,
    {
        self.with(Effect::new(reg, val).into())
    }

    pub fn write(addr_val: WordVal, db_val: ByteVal) -> Self {
        Self {
            rising: vec![
                Effect::new(WordReg::Addr, addr_val).into(),
                Effect::new(ByteReg::Db, db_val).into(),
                Effect::new(BitReg::Rw, BitVal::Lit(false)).into(),
            ],
            falling: Vec::new(),
        }
    }

    pub fn read_dummy(addr_val: WordVal) -> Self {
        Self {
            rising: vec![
                Effect::new(WordReg::Addr, addr_val).into(),
                Effect::new(BitReg::Rw, BitVal::Lit(true)).into(),
            ],
            falling: Vec::new(),
        }
    }
    pub fn read(addr_val: WordVal, reg: ByteReg) -> Self {
        Self::read_dummy(addr_val).with_new(reg, ByteReg::Db.val())
    }

    pub fn read_at_pc_dummy() -> Self {
        Self::read_dummy(WordReg::Pc.val())
    }
    pub fn read_at_pc(reg: ByteReg) -> Self {
        Self::read(WordReg::Pc.val(), reg)
    }

    pub fn stack_push(val: ByteVal) -> Self {
        Self::write(WordVal::stack_addr(), val).with_new(
            ByteReg::Sp,
            ByteVal::ByteEffect {
                effect: ByteEffect::Dec,
                val: ByteReg::Sp.val_box(),
            },
        )
    }

    pub fn read_stack_dummy() -> Self {
        Self::read_dummy(WordVal::stack_addr())
    }
    pub fn read_stack(reg: ByteReg) -> Self {
        Self::read(WordVal::stack_addr(), reg)
    }

    pub fn with_pc_inc(self) -> Self {
        self.with_new(WordReg::Pc, WordVal::IncCrossing(WordReg::Pc.val_box()))
    }

    pub fn with_sp_inc(self) -> Self {
        self.with_new(
            ByteReg::Sp,
            ByteVal::ByteEffect {
                effect: ByteEffect::Inc,
                val: ByteReg::Sp.val_box(),
            },
        )
    }

    pub fn with_byte_instr_nz(self, reg: ByteReg, val: ByteVal) -> Self {
        self.with_new(reg, val.clone()).with_nz(val)
    }

    pub fn with_nz(self, byte_val: ByteVal) -> Self {
        self.with_new(
            BitReg::N,
            BitVal::FlagFromByte {
                flag: FlagFromByte::NFrom,
                byte: Box::new(byte_val.clone()),
            },
        )
        .with_new(
            BitReg::Z,
            BitVal::FlagFromByte {
                flag: FlagFromByte::ZFrom,
                byte: Box::new(byte_val),
            },
        )
    }
}
