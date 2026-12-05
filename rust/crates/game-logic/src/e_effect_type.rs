//! C#: Game.Logic/eEffectType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eEffectType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EEffectType(pub i32);

impl EEffectType {
    pub const AddAgilityEffect: Self = Self(1);
    pub const AddAttackEffect: Self = Self(2);
    pub const AddBloodEffect: Self = Self(3);
    pub const AddBombEquipEffect: Self = Self(24);
    pub const AddDamageEffect: Self = Self(4);
    pub const AddDander: Self = Self(20);
    pub const AddDefenceEffect: Self = Self(5);
    pub const AddGuardEquipEffect: Self = Self(39);
    pub const AddLuckyEffect: Self = Self(6);
    pub const AddTurnEquipEffect: Self = Self(19);
    pub const ArmorPiercer: Self = Self(17);
    pub const AssimilateBloodEffect: Self = Self(28);
    pub const AssimilateDamageEffect: Self = Self(27);
    pub const AtomBomb: Self = Self(16);
    pub const AvoidDamageEffect: Self = Self(25);
    pub const ContinueDamageEffect: Self = Self(23);
    pub const ContinueReduceBaseDamageEffect: Self = Self(36);
    pub const ContinueReduceBaseDamageEquipEffect: Self = Self(30);
    pub const ContinueReduceBlood: Self = Self(40);
    pub const ContinueReduceBloodEffect: Self = Self(33);
    pub const ContinueReduceBloodEquipEffect: Self = Self(32);
    pub const ContinueReduceDamageEffect: Self = Self(38);
    pub const ContinueReduceGreenBloodEffect: Self = Self(1001);
    pub const DamageEffect: Self = Self(41);
    pub const FatalEffect: Self = Self(7);
    pub const GuardEffect: Self = Self(42);
    pub const HideEffect: Self = Self(8);
    pub const IceFronzeEffect: Self = Self(9);
    pub const IceFronzeEquipEffect: Self = Self(10);
    pub const InvinciblyEffect: Self = Self(11);
    pub const LockDirectionEffect: Self = Self(35);
    pub const LockDirectionEquipEffect: Self = Self(34);
    pub const MakeCriticalEffect: Self = Self(26);
    pub const NoHoleEffect: Self = Self(12);
    pub const NoHoleEquipEffect: Self = Self(13);
    pub const PhongAn: Self = Self(1000);
    pub const RecoverBloodEffect: Self = Self(37);
    pub const ReduceDamageEffect: Self = Self(14);
    pub const ReduceStrengthEffect: Self = Self(22);
    pub const ReduceStrengthEquipEffect: Self = Self(31);
    pub const ReflexDamageEffect: Self = Self(29);
    pub const ReflexDamageEquipEffect: Self = Self(21);
    pub const SealEffect: Self = Self(15);
    pub const SealEquipEffect: Self = Self(18);
    pub const AddTargetEffect: Self = Self(44);
    pub const AddBloodTurnEffect: Self = Self(45);
    pub const AddDamageTurnEffect: Self = Self(46);
    pub const AddGuardTurnEffect: Self = Self(47);
}
