mod effect;
mod single;

use crate::build_src::cpu::{
    cycles::{
        effect::{
            Effect, IsEffect,
            bit::{BitInstr, BitReg, BitVal},
            byte::{ByteInstr, ByteModif, ByteReg, ByteVal},
            word::{WordModif, WordReg, WordVal},
        },
        single::Cycle,
    },
    instr::{GenReadOp, ImplOp, Instr, InstrReg},
};
use alloc::{borrow::ToOwned, boxed::Box, vec, vec::Vec};
use derive_more::Deref;

fn brk_base_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_pc(None, true),
        Cycle::stack_push(ByteVal::Reg(ByteReg::Pch), true),
        Cycle::stack_push(ByteVal::Reg(ByteReg::Pcl), true),
        Cycle::stack_push(ByteVal::SrWithB(true), true),
        Cycle::read(WordVal::Lit(0xFFFE), Some(ByteReg::Pcl)),
        Cycle::read(WordVal::Lit(0xFFFF), Some(ByteReg::Pch)),
    ]
}

fn rti_base_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_pc(None, true),
        Cycle::read(WordVal::stack(), None).with(ByteInstr::modif(ByteReg::Sp, ByteModif::Inc)),
        Cycle::stack_pull(ByteReg::Sr, true),
        Cycle::stack_pull(ByteReg::Pcl, true),
        Cycle::stack_pull(ByteReg::Pch, false),
    ]
}

fn rts_base_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_pc(None, true),
        Cycle::read(WordVal::stack(), None).with(ByteInstr::modif(ByteReg::Sp, ByteModif::Inc)),
        Cycle::stack_pull(ByteReg::Pcl, true),
        Cycle::stack_pull(ByteReg::Pch, false),
        Cycle::read_pc(None, true),
    ]
}

fn stack_push_base_cycles(reg: InstrReg) -> Vec<Cycle> {
    vec![
        Cycle::read_pc(None, true),
        Cycle::stack_push(ByteVal::Reg(reg.into()), true),
    ]
}

fn stack_pull_base_cycles(reg: InstrReg) -> Vec<Cycle> {
    vec![
        Cycle::read_pc(None, true),
        Cycle::read(WordVal::stack(), None).with(ByteInstr::modif(ByteReg::Sp, ByteModif::Inc)),
        Cycle::stack_pull(reg.into(), false),
    ]
}

fn jsr_base_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_pc(Some(ByteReg::Hold0), true),
        Cycle::read(WordVal::stack(), None),
        Cycle::stack_push(ByteVal::Reg(ByteReg::Pch), true),
        Cycle::stack_push(ByteVal::Reg(ByteReg::Pcl), true),
        Cycle::read_pc(Some(ByteReg::Pch), false)
            .with(ByteInstr::new(ByteReg::Pcl, ByteVal::Reg(ByteReg::Hold0))),
    ]
}

fn jmp_abs_base_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_pc(Some(ByteReg::Hold0), true),
        Cycle::read_pc(Some(ByteReg::Pch), false)
            .with(ByteInstr::new(ByteReg::Pcl, ByteVal::Reg(ByteReg::Hold0))),
    ]
}

fn jmp_ind_base_cycles() -> Vec<Cycle> {
    vec![
        Cycle::read_pc(Some(ByteReg::Hold0), true),
        Cycle::read_pc(Some(ByteReg::Hold1), true),
        Cycle::read(WordVal::Reg(WordReg::Ptr), Some(ByteReg::Hold2)),
        Cycle::read(
            WordVal::RegModif(WordReg::Ptr, WordModif::Add(1, false)),
            Some(ByteReg::Hold2),
        ),
    ]
}

fn impl_base_cycles(op: ImplOp) -> Vec<Cycle> {
    let cyc = Cycle::read_pc(None, true);

    let move_acc = |modif, bit_val| {
        cyc.clone()
            .with(ByteInstr::modif(ByteReg::Acc, modif))
            .with(BitInstr::new(BitReg::C, bit_val))
    };

    let acc_box = Box::new(ByteVal::Reg(ByteReg::Acc));
    let c_box = Box::new(BitVal::Reg(BitReg::C));

    vec![match op {
        ImplOp::Asl => move_acc(ByteModif::Asl, BitVal::AslCarry(acc_box)),
        ImplOp::Lsr => move_acc(ByteModif::Lsr, BitVal::LsrCarry(acc_box)),
        ImplOp::Rol => move_acc(ByteModif::Rol(c_box), BitVal::RolCarry(acc_box)),
        ImplOp::Ror => move_acc(ByteModif::Ror(c_box), BitVal::RorCarry(acc_box)),
        ImplOp::Inc(reg) => cyc.with(ByteInstr::modif(reg.into(), ByteModif::Inc)),
        ImplOp::Dec(reg) => cyc.with(ByteInstr::modif(reg.into(), ByteModif::Dec)),
        ImplOp::DefFlag(flag, state) => cyc.with(BitInstr::new(flag.into(), BitVal::Lit(state))),
        ImplOp::Transfer(from_reg, to_reg) => {
            cyc.with(ByteInstr::new(to_reg.into(), ByteVal::Reg(from_reg.into())))
        }
        ImplOp::Nop => cyc,
    }]
}

fn imm_base_cycles(op: GenReadOp) -> Vec<Cycle> {
    let cyc = Cycle::read_pc(None, true);

    let db_fn = || Box::new(ByteVal::Reg(ByteReg::Db));
    let c_fn = || Box::new(BitVal::Reg(BitReg::C));

    vec![match op {
        GenReadOp::And => cyc.with(ByteInstr::modif(ByteReg::Acc, ByteModif::And(db_fn()))),
        GenReadOp::Ora => cyc.with(ByteInstr::modif(ByteReg::Acc, ByteModif::Or(db_fn()))),
        GenReadOp::Eor => cyc.with(ByteInstr::modif(ByteReg::Acc, ByteModif::Eor(db_fn()))),
        GenReadOp::Adc => cyc
            .with(ByteInstr::modif(
                ByteReg::Acc,
                ByteModif::Adc(db_fn(), c_fn()),
            ))
            .with(BitInstr::new(BitReg::C, BitVal::AdcCarry(db_fn(), c_fn())))
            .with(BitInstr::new(BitReg::V, BitVal::AdcCarry(db_fn(), c_fn()))),
        GenReadOp::Sbc => cyc
            .with(ByteInstr::modif(
                ByteReg::Acc,
                ByteModif::Sbc(db_fn(), c_fn()),
            ))
            .with(BitInstr::new(BitReg::C, BitVal::SbcCarry(db_fn(), c_fn())))
            .with(BitInstr::new(BitReg::V, BitVal::SbcCarry(db_fn(), c_fn()))),
        GenReadOp::Bit => todo!(),
        GenReadOp::Load(reg) => todo!(),
        GenReadOp::Compare(reg) => todo!(),
    }]
}

// This doesn't include the initial cycle,
// which is the same for every instruction.
#[derive(Clone, Debug, Deref, Eq, Hash, PartialEq)]
pub struct InstrCycles(Vec<Cycle>);

impl InstrCycles {
    pub fn from_instr(instr: Instr) -> Self {
        let mut cycles = match instr {
            Instr::Brk => brk_base_cycles(),
            Instr::Rti => rti_base_cycles(),
            Instr::Rts => rts_base_cycles(),
            Instr::StackPush(reg) => stack_push_base_cycles(reg),
            Instr::StackPull(reg) => stack_pull_base_cycles(reg),
            Instr::Jsr => jsr_base_cycles(),
            Instr::JmpAbs => jmp_abs_base_cycles(),
            Instr::JmpInd => jmp_ind_base_cycles(),
            Instr::BranchOnSet(flag) => todo!(),
            Instr::BranchOnClear(flag) => todo!(),
            Instr::Impl(op) => impl_base_cycles(op),
            Instr::Imm(op) => imm_base_cycles(op),
            Instr::Abs(op) => todo!(),
            Instr::Zpg(op) => todo!(),
            Instr::AbsIdx(reg, op) => todo!(),
            Instr::ZpgIdx(reg, op) => todo!(),
            Instr::XInd(op) => todo!(),
            Instr::IndY(op) => todo!(),
            Instr::Illegal => vec![],
        };

        for cycle in cycles.iter_mut().map(|cyc| &mut cyc.falling) {
            let Some(acc_val) = cycle.iter().find_map(|sub_instr| match sub_instr {
                Effect::Byte(ByteInstr {
                    reg: ByteReg::Acc,
                    val,
                }) => Some(val),
                _ => None,
            }) else {
                continue;
            };

            let acc_box = Box::new(acc_val.to_owned());

            cycle.extend_from_slice(&[
                Effect::Bit(BitInstr::new(BitReg::N, BitVal::CheckN(acc_box.clone()))),
                Effect::Bit(BitInstr::new(BitReg::Z, BitVal::CheckZ(acc_box))),
            ]);
        }

        Self(cycles)
    }
}
