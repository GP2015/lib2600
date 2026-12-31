pub mod bit;
pub mod byte;
pub mod word;

use crate::build_src::cpu::cycles::effect::{
    bit::{reg::BitReg, val::BitVal},
    byte::{reg::ByteReg, val::ByteVal},
    word::{reg::WordReg, val::WordVal},
};
use alloc::boxed::Box;
use pastey::paste;

pub trait IsReg<V: IsVal<Self>>: Into<V> {
    fn val(self) -> V {
        self.into()
    }

    fn val_box(self) -> Box<V> {
        Box::new(self.val())
    }
}

pub trait IsVal<R: IsReg<Self>>: From<R> {}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Effect<R, V>
where
    R: IsReg<V>,
    V: IsVal<R>,
{
    reg: R,
    val: V,
}

impl<R, V> Effect<R, V>
where
    R: IsReg<V>,
    V: IsVal<R>,
{
    pub const fn new(reg: R, val: V) -> Self {
        Self { reg, val }
    }
}

type BitEffect = Effect<BitReg, BitVal>;
type ByteEffect = Effect<ByteReg, ByteVal>;
type WordEffect = Effect<WordReg, WordVal>;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum EffectEnum {
    Bit(BitEffect),
    Byte(ByteEffect),
    Word(WordEffect),
}

macro_rules! impl_from_effect {
    ($effect:ident) => {
        paste! {
            impl From<[<$effect Effect>]> for EffectEnum {
                fn from(i: [<$effect Effect>]) -> Self {
                    Self::$effect(i)
                }
            }
        }
    };
}
impl_from_effect!(Bit);
impl_from_effect!(Byte);
impl_from_effect!(Word);
