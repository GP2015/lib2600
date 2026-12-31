mod effect;
mod single;

use crate::build_src::cpu::{
    cycles::{
        effect::{
            Effect, IsReg,
            bit::{
                reg::BitReg,
                val::{BitVal, FlagFromArith, FlagFromByte},
            },
            byte::{
                reg::ByteReg,
                val::{ArithEffect, ByteEffect, ByteFlagEffect, BytePairEffect, ByteVal},
            },
            word::{reg::WordReg, val::WordVal},
        },
        single::Cycle,
    },
    instr::{GenReadOp, ImplOp, Instr, InstrReg},
};
use alloc::{vec, vec::Vec};
use derive_more::Deref;

fn brk_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc_dummy().with_pc_inc(),
        Cycle::stack_push(ByteReg::Pch.val()),
        Cycle::stack_push(ByteReg::Pcl.val()),
        Cycle::stack_push(ByteReg::Sr.val()).with(Effect::new(BitReg::I, BitVal::Lit(true))),
        Cycle::read(WordVal::Lit(0xFFFE), ByteReg::Pcl),
        Cycle::read(WordVal::Lit(0xFFFF), ByteReg::Pch),
    ]
}

fn rti_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc_dummy(),
        Cycle::read_stack_dummy().with_sp_inc(),
        Cycle::read_stack(ByteReg::Sr).with_sp_inc(),
        Cycle::read_stack(ByteReg::Pcl).with_sp_inc(),
        Cycle::read_stack(ByteReg::Pch),
    ]
}

fn rts_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc_dummy(),
        Cycle::read_stack_dummy().with_sp_inc(),
        Cycle::read_stack(ByteReg::Pcl).with_sp_inc(),
        Cycle::read_stack(ByteReg::Pch),
        Cycle::read_at_pc_dummy().with_pc_inc(),
    ]
}

fn jsr_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc(ByteReg::Hold0).with_pc_inc(),
        Cycle::read_stack_dummy(),
        Cycle::stack_push(ByteReg::Pch.val()),
        Cycle::stack_push(ByteReg::Pcl.val()),
        Cycle::read_at_pc(ByteReg::Pch).with_new(ByteReg::Pcl, ByteReg::Hold0.val()),
    ]
}

fn jmp_abs_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc(ByteReg::Hold0).with_pc_inc(),
        Cycle::read_at_pc(ByteReg::Pch).with_new(ByteReg::Pcl, ByteReg::Hold0.val()),
    ]
}

fn jmp_ind_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc(ByteReg::Hold0).with_pc_inc(),
        Cycle::read_at_pc(ByteReg::Hold1).with_pc_inc(),
        Cycle::read(WordReg::Ptr.val(), ByteReg::Pcl),
        Cycle::read(WordVal::IncWrapping(WordReg::Ptr.val_box()), ByteReg::Pch),
    ]
}

fn pla_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc_dummy(),
        Cycle::read_stack_dummy().with_sp_inc(),
        Cycle::read_stack(ByteReg::Acc).with_nz(ByteReg::Db.val()),
    ]
}

fn plp_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc_dummy(),
        Cycle::read_stack_dummy().with_sp_inc(),
        Cycle::read_stack(ByteReg::Sr),
    ]
}

fn stack_push_cycles(reg: InstrReg) -> Vec<Cycle> {
    vec![
        Cycle::read_at_pc_dummy(),
        Cycle::stack_push(ByteReg::from(reg).val()),
    ]
}

fn impl_cycles(op: ImplOp) -> Vec<Cycle> {
    let base = Cycle::read_at_pc_dummy();

    let flag_from_acc = |flag_from| BitVal::FlagFromByte {
        flag: flag_from,
        byte: ByteReg::Acc.val_box(),
    };

    let no_ext_nz = |reg, effect| {
        base.clone().with_byte_instr_nz(
            reg,
            ByteVal::ByteEffect {
                effect,
                val: reg.val_box(),
            },
        )
    };

    let acc_shift = |effect, flag_from| {
        no_ext_nz(ByteReg::Acc, effect).with_new(BitReg::C, flag_from_acc(flag_from))
    };

    let acc_rotate = |effect, flag_from| {
        base.clone()
            .with_byte_instr_nz(ByteReg::Acc, ByteVal::rotate(effect, ByteReg::Acc.val()))
            .with_new(BitReg::C, flag_from_acc(flag_from))
    };

    let cycle = match op {
        ImplOp::Asl => acc_shift(ByteEffect::Asl, FlagFromByte::CFromAsl),
        ImplOp::Lsr => acc_shift(ByteEffect::Lsr, FlagFromByte::CFromLsr),
        ImplOp::Rol => acc_rotate(ByteFlagEffect::Rol, FlagFromByte::CFromRol),
        ImplOp::Ror => acc_rotate(ByteFlagEffect::Ror, FlagFromByte::CFromRor),
        ImplOp::Inc(reg) => no_ext_nz(reg.into(), ByteEffect::Inc),
        ImplOp::Dec(reg) => no_ext_nz(reg.into(), ByteEffect::Dec),
        ImplOp::DefFlag(flag, state) => base.with_new(flag.into(), BitVal::Lit(state)),
        ImplOp::Txs => base.with_new(ByteReg::Sp, ByteReg::X.val()),
        ImplOp::TransferNZ(from_reg, to_reg) => {
            base.with_byte_instr_nz(to_reg.into(), ByteReg::from(from_reg).val())
        }
        ImplOp::Nop => base,
    };

    vec![cycle]
}

fn imm_cycles(op: GenReadOp) -> Vec<Cycle> {
    let base = Cycle::read_at_pc_dummy().with_pc_inc();

    let gate = |effect| {
        base.clone()
            .with_byte_instr_nz(ByteReg::Acc, ByteVal::gate(effect))
    };

    let arith = |effect, c_from, v_from| {
        base.clone()
            .with_byte_instr_nz(ByteReg::Acc, ByteVal::arith(effect, ByteReg::Acc.val()))
            .with_new(BitReg::C, BitVal::flag_from_arith(c_from))
            .with_new(BitReg::V, BitVal::flag_from_arith(v_from))
    };

    let cycle = match op {
        GenReadOp::And => gate(BytePairEffect::And),
        GenReadOp::Ora => gate(BytePairEffect::Or),
        GenReadOp::Eor => gate(BytePairEffect::Eor),
        GenReadOp::Adc => arith(
            ArithEffect::Adc,
            FlagFromArith::CFromAdc,
            FlagFromArith::VFromAdc,
        ),
        GenReadOp::Sbc => arith(
            ArithEffect::Sbc,
            FlagFromArith::CFromSbc,
            FlagFromArith::VFromSbc,
        ),
        GenReadOp::Load(reg) => base.with_byte_instr_nz(reg.into(), ByteReg::Db.val()),
        GenReadOp::Compare(reg) => base
            .with_nz(ByteVal::arith(ArithEffect::Sbc, ByteReg::from(reg).val()))
            .with_new(BitReg::C, BitVal::flag_from_arith(FlagFromArith::CFromSbc)),
        GenReadOp::Bit => unreachable!(),
    };

    vec![cycle]
}

// This doesn't include the initial cycle,
// which is the same for every instruction.
#[derive(Clone, Debug, Deref, Eq, Hash, PartialEq)]
pub struct InstrCycles(Vec<Cycle>);

impl InstrCycles {
    pub fn from_instr(instr: Instr) -> Self {
        Self(match instr {
            Instr::Brk => brk_cycles(),
            Instr::Rti => rti_cycles(),
            Instr::Rts => rts_cycles(),
            Instr::Jsr => jsr_cycles(),
            Instr::JmpAbs => jmp_abs_cycles(),
            Instr::JmpInd => jmp_ind_cycles(),
            Instr::Pla => pla_cycles(),
            Instr::Plp => plp_cycles(),
            Instr::StackPush(reg) => stack_push_cycles(reg),
            Instr::BranchOnSet(flag) => todo!(),
            Instr::BranchOnClear(flag) => todo!(),
            Instr::Impl(op) => impl_cycles(op),
            Instr::Imm(op) => imm_cycles(op),
            Instr::Abs(op) => todo!(),
            Instr::Zpg(op) => todo!(),
            Instr::AbsIdx(reg, op) => todo!(),
            Instr::ZpgIdx(reg, op) => todo!(),
            Instr::XInd(op) => todo!(),
            Instr::IndY(op) => todo!(),
            Instr::Illegal => vec![],
        })
    }
}
