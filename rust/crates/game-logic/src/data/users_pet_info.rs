//! C#: SqlDataProvider/Data/UsersPetInfo.cs (only the members the battle code uses).
//! Owned by a game object, mutated during the fight: `Rc<T>` with `Cell`/`RefCell` fields.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/UsersPetInfo.cs:7
#[derive(Debug, Default)]
pub struct UsersPetInfo {
    /// C#: 54 SkillEquip
    pub skill_equip: RefCell<String>,
    /// C#: 81 ID
    pub id: Cell<i32>,
    /// C#: 94 VIPLevel
    pub vip_level: Cell<i32>,
    /// C#: 120 TemplateID
    pub template_id: Cell<i32>,
    /// C#: 134 Name
    pub name: RefCell<String>,
    /// C#: 148 UserID
    pub user_id: Cell<i32>,
    /// C#: 162 Attack
    pub attack: Cell<i32>,
    /// C#: 168 Defence
    pub defence: Cell<i32>,
    /// C#: 174 Luck
    pub luck: Cell<i32>,
    /// C#: 180 Agility
    pub agility: Cell<i32>,
    /// C#: 186 Blood
    pub blood: Cell<i32>,
    /// C#: 192 Damage
    pub damage: Cell<i32>,
    /// C#: 303 Level
    pub level: Cell<i32>,
    /// C#: 331 GP
    pub gp: Cell<i32>,
    /// C#: 415 Place
    pub place: Cell<i32>,
}
// Not used by the battle code, not ported: Skill, PetID, Guard, AttackGrow, DefenceGrow, LuckGrow, AgilityGrow, BloodGrow, DamageGrow, GuardGrow, MaxGP, Hunger, PetHappyStar, MP, IsEquip, currentStarExp, IsExit, breakGrade, breakAttack, breakDefence, breakAgility, breakLuck, breakBlood, PetEquips, eQPets, BaseProp, TotalAttack, TotalDefence, TotalLuck, TotalAgility, TotalBlood
