//! C#: Bussiness/BuffType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: Bussiness/BuffType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct BuffType(pub i32);

impl BuffType {
    pub const Turn: Self = Self(0);
    pub const Local: Self = Self(1);
    pub const Tired: Self = Self(1);
    pub const Firing: Self = Self(2);
    pub const Pay: Self = Self(2);
    pub const CONSORTIA: Self = Self(3);
    pub const LockAngel: Self = Self(3);
    pub const CARD_BUFF: Self = Self(4);
    pub const Weakness: Self = Self(4);
    pub const NoHole: Self = Self(5);
    pub const PET_BUFF: Self = Self(5);
    pub const Defend: Self = Self(6);
    pub const Targeting: Self = Self(7);
    pub const DisenableFly: Self = Self(8);
    pub const LimitMaxForce: Self = Self(9);
    pub const ResolveHurt: Self = Self(10);
    pub const CustomAddGuard: Self = Self(11);
    pub const AddDamage: Self = Self(12);
    pub const TurnAddDander: Self = Self(13);
    pub const AddCritical: Self = Self(14);
    pub const ExemptEnergy: Self = Self(15);
    pub const AddDander: Self = Self(16);
    pub const AddProperty: Self = Self(17);
    pub const AddMaxBlood: Self = Self(18);
    pub const ReduceDamage: Self = Self(19);
    pub const AddPercentDamage: Self = Self(20);
    pub const SetDefaultDander: Self = Self(21);
    pub const ReduceContinueDamage: Self = Self(22);
    pub const DoNotMove: Self = Self(23);
    pub const AddPercentDefance: Self = Self(24);
    pub const ReducePoisoning: Self = Self(25);
    pub const AddBloodGunCount: Self = Self(26);
    pub const ResistAttack: Self = Self(27);
    pub const GreenFiring: Self = Self(28);
    pub const DamageEffect: Self = Self(29);
    pub const GuardEffect: Self = Self(30);
    pub const SACRED_BLESSING: Self = Self(31);
    pub const SACRED_SHIELD: Self = Self(32);
    pub const NIUTOU: Self = Self(33);
    pub const INDIAN: Self = Self(34);
    pub const Agility: Self = Self(50);
    pub const Save_Life: Self = Self(51);
    pub const ReHealth: Self = Self(52);
    pub const Caddy_Good: Self = Self(70);
    pub const Train_Good: Self = Self(71);
    pub const Level_Try: Self = Self(72);
    pub const Card_Get: Self = Self(73);
    pub const ConsortionAddBloodGunCount: Self = Self(101);
    pub const ConsortionAddDamage: Self = Self(102);
    pub const ConsortionAddCritical: Self = Self(103);
    pub const ConsortionAddMaxBlood: Self = Self(104);
    pub const ConsortionAddProperty: Self = Self(105);
    pub const ConsortionReduceEnergyUse: Self = Self(106);
    pub const ConsortionAddEnergy: Self = Self(107);
    pub const ConsortionAddEffectTurn: Self = Self(108);
    pub const ConsortionAddOfferRate: Self = Self(109);
    pub const ConsortionAddPercentGoldOrGP: Self = Self(110);
    pub const ConsortionAddSpellCount: Self = Self(111);
    pub const ConsortionReduceDander: Self = Self(112);
    pub const ActivityDungeonBubble: Self = Self(114);
    pub const ActivityDungeonNet: Self = Self(115);
    pub const WorldBossHP: Self = Self(400);
    pub const WorldBossAttrack: Self = Self(401);
    pub const WorldBossHP_MoneyBuff: Self = Self(402);
    pub const WorldBossAttrack_MoneyBuff: Self = Self(403);
    pub const WorldBossMetalSlug: Self = Self(404);
    pub const WorldBossAncientBlessings: Self = Self(405);
    pub const WorldBossAddDamage: Self = Self(406);
    pub const LockState: Self = Self(1000);
    pub const IceFronze: Self = Self(10015);
    pub const Fatal: Self = Self(10017);
    pub const NoHoleEffect: Self = Self(10017);
    pub const ArmorPiercer: Self = Self(10020);
    pub const Atom: Self = Self(10022);
}
