//! C#: Game.Logic/eBattleRemoveMoneyType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eBattleRemoveMoneyType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EBattleRemoveMoneyType(pub i32);

impl EBattleRemoveMoneyType {
    pub const Boss: Self = Self(0);
    pub const PaymentTakeCard: Self = Self(1);
    pub const TryAgain: Self = Self(2);
}
