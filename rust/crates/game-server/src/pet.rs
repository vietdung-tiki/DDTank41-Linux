//! Pets: PetInventory / PetAbstractInventory (20 pets, 8 adoptable, begin slot 0), PetMgr's and
//! PetMoePropertyMgr's tables, and the PET (68) handlers of Game.Server/Pet/Handle
//! (PetLogicProcessor reads a byte sub-type).
//!
//! C# keeps object references: GamePlayer.Pet (m_pet) is the equipped pet object of the last
//! UpdatePet(GetPetIsEquip()), which can outlive its bag slot. The bag here keeps every pet in
//! an arena (never shrunk during a session) and the slots hold arena indices, so `active` has
//! the same reference semantics.
//!
//! Sub-types: 1 UPDATE_PET (view), 2 ADD_PET, 4 FEED_PET, 5 REFRESH_PET, 6 ADOPT_PET,
//! 7 EQUIP_PET_SKILL, 8 RELEASE_PET, 9 RENAME_PET, 17 FIGHT_PET, 18 REVER_PET, 20/21
//! ADD/DEL_PET_EQUIP, 22 PET_RISINGSTAR, 23 PET_EVOLUTION, 33 EAT_PETS. 19 (BUY_PET_EXP_ITEM)
//! needs the farm (PlayerFarm.CurrentFarm) and is not ported.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::NaiveDateTime;
use ddt_core::packet::Packet;
use ddt_core::{DbName, R, P};

use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::player::PlayerData;
use crate::world::World;
use crate::{out, props};

pub const CAPACITY: i32 = 20;
pub const A_CAPACITY: i32 = 8;

// ---------------------------------------------------------------------------------------------
// PetMgr / PetMoePropertyMgr tables
// ---------------------------------------------------------------------------------------------

/// PetTemplateInfo (the members the server uses).
#[derive(Clone, Debug, Default)]
pub struct PetTemplate {
    pub template_id: i32,
    pub name: String,
    pub kind_id: i32,
    pub rare_level: i32,
    pub star_level: i32,
    /// HighBlood, HighAttack, HighDefence, HighAgility, HighLuck.
    pub high: [i32; 5],
    /// HighBloodGrow, HighAttackGrow, HighDefenceGrow, HighAgilityGrow, HighLuckGrow.
    pub high_grow: [i32; 5],
    pub wash_get_count: i32,
}

/// PetSkillTemplateInfo.
#[derive(Clone, Debug, Default)]
pub struct SkillTemplate {
    pub kind_id: i32,
    pub skill_id: i32,
    pub min_level: i32,
    pub delete_skill_ids: String,
}

/// PetFightPropertyInfo.
#[derive(Clone, Copy, Debug, Default)]
pub struct FightProp {
    pub exp: i32,
    pub attack: i32,
    pub agility: i32,
    pub defence: i32,
    pub lucky: i32,
    pub blood: i32,
}

/// PetMoePropertyInfo.
#[derive(Clone, Copy, Debug, Default)]
pub struct MoeProp {
    pub attack: i32,
    pub lucky: i32,
    pub agility: i32,
    pub blood: i32,
    pub defence: i32,
    pub guard: i32,
    pub exp: i32,
}

/// PetMgr (SP_PetConfig_All, SP_PetLevel_All, SP_PetSkillTemplateInfo_All, SP_PetTemplateInfo_All,
/// SP_PetExpItemPriceInfo_All, SP_PetFightProperty_All, SP_PetStarExp_All) and PetMoePropertyMgr
/// (SP_Pet_Moe_Property_All). The first row of a key wins, as in LoadPetFromDb.
#[derive(Default)]
pub struct PetTables {
    pub configs: HashMap<String, String>,
    /// Level -> GP.
    pub levels: HashMap<i32, i32>,
    /// m_skillTemplates.Values in insertion order (first row of a SkillID).
    pub skill_templates: Vec<SkillTemplate>,
    pub templates: HashMap<i32, PetTemplate>,
    /// Count -> (Money, ItemCount).
    pub exp_item_prices: HashMap<i32, (i32, i32)>,
    pub fight: HashMap<i32, FightProp>,
    /// OldID -> (Exp, NewID).
    pub star_exp: HashMap<i32, (i32, i32)>,
    pub moe: HashMap<i32, MoeProp>,
}

impl PetTables {
    #[allow(clippy::too_many_arguments)]
    pub fn from_rows(configs: Vec<R>, levels: Vec<R>, skills: Vec<R>, templates: Vec<R>, prices: Vec<R>, fight: Vec<R>, star: Vec<R>, moe: Vec<R>) -> PetTables {
        let mut t = PetTables::default();
        for r in prices {
            t.exp_item_prices.entry(r.i32("Count")).or_insert((r.i32("Money"), r.i32("ItemCount")));
        }
        for r in configs {
            t.configs.entry(r.str("Name")).or_insert(r.str("Value"));
        }
        for r in levels {
            t.levels.entry(r.i32("Level")).or_insert(r.i32("GP"));
        }
        for r in skills {
            let id = r.i32("SkillID");
            if !t.skill_templates.iter().any(|s| s.skill_id == id) {
                t.skill_templates.push(SkillTemplate { kind_id: r.i32("KindID"), skill_id: id, min_level: r.i32("MinLevel"), delete_skill_ids: r.str("DeleteSkillIDs") });
            }
        }
        for r in templates {
            t.templates.entry(r.i32("TemplateID")).or_insert(PetTemplate {
                template_id: r.i32("TemplateID"),
                name: r.str("Name"),
                kind_id: r.i32("KindID"),
                rare_level: r.i32("RareLevel"),
                star_level: r.i32("StarLevel"),
                high: [r.i32("HighBlood"), r.i32("HighAttack"), r.i32("HighDefence"), r.i32("HighAgility"), r.i32("HighLuck")],
                high_grow: [r.i32("HighBloodGrow"), r.i32("HighAttackGrow"), r.i32("HighDefenceGrow"), r.i32("HighAgilityGrow"), r.i32("HighLuckGrow")],
                wash_get_count: r.i32("WashGetCount"),
            });
        }
        for r in fight {
            t.fight.entry(r.i32("ID")).or_insert(FightProp {
                exp: r.i32("Exp"),
                attack: r.i32("Attack"),
                agility: r.i32("Agility"),
                defence: r.i32("Defence"),
                lucky: r.i32("Lucky"),
                blood: r.i32("Blood"),
            });
        }
        for r in star {
            t.star_exp.entry(r.i32("OldID")).or_insert((r.i32("Exp"), r.i32("NewID")));
        }
        for r in moe {
            t.moe.entry(r.i32("Level")).or_insert(MoeProp {
                attack: r.i32("Attack"),
                lucky: r.i32("Lucky"),
                agility: r.i32("Agility"),
                blood: r.i32("Blood"),
                defence: r.i32("Defence"),
                guard: r.i32("Guard"),
                exp: r.i32("Exp"),
            });
        }
        t
    }

    /// Convert.ToInt32(FindConfig(key).Value) (a missing key throws in C#: 0 here, logged).
    pub fn config_i32(&self, key: &str) -> i32 {
        match self.configs.get(key).and_then(|v| v.trim().parse().ok()) {
            Some(v) => v,
            None => {
                tracing::error!("PetMgr.FindConfig({key}): missing or not a number");
                0
            }
        }
    }

    /// PetMgr.GetPetSkillByKindID(KindID): kind 12 also gets kind 11's skills below 363.
    fn skills_of_kind(&self, kind: i32) -> impl Iterator<Item = &SkillTemplate> {
        self.skill_templates.iter().filter(move |s| if kind == 12 { (s.kind_id == 11 && s.skill_id < 363) || s.kind_id == 12 } else { s.kind_id == kind })
    }

    /// PetMgr.GetPetSkillByKindID(KindID, lv, playerLevel): the skills of levels 1..=min(lv,
    /// playerLevel) minus their DeleteSkillIDs (first occurrence each), sorted.
    pub fn pet_skills(&self, kind: i32, lv: i32, player_level: i32) -> Vec<i32> {
        let level = lv.min(player_level);
        let mut infos = Vec::new();
        let mut deletes: Vec<String> = Vec::new();
        for index in 1..=level {
            for s in self.skills_of_kind(kind) {
                if s.min_level == index {
                    deletes.extend(s.delete_skill_ids.split(',').map(|x| x.to_string()));
                    infos.push(s.skill_id);
                }
            }
        }
        for i in deletes.iter().filter(|i| !i.is_empty()) {
            // int.Parse: a bad id throws in C#
            let Ok(del) = i.trim().parse::<i32>() else {
                tracing::error!("GetPetSkillByKindID: bad DeleteSkillIDs entry {i:?}");
                continue;
            };
            if let Some(p) = infos.iter().position(|&x| x == del) {
                infos.remove(p);
            }
        }
        infos.sort();
        infos
    }

    /// PetMgr.UpdateSkillPet: "id,0|id,1|...", "" when the template or the skills are missing.
    pub fn update_skill_pet(&self, level: i32, template_id: i32, player_level: i32) -> String {
        let Some(info) = self.templates.get(&template_id) else {
            tracing::error!("Pet not found: {template_id}");
            return String::new();
        };
        let list = self.pet_skills(info.kind_id, level, player_level);
        if list.is_empty() {
            tracing::error!("Pet skill not found! info.KindID: {}", info.kind_id);
            return String::new();
        }
        list.iter().enumerate().map(|(i, s)| format!("{s},{i}")).collect::<Vec<_>>().join("|")
    }

    /// PetMgr.UpdateEvolution: the template after evolving at `lv`, and how many grow passes.
    pub fn update_evolution(&self, template_id: i32, lv: i32) -> (i32, i32) {
        let e1 = self.config_i32("EvolutionLevel1");
        let e2 = self.config_i32("EvolutionLevel2");
        let mut times = 1;
        let next = match template_id.to_string().chars().last() {
            Some('1') => {
                if lv < e1 {
                    template_id
                } else if lv < e2 {
                    template_id + 1
                } else {
                    times = 2;
                    template_id + 2
                }
            }
            Some('2') => template_id + 1,
            _ => template_id,
        };
        (if self.templates.contains_key(&next) { next } else { template_id }, times)
    }

    /// PetMgr.GetLevel(GP, playerLevel) (a missing level row throws in C#).
    pub fn get_level(&self, gp: i32, max: i32) -> i32 {
        let gp_of = |l: i32| self.levels.get(&l).copied();
        let Some(max_gp) = gp_of(max) else {
            tracing::error!("PetMgr.GetLevel: no PetLevel {max}");
            return 1;
        };
        if gp >= max_gp {
            return max;
        }
        for i in 1..=max {
            if gp < gp_of(i).unwrap_or(0) {
                return if i - 1 == 0 { 1 } else { i - 1 };
            }
        }
        1
    }

    /// PetMgr.GetGP(level, playerLevel).
    pub fn get_gp(&self, level: i32, max: i32) -> i32 {
        if (1..=max).contains(&level) {
            return self.levels.get(&level).copied().unwrap_or(0);
        }
        0
    }

    /// PetMoePropertyMgr.getNeedExp.
    fn moe_need_exp(&self, exp: i32, level: i32) -> i32 {
        self.moe.get(&(level + 1)).map(|m| m.exp - exp).unwrap_or(0)
    }
}

/// PetMgr.ActiveEquipSkill.
pub fn active_equip_skill(level: i32, vip: i32) -> String {
    let mut slot = ["0,0", "-1,1", "-1,2", "-1,3", "-1,4"];
    if (20..30).contains(&level) {
        slot[1] = "0,1";
    }
    if (30..50).contains(&level) {
        slot[1] = "0,1";
        slot[2] = "0,2";
    }
    if level >= 50 {
        slot[1] = "0,1";
        slot[2] = "0,2";
        slot[3] = "0,3";
    }
    if vip >= 7 {
        slot[4] = "0,4";
    }
    slot.join("|")
}

/// UsersPetInfo.GetAddedPropArr / PetMgr.GetAddedPropArr: [0] * 2^(g-1), the rest * 1.5^(g-1).
fn added_prop_arr(grade: i32, a: &[f64; 5]) -> [f64; 5] {
    let (f0, f) = match grade {
        1 => (1.0, 1.0),
        2 => (2.0, 1.5),
        _ => (4.0, 2.25),
    };
    [a[0] * f0, a[1] * f, a[2] * f, a[3] * f, a[4] * f]
}

// ---------------------------------------------------------------------------------------------
// UsersPetInfo / PetEquipInfo / EatPetsInfo
// ---------------------------------------------------------------------------------------------

/// PetEquipInfo (the template is looked up from eqTemplateID).
#[derive(Clone, Debug)]
pub struct PetEquip {
    pub eq_type: i32,
    pub eq_template_id: i32,
    pub start_time: NaiveDateTime,
    /// DateTimeKind.Local (DateTime.Now): Json.NET writes the offset.
    pub start_local: bool,
    pub valid_date: i32,
}

impl PetEquip {
    /// PetEquipInfo.IsValidItem.
    pub fn is_valid(&self) -> bool {
        self.valid_date == 0 || self.start_time + chrono::Duration::days(self.valid_date as i64) > crate::world::now()
    }
}

/// UsersPetInfo. Strings that C# can leave null are Options. `dirty` is DataObject.IsDirty: every
/// setter sets it; only AddUserPet / AddUserAdoptPet clear it (UpdateUserPet does not).
#[derive(Clone, Debug, Default)]
pub struct Pet {
    pub skill_equip: Option<String>,
    pub skill: Option<String>,
    pub id: i32,
    pub vip_level: i32,
    pub pet_id: i32,
    pub template_id: i32,
    pub name: Option<String>,
    pub user_id: i32,
    pub attack: i32,
    pub defence: i32,
    pub luck: i32,
    pub agility: i32,
    pub blood: i32,
    pub damage: i32,
    pub guard: i32,
    pub attack_grow: i32,
    pub defence_grow: i32,
    pub luck_grow: i32,
    pub agility_grow: i32,
    pub blood_grow: i32,
    pub damage_grow: i32,
    pub guard_grow: i32,
    pub level: i32,
    pub gp: i32,
    pub max_gp: i32,
    pub hunger: i32,
    pub mp: i32,
    pub is_equip: bool,
    pub place: i32,
    pub current_star_exp: i32,
    pub is_exit: bool,
    pub break_grade: i32,
    pub break_attack: i32,
    pub break_defence: i32,
    pub break_agility: i32,
    pub break_luck: i32,
    pub break_blood: i32,
    pub equips: Vec<PetEquip>,
    pub eq_pets: Option<String>,
    pub base_prop: Option<String>,
    pub dirty: bool,
}

impl Pet {
    /// PlayerBussiness.InitPet (its initializer setters leave the pet dirty).
    pub fn from_row(r: &R) -> Pet {
        Pet {
            id: r.i32("ID"),
            template_id: r.i32("TemplateID"),
            name: Some(r.str("Name")),
            user_id: r.i32("UserID"),
            attack: r.i32("Attack"),
            attack_grow: r.i32("AttackGrow"),
            agility: r.i32("Agility"),
            agility_grow: r.i32("AgilityGrow"),
            defence: r.i32("Defence"),
            defence_grow: r.i32("DefenceGrow"),
            luck: r.i32("Luck"),
            luck_grow: r.i32("LuckGrow"),
            blood: r.i32("Blood"),
            blood_grow: r.i32("BloodGrow"),
            damage: r.i32("Damage"),
            damage_grow: r.i32("DamageGrow"),
            guard: r.i32("Guard"),
            guard_grow: r.i32("GuardGrow"),
            level: r.i32("Level"),
            gp: r.i32("GP"),
            max_gp: r.i32("MaxGP"),
            hunger: r.i32("Hunger"),
            mp: r.i32("MP"),
            place: r.i32("Place"),
            is_equip: r.bool("IsEquip"),
            is_exit: r.bool("IsExit"),
            skill: Some(r.str("Skill")),
            skill_equip: Some(r.str("SkillEquip")),
            current_star_exp: if r.has("currentStarExp") { r.i32("currentStarExp") } else { 0 },
            break_grade: if r.has("breakGrade") { r.i32("breakGrade") } else { 0 },
            break_attack: if r.has("breakAttack") { r.i32("breakAttack") } else { 0 },
            break_defence: if r.has("breakDefence") { r.i32("breakDefence") } else { 0 },
            break_agility: if r.has("breakAgility") { r.i32("breakAgility") } else { 0 },
            break_luck: if r.has("breakLuck") { r.i32("breakLuck") } else { 0 },
            break_blood: if r.has("breakBlood") { r.i32("breakBlood") } else { 0 },
            eq_pets: r.has("eQPets").then(|| r.str("eQPets")),
            base_prop: r.has("BaseProp").then(|| r.str("BaseProp")),
            dirty: true,
            ..Default::default()
        }
    }

    /// UsersPetInfo.MaxLevel().
    pub fn max_level(&self) -> i32 {
        match self.break_grade {
            1 => 63,
            2 => 65,
            3 => 68,
            4 => 70,
            _ => 60,
        }
    }

    /// UsersPetInfo.PetHappyStar.
    pub fn happy_star(&self) -> i32 {
        let pct = self.hunger as f64 / 10000.0 * 100.0;
        if pct < 60.0 {
            1
        } else if pct < 80.0 {
            2
        } else {
            3
        }
    }

    /// UsersPetInfo.ReduceProp.
    pub fn reduce_prop(&self, v: i32) -> i32 {
        match self.happy_star() {
            2 => v * 20 / 100,
            1 => v * 40 / 100,
            _ => 0,
        }
    }

    fn equip_sum(&self, world: &World, f: impl Fn(&game_logic::data::item_template_info::ItemTemplateInfo) -> i32) -> i32 {
        self.equips.iter().filter(|e| e.is_valid()).filter_map(|e| world.template(e.eq_template_id)).map(f).sum()
    }

    pub fn total_attack(&self, world: &World) -> i32 {
        self.attack - self.reduce_prop(self.attack) + self.equip_sum(world, |t| t.attack) + self.break_attack
    }
    pub fn total_defence(&self, world: &World) -> i32 {
        self.defence - self.reduce_prop(self.defence) + self.equip_sum(world, |t| t.defence) + self.break_defence
    }
    pub fn total_luck(&self, world: &World) -> i32 {
        self.luck - self.reduce_prop(self.luck) + self.equip_sum(world, |t| t.luck) + self.break_luck
    }
    pub fn total_agility(&self, world: &World) -> i32 {
        self.agility - self.reduce_prop(self.agility) + self.equip_sum(world, |t| t.agility) + self.break_agility
    }
    pub fn total_blood(&self) -> i32 {
        self.blood - self.reduce_prop(self.blood) + self.break_blood
    }

    /// UsersPetInfo.BuildProp: Blood/Attack/Defence/Agility/Luck from the grows and the level
    /// (written to the fields directly: no IsDirty).
    pub fn build_prop(&mut self) {
        let g = [self.blood_grow as f64, self.attack_grow as f64, self.defence_grow as f64, self.agility_grow as f64, self.luck_grow as f64];
        let old = [(self.blood_grow * 10) as f64, g[1], g[2], g[3], g[4]];
        let g1 = added_prop_arr(1, &g);
        let g2 = added_prop_arr(2, &g);
        let g3 = added_prop_arr(3, &g);
        let l = self.level as f64;
        let mut p = [0.0; 5];
        for k in 0..5 {
            let v = if self.level < 30 {
                old[k] + (l - 1.0) * g1[k]
            } else if self.level < 50 {
                old[k] + ((l - 30.0) * g2[k] + 29.0 * g1[k])
            } else {
                old[k] + ((l - 50.0) * g3[k] + 20.0 * g2[k] + 29.0 * g1[k])
            };
            p[k] = (v / 10.0).ceil() / 10.0;
        }
        self.blood = p[0] as i32;
        self.attack = p[1] as i32;
        self.defence = p[2] as i32;
        self.agility = p[3] as i32;
        self.luck = p[4] as i32;
    }

    /// UsersPetInfo.GetSkillEquip: the active slots for the level/VIP, keeping the old equipped
    /// skill of a slot when the pet still has it; rewrites _skillEquip (no IsDirty).
    pub fn get_skill_equip(&mut self) -> Vec<String> {
        let mut slot: Vec<String> = active_equip_skill(self.level, self.vip_level).split('|').map(|s| s.to_string()).collect();
        let old: Vec<String> = self.skill_equip.clone().unwrap_or_default().split('|').map(|s| s.to_string()).collect();
        let ids: Vec<String> = self.skill.clone().unwrap_or_default().split('|').map(|s| s.split(',').next().unwrap_or("").to_string()).collect();
        for (i, s) in slot.iter_mut().enumerate() {
            if let Some(o) = old.get(i) {
                if ids.iter().any(|x| x == o.split(',').next().unwrap_or("")) {
                    *s = o.clone();
                }
            }
        }
        self.skill_equip = Some(slot.join("|"));
        slot
    }

    /// The pairs of Skill ("id,place|...") or SkillEquip; None when C#'s int.Parse would throw.
    fn pairs(s: &Option<String>) -> Option<Vec<(i32, i32)>> {
        let s = s.as_deref()?;
        s.split('|')
            .map(|t| {
                let mut it = t.split(',');
                let a = it.next()?.trim().parse().ok()?;
                let b = it.next()?.trim().parse().ok()?;
                Some((a, b))
            })
            .collect()
    }

    /// JsonConvert.SerializeObject(UsersPetInfo): the derived class's public properties in
    /// declaration order, then DataObject.IsDirty. PetEquips is always empty when C# serializes.
    pub fn to_json(&self, world: &World) -> String {
        let mut o = JsonObj::default();
        o.str("SkillEquip", &self.skill_equip);
        o.str("Skill", &self.skill);
        o.int("ID", self.id);
        o.int("VIPLevel", self.vip_level);
        o.int("PetID", self.pet_id);
        o.int("TemplateID", self.template_id);
        o.str("Name", &self.name);
        o.int("UserID", self.user_id);
        o.int("Attack", self.attack);
        o.int("Defence", self.defence);
        o.int("Luck", self.luck);
        o.int("Agility", self.agility);
        o.int("Blood", self.blood);
        o.int("Damage", self.damage);
        o.int("Guard", self.guard);
        o.int("AttackGrow", self.attack_grow);
        o.int("DefenceGrow", self.defence_grow);
        o.int("LuckGrow", self.luck_grow);
        o.int("AgilityGrow", self.agility_grow);
        o.int("BloodGrow", self.blood_grow);
        o.int("DamageGrow", self.damage_grow);
        o.int("GuardGrow", self.guard_grow);
        o.int("Level", self.level);
        o.int("GP", self.gp);
        o.int("MaxGP", self.max_gp);
        o.int("Hunger", self.hunger);
        o.int("PetHappyStar", self.happy_star());
        o.int("MP", self.mp);
        o.bool("IsEquip", self.is_equip);
        o.int("Place", self.place);
        o.int("currentStarExp", self.current_star_exp);
        o.bool("IsExit", self.is_exit);
        o.int("breakGrade", self.break_grade);
        o.int("breakAttack", self.break_attack);
        o.int("breakDefence", self.break_defence);
        o.int("breakAgility", self.break_agility);
        o.int("breakLuck", self.break_luck);
        o.int("breakBlood", self.break_blood);
        o.raw("PetEquips", &serialize_equips(&self.equips));
        o.str("eQPets", &self.eq_pets);
        o.str("BaseProp", &self.base_prop);
        o.int("TotalAttack", self.total_attack(world));
        o.int("TotalDefence", self.total_defence(world));
        o.int("TotalLuck", self.total_luck(world));
        o.int("TotalAgility", self.total_agility(world));
        o.int("TotalBlood", self.total_blood());
        o.bool("IsDirty", self.dirty);
        o.end()
    }

    /// PlayerBussiness.AddUserPet / UpdateUserPet parameters (Name null -> "Error!").
    fn params(&self) -> Vec<(&'static str, P)> {
        let s = |v: &Option<String>| v.clone().map(P::Str).unwrap_or(P::Null);
        vec![
            ("@TemplateID", self.template_id.into()),
            ("@Name", P::Str(self.name.clone().unwrap_or_else(|| "Error!".into()))),
            ("@UserID", self.user_id.into()),
            ("@Attack", self.attack.into()),
            ("@Defence", self.defence.into()),
            ("@Luck", self.luck.into()),
            ("@Agility", self.agility.into()),
            ("@Blood", self.blood.into()),
            ("@Damage", self.damage.into()),
            ("@Guard", self.guard.into()),
            ("@AttackGrow", self.attack_grow.into()),
            ("@DefenceGrow", self.defence_grow.into()),
            ("@LuckGrow", self.luck_grow.into()),
            ("@AgilityGrow", self.agility_grow.into()),
            ("@BloodGrow", self.blood_grow.into()),
            ("@DamageGrow", self.damage_grow.into()),
            ("@GuardGrow", self.guard_grow.into()),
            ("@Level", self.level.into()),
            ("@GP", self.gp.into()),
            ("@MaxGP", self.max_gp.into()),
            ("@Hunger", self.hunger.into()),
            ("@PetHappyStar", self.happy_star().into()),
            ("@MP", self.mp.into()),
            ("@IsEquip", self.is_equip.into()),
            ("@Skill", s(&self.skill)),
            ("@SkillEquip", s(&self.skill_equip)),
            ("@Place", self.place.into()),
            ("@IsExit", self.is_exit.into()),
            ("@ID", self.id.into()),
            ("@currentStarExp", self.current_star_exp.into()),
            ("@breakGrade", self.break_grade.into()),
            ("@breakAttack", self.break_attack.into()),
            ("@breakDefence", self.break_defence.into()),
            ("@breakAgility", self.break_agility.into()),
            ("@breakLuck", self.break_luck.into()),
            ("@breakBlood", self.break_blood.into()),
            ("@eQPets", s(&self.eq_pets)),
            ("@BaseProp", s(&self.base_prop)),
        ]
    }

    /// PlayerBussiness.AddUserAdoptPet parameters.
    fn adopt_params(&self, is_use: bool) -> Vec<(&'static str, P)> {
        let s = |v: &Option<String>| v.clone().map(P::Str).unwrap_or(P::Null);
        vec![
            ("@TemplateID", self.template_id.into()),
            ("@Name", P::Str(self.name.clone().unwrap_or_else(|| "Error!".into()))),
            ("@UserID", self.user_id.into()),
            ("@Attack", self.attack.into()),
            ("@Defence", self.defence.into()),
            ("@Luck", self.luck.into()),
            ("@Agility", self.agility.into()),
            ("@Blood", self.blood.into()),
            ("@Damage", self.damage.into()),
            ("@Guard", self.guard.into()),
            ("@AttackGrow", self.attack_grow.into()),
            ("@DefenceGrow", self.defence_grow.into()),
            ("@LuckGrow", self.luck_grow.into()),
            ("@AgilityGrow", self.agility_grow.into()),
            ("@BloodGrow", self.blood_grow.into()),
            ("@DamageGrow", self.damage_grow.into()),
            ("@GuardGrow", self.guard_grow.into()),
            ("@Skill", s(&self.skill)),
            ("@SkillEquip", s(&self.skill_equip)),
            ("@Place", self.place.into()),
            ("@IsExit", self.is_exit.into()),
            ("@IsUse", is_use.into()),
            ("@ID", self.id.into()),
        ]
    }

    /// The entry of SendUpdateUserPet / SendPetInfo after (Place, true) (`reduced`: the update
    /// packet writes the stats minus ReduceProp). None when C#'s int.Parse would throw.
    fn write_body(&self, p: &mut Packet, reduced: bool, skill_count: bool) -> Option<()> {
        let skills = Self::pairs(&self.skill)?;
        let equip = Self::pairs(&self.skill_equip)?;
        p.write_int(self.id);
        p.write_int(self.template_id);
        p.write_string(self.name.as_deref().unwrap_or(""));
        p.write_int(self.user_id);
        let r = |v: i32| if reduced { v - self.reduce_prop(v) } else { v };
        p.write_int(r(self.attack));
        p.write_int(r(self.defence));
        p.write_int(r(self.luck));
        p.write_int(r(self.agility));
        p.write_int(r(self.blood));
        p.write_int(self.damage);
        p.write_int(self.guard);
        p.write_int(self.attack_grow);
        p.write_int(self.defence_grow);
        p.write_int(self.luck_grow);
        p.write_int(self.agility_grow);
        p.write_int(self.blood_grow);
        p.write_int(self.damage_grow);
        p.write_int(self.guard_grow);
        p.write_int(self.level);
        p.write_int(self.gp);
        p.write_int(self.max_gp);
        p.write_int(self.hunger);
        p.write_int(self.happy_star());
        p.write_int(self.mp);
        if skill_count {
            p.write_int(skills.len() as i32);
        }
        for (a, b) in &skills {
            p.write_int(*a);
            p.write_int(*b);
        }
        p.write_int(equip.len() as i32);
        for (a, b) in &equip {
            p.write_int(*b);
            p.write_int(*a);
        }
        p.write_bool(self.is_equip);
        p.write_int(self.equips.len() as i32);
        for e in &self.equips {
            p.write_int(e.eq_type);
            p.write_int(e.eq_template_id);
            p.write_datetime(&e.start_time);
            p.write_int(e.valid_date);
        }
        p.write_int(self.current_star_exp);
        Some(())
    }
}

/// EatPetsInfo.
#[derive(Clone, Debug, Default)]
pub struct EatPets {
    pub id: i32,
    pub user_id: i32,
    pub weapon_exp: i32,
    pub weapon_level: i32,
    pub clothes_exp: i32,
    pub clothes_level: i32,
    pub hat_exp: i32,
    pub hat_level: i32,
    pub dirty: bool,
}

impl EatPets {
    fn from_row(r: &R) -> EatPets {
        EatPets {
            id: r.i32("ID"),
            user_id: r.i32("UserID"),
            weapon_exp: r.i32("weaponExp"),
            weapon_level: r.i32("weaponLevel"),
            clothes_exp: r.i32("clothesExp"),
            clothes_level: r.i32("clothesLevel"),
            hat_exp: r.i32("hatExp"),
            hat_level: r.i32("hatLevel"),
            dirty: true,
        }
    }

    fn params(&self) -> Vec<(&'static str, P)> {
        vec![
            ("@ID", self.id.into()),
            ("@UserID", self.user_id.into()),
            ("@weaponExp", self.weapon_exp.into()),
            ("@weaponLevel", self.weapon_level.into()),
            ("@clothesExp", self.clothes_exp.into()),
            ("@clothesLevel", self.clothes_level.into()),
            ("@hatExp", self.hat_exp.into()),
            ("@hatLevel", self.hat_level.into()),
        ]
    }
}

// ---------------------------------------------------------------------------------------------
// Json.NET output
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct JsonObj(String);

impl JsonObj {
    fn key(&mut self, k: &str) {
        self.0.push(if self.0.is_empty() { '{' } else { ',' });
        self.0.push('"');
        self.0.push_str(k);
        self.0.push_str("\":");
    }
    fn int(&mut self, k: &str, v: i32) {
        self.key(k);
        self.0.push_str(&v.to_string());
    }
    fn bool(&mut self, k: &str, v: bool) {
        self.key(k);
        self.0.push_str(if v { "true" } else { "false" });
    }
    fn str(&mut self, k: &str, v: &Option<String>) {
        self.key(k);
        match v {
            Some(s) => json_string(&mut self.0, s),
            None => self.0.push_str("null"),
        }
    }
    fn raw(&mut self, k: &str, v: &str) {
        self.key(k);
        self.0.push_str(v);
    }
    fn end(mut self) -> String {
        if self.0.is_empty() {
            self.0.push('{');
        }
        self.0.push('}');
        self.0
    }
}

/// Json.NET's default string escaping (StringEscapeHandling.Default: non-ASCII as is).
fn json_string(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || c == '\u{85}' || c == '\u{2028}' || c == '\u{2029}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Json.NET's DateTime ("yyyy-MM-ddTHH:mm:ss.FFFFFFFK", RoundtripKind).
fn json_datetime(d: &NaiveDateTime, local: bool) -> String {
    let mut s = d.format("%Y-%m-%dT%H:%M:%S").to_string();
    let ticks = d.and_utc().timestamp_subsec_nanos() / 100;
    if ticks > 0 {
        let f = format!("{ticks:07}");
        s.push('.');
        s.push_str(f.trim_end_matches('0'));
    }
    if local {
        let off = chrono::Local::now().offset().local_minus_utc();
        let (sign, off) = if off < 0 { ('-', -off) } else { ('+', off) };
        s.push_str(&format!("{sign}{:02}:{:02}", off / 3600, off % 3600 / 60));
    }
    s
}

/// PetInventory.SerializePetEquip. Json.NET also writes the whole ItemTemplateInfo as
/// "Template"; it is never read back (DeserializePetEquip rebuilds it from eqTemplateID), so this
/// writes null there.
pub fn serialize_equips(eqs: &[PetEquip]) -> String {
    let items: Vec<String> = eqs
        .iter()
        .map(|e| {
            let mut o = JsonObj::default();
            o.raw("Template", "null");
            o.int("eqType", e.eq_type);
            o.int("eqTemplateID", e.eq_template_id);
            o.raw("startTime", &format!("\"{}\"", json_datetime(&e.start_time, e.start_local)));
            o.int("ValidDate", e.valid_date);
            o.end()
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// PetInventory.DeserializePetEquip: entries whose template exists (a bad string throws in C#:
/// empty here, logged).
pub fn deserialize_equips(world: &World, s: Option<&str>) -> Vec<PetEquip> {
    let Some(s) = s.filter(|s| !s.is_empty()) else { return Vec::new() };
    let v: serde_json::Value = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("DeserializePetEquip {s:?}: {e}");
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    for e in v.as_array().into_iter().flatten() {
        let tid = e.get("eqTemplateID").and_then(|x| x.as_i64()).unwrap_or(0) as i32;
        if world.template(tid).is_none() {
            continue;
        }
        let st = e.get("startTime").and_then(|x| x.as_str()).unwrap_or("");
        let (start_time, start_local) = parse_json_datetime(st);
        out.push(PetEquip {
            eq_type: e.get("eqType").and_then(|x| x.as_i64()).unwrap_or(0) as i32,
            eq_template_id: tid,
            start_time,
            start_local,
            valid_date: e.get("ValidDate").and_then(|x| x.as_i64()).unwrap_or(0) as i32,
        });
    }
    out
}

/// A Json.NET DateTime: the wall time, and whether it had an offset (read back as Local).
fn parse_json_datetime(s: &str) -> (NaiveDateTime, bool) {
    let (body, local) = match s.rfind(['+', '-']).filter(|&i| i > 10) {
        Some(i) => (&s[..i], true),
        None => (s.trim_end_matches('Z'), s.ends_with('Z')),
    };
    let d = NaiveDateTime::parse_from_str(body, "%Y-%m-%dT%H:%M:%S%.f").unwrap_or_default();
    (d, local)
}

// ---------------------------------------------------------------------------------------------
// PetInventory
// ---------------------------------------------------------------------------------------------

/// Where SendUpdateUserPet goes.
pub struct Sink<'a> {
    pub c: &'a ClientHandle,
    pub uid: i32,
    pub zone: i32,
}

/// PetInventory.
#[derive(Default)]
pub struct PetBag {
    pub arena: Vec<Pet>,
    pub slots: Vec<Option<usize>>,
    pub adopt: Vec<Option<usize>>,
    /// m_removedList.
    pub removed: Vec<usize>,
    pub changed: Vec<i32>,
    pub change_count: i32,
    pub eat: EatPets,
    /// GamePlayer.Pet (m_pet).
    pub active: Option<usize>,
}

impl PetBag {
    pub fn new() -> PetBag {
        PetBag { slots: vec![None; CAPACITY as usize], adopt: vec![None; A_CAPACITY as usize], ..Default::default() }
    }

    pub fn get(&self, place: i32) -> Option<&Pet> {
        if !(0..CAPACITY).contains(&place) {
            return None;
        }
        self.slots[place as usize].map(|i| &self.arena[i])
    }

    pub fn get_mut(&mut self, place: i32) -> Option<&mut Pet> {
        if !(0..CAPACITY).contains(&place) {
            return None;
        }
        self.slots[place as usize].map(|i| &mut self.arena[i])
    }

    fn idx(&self, place: i32) -> Option<usize> {
        if !(0..CAPACITY).contains(&place) {
            return None;
        }
        self.slots[place as usize]
    }

    /// GamePlayer.Pet.
    pub fn active_pet(&self) -> Option<&Pet> {
        self.active.map(|i| &self.arena[i])
    }

    /// GetPetIsEquip.
    pub fn equipped_idx(&self) -> Option<usize> {
        self.slots.iter().flatten().copied().find(|&i| self.arena[i].is_equip)
    }

    /// GamePlayer.UpdatePet(PetBag.GetPetIsEquip()).
    pub fn update_active(&mut self) {
        self.active = self.equipped_idx();
    }

    pub fn find_first_empty_slot(&self) -> i32 {
        (0..CAPACITY).find(|&i| self.slots[i as usize].is_none()).unwrap_or(-1)
    }

    /// GetPets: the bag pets with IsExit.
    pub fn pets(&self) -> Vec<&Pet> {
        self.slots.iter().flatten().map(|&i| &self.arena[i]).filter(|p| p.is_exit).collect()
    }

    fn push(&mut self, p: Pet) -> usize {
        self.arena.push(p);
        self.arena.len() - 1
    }

    /// AddAdoptPetTo.
    pub fn add_adopt_pet_to(&mut self, mut pet: Pet, place: i32) -> bool {
        if !(0..A_CAPACITY).contains(&place) || self.adopt[place as usize].is_some() {
            return false;
        }
        pet.place = place;
        pet.dirty = true;
        let i = self.push(pet);
        self.adopt[place as usize] = Some(i);
        true
    }

    /// PetInventory.AddPetTo (an arena pet): also UserID and PetEquips from eQPets.
    fn add_idx_to(&mut self, world: &World, s: &Sink, i: usize, place: i32) -> bool {
        if !(0..CAPACITY).contains(&place) || self.slots[place as usize].is_some() {
            return false;
        }
        self.slots[place as usize] = Some(i);
        let p = &mut self.arena[i];
        p.place = place;
        p.dirty = true;
        self.on_place_changed(s, place);
        let p = &mut self.arena[i];
        p.user_id = s.uid;
        p.equips = deserialize_equips(world, p.eq_pets.as_deref());
        true
    }

    pub fn add_pet_to(&mut self, world: &World, s: &Sink, pet: Pet, place: i32) -> bool {
        if !(0..CAPACITY).contains(&place) || self.slots[place as usize].is_some() {
            return false;
        }
        let i = self.push(pet);
        self.add_idx_to(world, s, i, place)
    }

    /// OnPlaceChanged: sends at once unless BeginChanges is open.
    pub fn on_place_changed(&mut self, s: &Sink, place: i32) {
        if !self.changed.contains(&place) {
            self.changed.push(place);
        }
        if self.change_count <= 0 && !self.changed.is_empty() {
            self.update_changed_places(s);
        }
    }

    pub fn begin_changes(&mut self) {
        self.change_count += 1;
    }

    pub fn commit_changes(&mut self, s: &Sink) {
        self.change_count -= 1;
        if self.change_count < 0 {
            tracing::error!("Inventory changes counter is bellow zero (forgot to use BeginChanges?)!");
            self.change_count = 0;
        }
        if self.change_count <= 0 && !self.changed.is_empty() {
            self.update_changed_places(s);
        }
    }

    /// UpdateChangedPlaces -> SendUpdateUserPet.
    fn update_changed_places(&mut self, s: &Sink) {
        let slots = std::mem::take(&mut self.changed);
        let mut p = Packet::with_client(68, s.uid);
        p.write_byte(1);
        p.write_int(s.uid);
        p.write_int(s.zone);
        p.write_int(slots.len() as i32);
        for &n in &slots {
            p.write_int(n);
            match self.get(n) {
                None => p.write_bool(false),
                Some(pet) => {
                    p.write_bool(true);
                    if pet.write_body(&mut p, true, true).is_none() {
                        tracing::error!("SendUpdateUserPet: bad Skill/SkillEquip on pet {} (int.Parse throws in C#)", pet.id);
                        return;
                    }
                }
            }
        }
        p.write_int(self.eat.weapon_level);
        p.write_int(self.eat.clothes_level);
        p.write_int(self.eat.hat_level);
        s.c.send(&mut p);
    }

    /// PetAbstractInventory.RemovePet (+ PetInventory's: equips back as items, IsExit false,
    /// into m_removedList). Returns the pet's equips to give back.
    fn remove_place(&mut self, s: &Sink, place: i32) -> Option<Vec<PetEquip>> {
        let i = self.idx(place)?;
        self.slots[place as usize] = None;
        self.on_place_changed(s, place);
        let p = &mut self.arena[i];
        p.place = -1;
        p.is_exit = false;
        p.dirty = true;
        self.removed.push(i);
        Some(p.equips.clone())
    }

    /// EquipPet: every pet's IsEquip, one OnPlaceChanged each; false (early) when the chosen pet
    /// is hungry, and the last pet's Place > -1 otherwise.
    fn equip_pet(&mut self, s: &Sink, place: i32, is_equip: bool) -> bool {
        let mut num = -1;
        for k in 0..CAPACITY as usize {
            let Some(i) = self.slots[k] else { continue };
            num = self.arena[i].place;
            if num == place {
                if self.arena[i].hunger == 0 {
                    return false;
                }
                self.arena[i].is_equip = is_equip;
            } else {
                self.arena[i].is_equip = false;
            }
            self.arena[i].dirty = true;
            self.on_place_changed(s, num);
        }
        num > -1
    }

    /// UpdatePet(pet): the slot of pet.Place gets the pet again (`pet.Place <= Capalility`).
    fn update_pet(&mut self, s: &Sink, place: i32) {
        if (0..=CAPACITY).contains(&place) {
            self.on_place_changed(s, place);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// PetMgr.CreatePet & co.
// ---------------------------------------------------------------------------------------------

/// PetMgr.CreatePet (Random.Next(min, max) throws when min > max: None, logged).
pub fn create_pet(world: &World, info: &PetTemplate, user_id: i32, place: i32, player_level: i32, vip: i32) -> Option<Pet> {
    let star = info.star_level as f64 * 0.1;
    let mut grows = [0i32; 5];
    for k in 0..5 {
        let h = info.high[k];
        let lo = (h as f64 / (1.7 - star)) as i32;
        let hi = h - (h as f64 / 17.1) as i32;
        if lo > hi {
            tracing::error!("CreatePet {}: Random.Next({lo}, {hi}) throws ArgumentOutOfRangeException", info.template_id);
            return None;
        }
        grows[k] = world.rand_range(lo, hi);
    }
    let mut p = Pet {
        blood_grow: grows[0] / 10,
        attack_grow: grows[1],
        defence_grow: grows[2],
        agility_grow: grows[3],
        luck_grow: grows[4],
        id: 0,
        hunger: 10000,
        template_id: info.template_id,
        name: Some(info.name.clone()),
        user_id,
        place,
        level: 1,
        dirty: true,
        ..Default::default()
    };
    p.build_prop();
    p.skill = Some(world.tables.pets.update_skill_pet(1, info.template_id, player_level));
    p.skill_equip = Some(active_equip_skill(1, vip));
    Some(p)
}

/// PetMgr.CreateNewPet: a template of config NewPet, place -1, player level 60.
fn create_new_pet(world: &World, vip: i32) -> Option<Pet> {
    let ids: Vec<String> = world.tables.pets.configs.get("NewPet").cloned().unwrap_or_default().split(',').map(|s| s.to_string()).collect();
    let i = world.rand(ids.len() as i32) as usize;
    let tid: i32 = ids[i].trim().parse().unwrap_or(0);
    let Some(info) = world.tables.pets.templates.get(&tid) else {
        tracing::error!("CreateNewPet: no pet template {tid} (NullReferenceException in C#)");
        return None;
    };
    create_pet(world, info, -1, -1, 60, vip)
}

/// PetMgr.CreateAdoptList: AdoptCount pets from drop 613 (Trminhpc). C# loops until it has
/// them all, forever when the drop never succeeds; this stops after 10000 tries (logged).
fn create_adopt_list(world: &World, user_id: i32, player_level: i32, vip: i32) -> Vec<Pet> {
    let count = world.tables.pets.config_i32("AdoptCount");
    let mut out = Vec::new();
    let mut ids: Option<Vec<i32>> = None;
    let mut index = 0;
    let mut tries = 0;
    while index < count {
        tries += 1;
        if tries > 10000 {
            tracing::error!("CreateAdoptList: drop 613 keeps failing (C# loops forever)");
            break;
        }
        if let Some(got) = crate::drop::pet_drop(world, 613, 1) {
            ids = got;
            if let Some(list) = &ids {
                let id = world.rand(list.len() as i32) as usize;
                let Some(info) = world.tables.pets.templates.get(&list[id]) else { continue };
                if let Some(mut p) = create_pet(world, info, user_id, index, player_level, vip) {
                    p.is_exit = true;
                    out.push(p);
                }
                index += 1;
            }
        }
    }
    let _ = ids;
    out
}

/// PetMgr.CreateFirstAdoptList: the four starter pets in places 0-3 (a missing template is
/// skipped; C# throws).
pub fn create_first_adopt_list(world: &World, user_id: i32, player_level: i32, vip: i32) -> Vec<Pet> {
    let mut out = Vec::new();
    for (index, id) in [100301, 110301, 120301, 130301].into_iter().enumerate() {
        let Some(info) = world.tables.pets.templates.get(&id) else {
            tracing::error!("CreateFirstAdoptList: no pet template {id} (NullReferenceException)");
            continue;
        };
        if let Some(mut p) = create_pet(world, info, user_id, index as i32, player_level, vip) {
            p.is_exit = true;
            out.push(p);
        }
    }
    out
}

/// PetMgr.GetEvolutionPropArr: only growArr is used by the caller.
fn evolution_grow_arr(p: &Pet, t: &PetTemplate) -> [f64; 5] {
    let cur_grow = [p.blood_grow as f64, p.attack_grow as f64, p.defence_grow as f64, p.agility_grow as f64, p.luck_grow as f64];
    let old_grow = t.high_grow.map(|v| v as f64);
    let g = match p.level {
        l if l < 30 => added_prop_arr(1, &old_grow),
        l if l < 50 => added_prop_arr(2, &old_grow),
        _ => added_prop_arr(3, &old_grow),
    };
    let mut out = [0.0; 5];
    for k in 0..5 {
        out[k] = ((g[k] - cur_grow[k]) / 10.0).ceil() / 10.0;
    }
    out
}

/// PetAbstractInventory.UpdateEvolutionPet: evolve the template (and grows) for `level`, then
/// skills, skill slots and BuildProp.
fn update_evolution_pet(world: &World, pet: &mut Pet, level: i32, max_level: i32, vip: i32) {
    let t = &world.tables.pets;
    let (tid, times) = t.update_evolution(pet.template_id, level);
    if tid > pet.template_id {
        pet.template_id = tid;
        if let Some(info) = t.templates.get(&tid) {
            for _ in 0..times {
                let g = evolution_grow_arr(pet, info);
                let min = info.rare_level as f64 * 0.1;
                let draw = |gk: f64| -> i32 { ((min + world.rand_double() * (gk - min)) * 10.0) as i32 };
                if min < g[0] {
                    pet.blood_grow += draw(g[0]);
                }
                if min < g[1] {
                    pet.attack_grow += draw(g[1]);
                }
                if min < g[2] {
                    pet.defence_grow += draw(g[2]);
                }
                if min < g[3] {
                    pet.agility_grow += draw(g[3]);
                }
                if min < g[4] {
                    pet.luck_grow += draw(g[4]);
                }
            }
        }
    }
    let new_skill = t.update_skill_pet(level, pet.template_id, max_level);
    if !new_skill.is_empty() {
        pet.skill = Some(new_skill);
    }
    pet.skill_equip = Some(active_equip_skill(level, vip));
    pet.dirty = true;
    pet.build_prop();
}

/// PetInventory.MaxLevelByGrade: min(player level, config MaxLevel).
fn max_level_by_grade(world: &World, d: &PlayerData) -> i32 {
    let max = world.tables.pets.config_i32("MaxLevel");
    d.row.i32("Grade").min(max)
}

// ---------------------------------------------------------------------------------------------
// Load / save
// ---------------------------------------------------------------------------------------------

fn sink<'a>(world: &World, c: &'a ClientHandle, d: &PlayerData) -> Sink<'a> {
    Sink { c, uid: d.id(), zone: world.config.server_id }
}

/// PetInventory.LoadFromDatabase: adopt pets, eat pets, then the pets inside Begin/CommitChanges
/// (one 68/1 with every pet). A pet without BaseProp gets the old-to-new migration.
pub async fn load(world: &World, client: &ClientHandle, d: &mut PlayerData) {
    let id = d.id();
    let vip = d.row.i32("VIPLevel");
    let pets = crate::player::rows(world, DbName::Player, "SP_Get_UserPet_By_ID", &[("@UserID", id.into())]).await;
    let adopts = crate::player::rows(world, DbName::Player, "SP_Get_User_AdoptPetList", &[("@UserID", id.into())]).await;
    let mut bag = PetBag::new();
    for r in &adopts {
        // GetUserAdoptPetSingles: InitPet without the newer columns
        let mut p = Pet::from_row(r);
        p.current_star_exp = 0;
        p.break_grade = 0;
        p.break_attack = 0;
        p.break_defence = 0;
        p.break_agility = 0;
        p.break_luck = 0;
        p.break_blood = 0;
        p.eq_pets = None;
        p.base_prop = None;
        let place = p.place;
        bag.add_adopt_pet_to(p, place);
    }
    let eat = crate::player::rows(world, DbName::Player, "SP_Sys_Eat_Pets_All", &[("@ID", id.into())]).await.into_iter().next();
    let s = sink(world, client, d);
    let max_by_grade = max_level_by_grade(world, d);
    bag.begin_changes();
    for r in &pets {
        let mut pet = Pet::from_row(r);
        pet.vip_level = vip;
        if pet.base_prop.as_deref().unwrap_or("").is_empty() {
            let tid = pet.template_id;
            let old_id = match tid.to_string().chars().last() {
                Some('1') => {
                    if pet.level < 30 {
                        tid
                    } else if pet.level < 50 {
                        tid - 1
                    } else {
                        tid - 2
                    }
                }
                Some('2') => tid - 1,
                _ => tid - 2,
            };
            if let Some(info) = world.tables.pets.templates.get(&old_id) {
                if let Some(mut info_pet) = create_pet(world, info, pet.user_id, pet.place, pet.level, vip) {
                    pet.base_prop = Some(info_pet.to_json(world));
                    update_evolution_pet(world, &mut info_pet, pet.level, max_by_grade, vip);
                    pet.attack_grow = info_pet.attack_grow;
                    pet.defence_grow = info_pet.defence_grow;
                    pet.agility_grow = info_pet.agility_grow;
                    pet.luck_grow = info_pet.luck_grow;
                    pet.blood_grow = info_pet.blood_grow;
                    pet.damage_grow = info_pet.damage_grow;
                    pet.guard_grow = info_pet.guard_grow;
                }
            }
        }
        pet.get_skill_equip();
        let place = pet.place;
        bag.add_pet_to(world, &s, pet, place);
    }
    bag.eat = match eat {
        Some(r) => EatPets::from_row(&r),
        None => EatPets { user_id: id, dirty: true, ..Default::default() },
    };
    bag.commit_changes(&s);
    d.pets = bag;
}

/// PetInventory.SaveToDatabase(saveAdopt).
pub async fn save(world: &World, d: &mut PlayerData, save_adopt: bool) {
    let bag = &mut d.pets;
    for k in 0..CAPACITY as usize {
        let Some(i) = bag.slots[k] else { continue };
        if !bag.arena[i].dirty {
            continue;
        }
        let eq = serialize_equips(&bag.arena[i].equips);
        let p = &mut bag.arena[i];
        p.eq_pets = Some(eq);
        if p.id > 0 {
            if let Err(e) = world.db.call(DbName::Player, "SP_UserPet_Update", &p.params()).await {
                tracing::error!("SP_UserPet_Update: {e:#}");
            }
        } else {
            match world.db.call(DbName::Player, "SP_User_Add_Pet", &p.params()).await {
                Ok(r) => {
                    p.id = r.out_i32("ID").unwrap_or(0);
                    p.dirty = false;
                }
                Err(e) => tracing::error!("SP_User_Add_Pet: {e:#}"),
            }
        }
    }
    if save_adopt {
        for k in 0..A_CAPACITY as usize {
            let Some(i) = bag.adopt[k] else { continue };
            let p = &mut bag.arena[i];
            if p.dirty && p.id == 0 {
                match world.db.call(DbName::Player, "SP_User_AdoptPet", &p.adopt_params(false)).await {
                    Ok(r) => {
                        p.id = r.out_i32("ID").unwrap_or(0);
                        p.dirty = false;
                    }
                    Err(e) => tracing::error!("SP_User_AdoptPet: {e:#}"),
                }
            }
        }
    }
    if bag.eat.dirty {
        if bag.eat.id == 0 {
            match world.db.call(DbName::Player, "SP_Sys_Eat_Pets_Add", &bag.eat.params()).await {
                Ok(r) => {
                    bag.eat.id = r.out_i32("ID").unwrap_or(0);
                    bag.eat.dirty = false;
                }
                Err(e) => tracing::error!("SP_Sys_Eat_Pets_Add: {e:#}"),
            }
        } else if let Err(e) = world.db.call(DbName::Player, "SP_Sys_Eat_Pets_Update", &bag.eat.params()).await {
            tracing::error!("SP_Sys_Eat_Pets_Update: {e:#}");
        }
    }
    for i in std::mem::take(&mut bag.removed) {
        if let Err(e) = world.db.call(DbName::Player, "SP_UserPet_Update", &bag.arena[i].params()).await {
            tracing::error!("SP_UserPet_Update: {e:#}");
        }
    }
}

/// SendEatPetsInfo: PET (68) sub-code 33.
pub fn send_eat_pets_info(c: &ClientHandle, id: i32, e: &EatPets) {
    let mut p = Packet::with_client(68, id);
    p.write_byte(33);
    for v in [e.weapon_exp, e.weapon_level, e.clothes_exp, e.clothes_level, e.hat_exp, e.hat_level] {
        p.write_int(v);
    }
    c.send(&mut p);
}

/// The PetInventory part of PlayerEquipInventory.UpdatePlayerProperties: the active pet's
/// totals, the evolution (PetFightProperty) and pet-equip (PetMoeProperty) bonuses as
/// (attack, defence, agility, luck, hp) and the moe guard (GamePlayer.HoGiap).
pub fn property_bonus(world: &World, d: &PlayerData) -> ([i32; 5], i32) {
    let mut v = [0i32; 5];
    let mut guard = 0;
    let Some(pet) = d.pets.active_pet() else { return (v, guard) };
    v[0] += pet.total_attack(world);
    v[1] += pet.total_defence(world);
    v[2] += pet.total_agility(world);
    v[3] += pet.total_luck(world);
    v[4] += pet.total_blood();
    let t = &world.tables.pets;
    if let Some(f) = t.fight.get(&d.row.i32("evolutionGrade")) {
        v[0] += f.attack;
        v[1] += f.defence;
        v[2] += f.agility;
        v[3] += f.lucky;
        v[4] += f.blood;
    }
    let e = &d.pets.eat;
    for eq in &pet.equips {
        match eq.eq_type {
            0 => {
                if let Some(m) = t.moe.get(&e.weapon_level) {
                    v[0] += m.attack;
                    v[3] += m.lucky;
                }
            }
            1 => {
                if let Some(m) = t.moe.get(&e.hat_level) {
                    v[1] += m.defence;
                    guard += m.guard;
                }
            }
            2 => {
                if let Some(m) = t.moe.get(&e.clothes_level) {
                    v[2] += m.agility;
                    v[4] += m.blood;
                }
            }
            _ => {}
        }
    }
    (v, guard)
}

/// PetInventory.ReduceHunger (GameStart): the equipped pet loses 40 (100 from level 60) hunger
/// while it has at least 100; UpdatePet sends it.
pub fn reduce_hunger(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let s = sink(world, c, d);
    let Some(i) = d.pets.equipped_idx() else { return };
    let p = &mut d.pets.arena[i];
    if p.hunger >= 100 {
        p.hunger -= if p.level >= 60 { 100 } else { 40 };
        p.dirty = true;
        let place = p.place;
        // UpdatePet(pet, place): every bag pet whose Place matches is replaced; one OnPlaceChanged
        // per non-null slot
        for k in 0..CAPACITY as usize {
            if let Some(j) = d.pets.slots[k] {
                let n = d.pets.arena[j].place;
                if n == place {
                    d.pets.slots[k] = Some(i);
                }
                d.pets.on_place_changed(&s, n);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The PET (68) handlers
// ---------------------------------------------------------------------------------------------

fn tr(world: &World, k: &str, args: &[&dyn std::fmt::Display]) -> String {
    crate::bag::tr(world, k, args)
}

/// WorldMgr.SendSysNotice(msg) (code 10 [3, msg] to this server's players), then to the Center.
fn sys_notice_to_center(world: &World, msg: &str) {
    let mut p = Packet::new(10);
    p.write_int(3);
    p.write_string(msg);
    let clients: Vec<_> = world.players.lock().values().cloned().collect();
    for c in clients {
        c.send(&mut p.clone());
    }
    world.send_center(&mut p);
}

/// GamePlayer.GetItemByTemplateID: (bag type, place) in equip (from 31), prop, consortia, bank.
fn find_item(d: &PlayerData, template_id: i32) -> Option<(i32, i32)> {
    for (bt, min) in [(0, 31), (1, 0), (11, 0), (51, 0)] {
        let b = d.bag(bt)?;
        if let Some(pl) = (min..b.capacity).find(|&i| b.get(i).map(|x| x.template_id == template_id).unwrap_or(false)) {
            return Some((bt, pl));
        }
    }
    None
}

/// GamePlayer.RemoveCountFromStack(item, count): from the item's own bag (equip otherwise).
/// An item of another bag fails (AbstractInventory checks item.BagType).
fn remove_count_from_stack(d: &mut PlayerData, bt: i32, place: i32, count: i32) -> bool {
    if ![0, 1, 11, 51].contains(&bt) {
        return false;
    }
    d.bag_mut(bt).map(|b| b.remove_count_from_stack(place, count)).unwrap_or(false)
}

/// PetHandler (68): grade 25 or more, then the sub-type handler. Sub-type 1 reads another
/// player's pets, so it locks on its own.
pub async fn handle(world: &World, client: &Arc<ClientHandle>, me: &crate::player::GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    {
        let g = me.data.lock().await;
        let Some(d) = g.as_ref() else { return Ok(()) };
        if d.row.i32("Grade") < 25 {
            out::send_message(client, 0, &tr(world, "PetHandler.Msg23", &[]));
            return Ok(());
        }
    }
    let sub = pkg.read_byte()?;
    if sub == 1 {
        return update_pet_view(world, client, me, pkg).await;
    }
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let r = match sub {
        2 => add_pet(world, client, d, pkg).await,
        4 => feed_pet(world, client, d, pkg).await,
        5 => refresh_pet(world, client, d, pkg).await,
        6 => adopt_pet(world, client, d, pkg).await,
        7 => equip_skill_pet(world, client, d, pkg).await,
        8 => release_pet(world, client, d, pkg).await,
        9 => rename_pet(world, client, d, pkg).await,
        17 => fight_pet(world, client, d, pkg).await,
        18 => revert_pet(world, client, d, pkg).await,
        20 => add_pet_equip(world, client, d, pkg).await,
        21 => del_pet_equip(world, client, d, pkg).await,
        22 => rising_star(world, client, d, pkg).await,
        23 => evolution(world, client, d, pkg).await,
        33 => eat_pet(world, client, d, pkg).await,
        19 => crate::farm::buy_pet_exp_item(world, client, d, pkg).await,
        _ => {
            tracing::error!("LoadCommandHandler code024: {sub}");
            println!("______________ERROR______________");
            println!("LoadCommandHandler not found!");
            println!("_______________END_______________");
            Ok(())
        }
    };
    if let Err(e) = r {
        // PetLogicProcessor's catch
        tracing::error!("PetLogicProcessor PackageType {sub}: OnGameData is Error: {e:#}");
    }
    Ok(())
}

/// SendPetInfo(id, zoneId, pets, eatpet): 68/1 without the skill count (C# writes the skill
/// pairs without it).
fn send_pet_info(c: &ClientHandle, id: i32, zone: i32, pets: &[Pet], eat: Option<&EatPets>) {
    let mut p = Packet::with_client(68, id);
    p.write_byte(1);
    p.write_int(id);
    p.write_int(zone);
    p.write_int(pets.len() as i32);
    for pet in pets {
        p.write_int(pet.place);
        p.write_bool(true);
        if pet.write_body(&mut p, false, false).is_none() {
            tracing::error!("SendPetInfo: bad Skill/SkillEquip on pet {} (int.Parse throws in C#)", pet.id);
            return;
        }
    }
    p.write_int(eat.map(|e| e.weapon_level).unwrap_or(0));
    p.write_int(eat.map(|e| e.clothes_level).unwrap_or(0));
    p.write_int(eat.map(|e| e.hat_level).unwrap_or(0));
    c.send(&mut p);
}

/// UpdatePet (1): an online player's IsExit pets, or the DB's (with PetEquips), in packets of 20.
async fn update_pet_view(world: &World, client: &Arc<ClientHandle>, me: &crate::player::GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let player_id = pkg.read_int()?;
    let online = if player_id == me.id { client.player() } else { world.client_of(player_id).and_then(|c| c.player()) };
    let got: Option<(Vec<Pet>, Option<EatPets>)> = match online {
        Some(pl) => pl.data.lock().await.as_ref().map(|d| (d.pets.pets().into_iter().cloned().collect(), Some(d.pets.eat.clone()))),
        None => {
            let vip = me.data.lock().await.as_ref().map(|d| d.row.i32("VIPLevel")).unwrap_or(0);
            let pets: Vec<Pet> = crate::player::rows(world, DbName::Player, "SP_Get_UserPet_By_ID", &[("@UserID", player_id.into())])
                .await
                .iter()
                .map(|r| {
                    let mut p = Pet::from_row(r);
                    p.vip_level = vip;
                    p.equips = deserialize_equips(world, p.eq_pets.as_deref());
                    p
                })
                .collect();
            let eat = crate::player::rows(world, DbName::Player, "SP_Sys_Eat_Pets_All", &[("@ID", player_id.into())]).await.first().map(EatPets::from_row);
            Some((pets, eat))
        }
    };
    let Some((pets, Some(eat))) = got else { return Ok(()) };
    let zone = world.config.server_id;
    if pets.len() > 20 {
        for chunk in pets.chunks(20) {
            send_pet_info(client, player_id, zone, chunk, Some(&eat));
        }
    } else {
        send_pet_info(client, player_id, zone, &pets, Some(&eat));
    }
    Ok(())
}

/// AddPet (2): a pet egg item (Template.Property5 = pet template) hatches into the first empty
/// slot.
async fn add_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let place = pkg.read_int()?;
    let bag_type = pkg.read_int()?;
    let id = d.id();
    let num = d.pets.find_first_empty_slot();
    if d.row.i32("Grade") < 25 {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg2", &[]));
        return Ok(());
    }
    if num == -1 {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg3", &[]));
        return Ok(());
    }
    let Some(item) = d.bag(bag_type).and_then(|b| b.get(place)).cloned() else {
        anyhow::bail!("AddPet: no item at {bag_type}/{place} (NullReferenceException)");
    };
    let property5 = item.template.map(|t| t.property5).unwrap_or(0);
    let Some(info) = world.tables.pets.templates.get(&property5).cloned() else {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg4", &[]));
        return Ok(());
    };
    let vip = d.row.i32("VIPLevel");
    let Some(mut pet) = create_pet(world, &info, id, num, max_level_by_grade(world, d), vip) else {
        anyhow::bail!("AddPet: CreatePet failed");
    };
    pet.is_exit = true;
    pet.equips = Vec::new();
    pet.base_prop = Some(pet.to_json(world));
    pet.vip_level = vip;
    let s = sink(world, client, d);
    d.pets.add_pet_to(world, &s, pet, num);
    if remove_count_from_stack(d, bag_type, place, 1) {
        crate::bag::commit_bag(world, client, d, bag_type).await;
    }
    if info.star_level > 4 {
        let msg = tr(world, "PetHandler.Msg5", &[&d.row.str("NickName"), &info.name, &info.star_level]);
        sys_notice_to_center(world, &msg);
    } else {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg6", &[&info.name, &info.star_level]));
    }
    save(world, d, false).await;
    let mut p = Packet::with_client(68, id);
    p.write_byte(2);
    p.write_int(info.template_id);
    p.write_bool(true);
    client.send(&mut p);
    Ok(())
}

/// FeedPet (4): food (or the recycled-pet item 334100) gives exp and hunger. The food is taken
/// from the store bag only (StoreBag.RemoveCountFromStack of an item of another bag fails).
async fn feed_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let item_place = pkg.read_int()?;
    let bag_type = pkg.read_int()?;
    let place = pkg.read_int()?;
    let Some(item) = d.bag(bag_type).and_then(|b| b.get(item_place)).cloned() else {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg9", &[]));
        return Ok(());
    };
    let max_hunger = world.tables.pets.config_i32("MaxHunger");
    let by_grade = max_level_by_grade(world, d);
    let Some(i) = d.pets.idx(place) else { anyhow::bail!("FeedPet: no pet at {place} (NullReferenceException)") };
    let t = item.template;
    let mut needed = item.count;
    let exp_item = t.map(|t| t.property2).unwrap_or(0);
    let hunger_item = t.map(|t| t.property1).unwrap_or(0);
    let hunger_add = needed * hunger_item;
    let total_hunger = hunger_add + d.pets.arena[i].hunger;
    let mut exp = needed * exp_item;
    let mut msg = String::new();
    let vip = d.row.i32("VIPLevel");
    let s = sink(world, client, d);
    {
        let pet = &mut d.pets.arena[i];
        if item.template_id == 334100 {
            exp = item.defend_compose;
            pet.break_grade = pet.break_grade.max(item.hole[0]);
            pet.break_blood = pet.break_blood.max(item.blood);
            pet.break_attack = pet.break_attack.max(item.hole[1]);
            pet.break_defence = pet.break_defence.max(item.hole[2]);
            pet.break_agility = pet.break_agility.max(item.hole[3]);
            pet.break_luck = pet.break_luck.max(item.hole[4]);
            pet.dirty = true;
        }
    }
    let max_by_grade = by_grade.min(d.pets.arena[i].max_level());
    if d.pets.arena[i].level < max_by_grade {
        let pt = &world.tables.pets;
        exp += d.pets.arena[i].gp;
        let current = d.pets.arena[i].level;
        let next = pt.get_level(exp, max_by_grade);
        let max_gp = pt.get_gp(next + 1, max_by_grade);
        let gp_max_lv = pt.get_gp(max_by_grade, max_by_grade);
        let final_exp = exp;
        if exp > gp_max_lv {
            exp -= gp_max_lv;
            if exp >= exp_item && exp_item != 0 {
                needed -= (exp as f64 / exp_item as f64).ceil() as i32;
            }
        }
        {
            let pet = &mut d.pets.arena[i];
            pet.gp = final_exp.min(gp_max_lv);
            pet.level = next;
            pet.max_gp = if max_gp == 0 { gp_max_lv } else { max_gp };
            pet.hunger = total_hunger.min(max_hunger);
            pet.dirty = true;
            if current < next {
                update_evolution_pet(world, pet, next, max_by_grade, vip);
                msg = tr(world, "FeedPet.Success", &[&pet.name.clone().unwrap_or_default(), &next]);
            }
        }
        if bag_type == 12 {
            let removed = if item.template_id == 334100 { d.store.remove_at(item_place).is_some() } else { d.store.remove_count_from_stack(item_place, needed) };
            if removed {
                crate::bag::commit_bag(world, client, d, 12).await;
            }
        }
        if item.template_id != 334100 {
            crate::quest::fire(world, client, d, crate::quest::Ev::UsingItem { template_id: item.template_id });
        }
        let pet = &mut d.pets.arena[i];
        pet.hunger = total_hunger.min(max_hunger);
        let pp = pet.place;
        d.pets.update_pet(&s, pp);
        save(world, d, false).await;
        props::update_player_properties(world, client, d).await;
    } else if d.pets.arena[i].hunger < max_hunger {
        let pet = &mut d.pets.arena[i];
        pet.hunger = total_hunger.min(max_hunger);
        pet.dirty = true;
        if bag_type == 12 && d.store.remove_count_from_stack(item_place, needed) {
            crate::bag::commit_bag(world, client, d, 12).await;
        }
        msg = tr(world, "PetHandler.Msg10", &[&hunger_add]);
        let pp = d.pets.arena[i].place;
        d.pets.update_pet(&s, pp);
        save(world, d, false).await;
        props::update_player_properties(world, client, d).await;
    } else {
        msg = tr(world, "PetHandler.Msg11", &[]);
    }
    if !msg.is_empty() {
        out::send_message(client, 0, &msg);
    }
    Ok(())
}

/// SendRefreshPet: 68/5 (only when there are pets); a trailing 0 until IsFistGetPet.
fn send_refresh_pet(c: &ClientHandle, d: &PlayerData, pets: &[Pet], refresh_btn: bool) {
    if pets.is_empty() {
        return;
    }
    let mut p = Packet::with_client(68, d.id());
    p.write_byte(5);
    p.write_bool(refresh_btn);
    p.write_int(pets.len() as i32);
    for pet in pets {
        p.write_int(pet.place);
        p.write_int(pet.template_id);
        p.write_string(pet.name.as_deref().unwrap_or(""));
        for v in [pet.attack, pet.defence, pet.luck, pet.agility, pet.blood, pet.damage, pet.guard] {
            p.write_int(v);
        }
        for v in [pet.attack_grow, pet.defence_grow, pet.luck_grow, pet.agility_grow, pet.blood_grow, pet.damage_grow, pet.guard_grow] {
            p.write_int(v);
        }
        p.write_int(pet.level);
        p.write_int(pet.gp);
        p.write_int(pet.max_gp);
        p.write_int(pet.hunger);
        p.write_int(pet.mp);
        let Some(skills) = Pet::pairs(&pet.skill) else {
            tracing::error!("SendRefreshPet: bad Skill on pet template {} (int.Parse throws in C#)", pet.template_id);
            return;
        };
        p.write_int(skills.len() as i32);
        for (a, b) in skills {
            p.write_int(a);
            p.write_int(b);
        }
        p.write_int(10);
        p.write_int(10);
        p.write_int(100);
    }
    if !d.row.bool("IsFistGetPet") {
        p.write_int(0);
    }
    c.send(&mut p);
}

/// GetAdoptPet(vipLv): the adopt pets with IsExit, plus a new CreateNewPet each call.
fn get_adopt_pets(world: &World, d: &PlayerData) -> Vec<Pet> {
    let mut list: Vec<Pet> = d.pets.adopt.iter().flatten().map(|&i| &d.pets.arena[i]).filter(|p| p.is_exit).cloned().collect();
    if let Some(p) = create_new_pet(world, d.row.i32("VIPLevel")) {
        list.push(p);
    }
    list
}

/// RefereshPet (5): show the adopt list, or (refreshBtn) pay (free item / money) for a new one.
async fn refresh_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let refresh_btn = pkg.read_bool()?;
    let cost = world.tables.pets.config_i32("AdoptRefereshCost");
    let free_id = world.tables.pets.config_i32("FreeRefereshID");
    let has_free = (0..d.prop.capacity).any(|i| d.prop.get(i).map(|x| x.template_id == free_id).unwrap_or(false));
    let mut lists = get_adopt_pets(world, d);
    if refresh_btn {
        let mut can_add_score = true;
        if has_free {
            // PropBag.RemoveTemplate then GamePlayer.RemoveTemplate: two items go
            d.prop.remove_template(free_id, 1);
            crate::quest::player_remove_template(world, d, free_id, 1);
            crate::bag::commit_bags(world, client, d, &[0, 1, 11, 51]).await;
            can_add_score = false;
        } else if !crate::actives::money_direct(world, client, d, cost).await {
            return Ok(());
        }
        if can_add_score {
            add_pet_score(client, d, (cost as f64 * 0.1) as i32);
        }
        lists = create_adopt_list(world, d.id(), max_level_by_grade(world, d), d.row.i32("VIPLevel"));
        clear_adopt_pets(world, d).await;
        for p in &lists {
            let place = p.place;
            d.pets.add_adopt_pet_to(p.clone(), place);
        }
    }
    send_refresh_pet(client, d, &lists, refresh_btn);
    Ok(())
}

/// GamePlayer.AddPetScore.
pub fn add_pet_score(c: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    if value > 0 {
        let mut v = d.row.i32("petScore").wrapping_add(value);
        if v == i32::MIN {
            v = i32::MAX;
            out::send_message(c, 0, "Vượt quá giới hạn petScore");
        }
        d.row.set("petScore", v);
        props::on_properties_changed(c, d);
        return value;
    }
    0
}

/// PetInventory.ClearAdoptPets: SP_Clear_AdoptPet for the saved ones, every slot emptied.
pub async fn clear_adopt_pets(world: &World, d: &mut PlayerData) {
    for k in 0..A_CAPACITY as usize {
        if let Some(i) = d.pets.adopt[k] {
            let id = d.pets.arena[i].id;
            if id > 0 {
                if let Err(e) = world.db.call(DbName::Player, "SP_Clear_AdoptPet", &[("@ID", id.into())]).await {
                    tracing::error!("SP_Clear_AdoptPet: {e:#}");
                }
            }
        }
        d.pets.adopt[k] = None;
    }
}

/// AdoptPet (6): an adopt-list pet moves into the bag.
async fn adopt_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let num = pkg.read_int()?;
    let num2 = d.pets.find_first_empty_slot();
    if num2 == -1 {
        let l = get_adopt_pets(world, d);
        send_refresh_pet(client, d, &l, false);
        out::send_message(client, 0, "Số lượng pet đã đạt giới hạn!");
        return Ok(());
    }
    if num < 0 {
        let l = get_adopt_pets(world, d);
        send_refresh_pet(client, d, &l, false);
        out::send_message(client, 0, "Không tìm thấy pet này!");
        return Ok(());
    }
    let Some(i) = (num < A_CAPACITY).then(|| d.pets.adopt[num as usize]).flatten() else {
        anyhow::bail!("AdoptPet: no adopt pet {num} (NullReferenceException)");
    };
    let vip = d.row.i32("VIPLevel");
    let old_id = d.pets.arena[i].id;
    {
        let p = &mut d.pets.arena[i];
        p.vip_level = vip;
        p.equips = Vec::new();
        p.dirty = true;
    }
    if old_id > 0 {
        if let Err(e) = world.db.call(DbName::Player, "SP_Remove_User_AdoptPet", &[("@ID", old_id.into())]).await {
            tracing::error!("SP_Remove_User_AdoptPet: {e:#}");
        }
        d.pets.arena[i].id = 0;
    }
    let json = d.pets.arena[i].to_json(world);
    d.pets.arena[i].base_prop = Some(json);
    let s = sink(world, client, d);
    if d.pets.add_idx_to(world, &s, i, num2) {
        let tid = d.pets.arena[i].template_id;
        match world.tables.pets.templates.get(&tid) {
            Some(t) if t.star_level > 3 || t.kind_id >= 5 => {
                let msg = format!("[{}] Người chơi [{}] may mắn bắt được {} {} sao.", world.config.zone_name, d.row.str("NickName"), t.name, t.star_level);
                sys_notice_to_center(world, &msg);
            }
            Some(_) => out::send_message(client, 0, "Bắt thành công."),
            None => anyhow::bail!("AdoptPet: no pet template {tid} (NullReferenceException)"),
        }
        crate::quest::fire(world, client, d, crate::quest::Ev::AdoptPet);
    }
    save(world, d, false).await;
    // RemoveAdoptPet
    if let Some(k) = d.pets.adopt.iter().position(|x| *x == Some(i)) {
        d.pets.adopt[k] = None;
    }
    Ok(())
}

/// EquipSkillPet (7): a skill into a skill slot (slot 4 needs VIP 7). The skill is not checked
/// against the pet's skills.
async fn equip_skill_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let place = pkg.read_int()?;
    let kill_id = pkg.read_int()?;
    let index = pkg.read_int()?;
    if index == 4 && d.row.i32("VIPLevel") < 7 {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg181", &[]));
        return Ok(());
    }
    if !(0..CAPACITY).contains(&place) {
        anyhow::bail!("EquipSkillPet: place {place} (IndexOutOfRangeException)");
    }
    let s = sink(world, client, d);
    let Some(i) = d.pets.idx(place) else { return Ok(()) };
    let skill = format!("{kill_id},{index}");
    let mut list = d.pets.arena[i].get_skill_equip();
    let set = |list: &mut Vec<String>, cur: &str| -> String {
        if (0..list.len() as i32).contains(&index) {
            list[index as usize] = skill.clone();
            list.join("|")
        } else {
            tracing::error!("SetSkillEquip: index {index} out of range");
            cur.to_string()
        }
    };
    if kill_id != 0 {
        for cur in &list {
            let id = cur.split(',').next().unwrap_or("");
            if id == "-1" {
                continue;
            }
            if id == kill_id.to_string() {
                out::send_message(client, 0, &tr(world, "PetHandler.Msg18", &[]));
                return Ok(());
            }
        }
    }
    let cur = d.pets.arena[i].skill_equip.clone().unwrap_or_default();
    let v = set(&mut list, &cur);
    d.pets.arena[i].skill_equip = Some(v);
    d.pets.arena[i].dirty = true;
    d.pets.on_place_changed(&s, place);
    Ok(())
}

/// ReleasePet (8): the pet leaves (its equips come back as items); WashGetCount x 12656 by mail.
async fn release_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let place = pkg.read_int()?;
    let s = sink(world, client, d);
    let idx = d.pets.idx(place);
    if let Some(eqs) = d.pets.remove_place(&s, place) {
        equips_to_items(world, client, d, &eqs).await;
        let i = idx.unwrap_or(0);
        let (pid, tid) = (d.pets.arena[i].id, d.pets.arena[i].template_id);
        if let Err(e) = world.db.call(DbName::Player, "SP_Update_User_AdoptPet", &[("@ID", pid.into())]).await {
            tracing::error!("SP_Update_User_AdoptPet: {e:#}");
        }
        let Some(info) = world.tables.pets.templates.get(&tid) else { anyhow::bail!("ReleasePet: no pet template {tid} (NullReferenceException)") };
        if info.wash_get_count > 0 {
            if let Some(t) = world.template(12656) {
                let mut item = ItemInfo::create_from_template(t, info.wash_get_count, 105);
                item.is_binds = true;
                crate::store::send_item_to_mail(world, client, d, &item, "", "", 0).await;
                out::send_message(client, 0, &format!("Nhận được: {}x{}", t.name, item.count));
            }
        }
    }
    out::send_message(client, 0, &tr(world, "PetHandler.Msg19", &[]));
    save(world, d, false).await;
    Ok(())
}

/// PetInventory.ChangeEqPetToItem for each equip: a bound, used item (GamePlayer.AddTemplate).
async fn equips_to_items(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, eqs: &[PetEquip]) {
    for eq in eqs {
        let Some(t) = world.template(eq.eq_template_id) else { continue };
        let mut item = ItemInfo::create_from_template(t, 1, 105);
        item.is_binds = true;
        item.is_used = true;
        item.valid_date = eq.valid_date;
        item.begin_date = eq.start_time;
        crate::mail::add_template_item(world, client, d, item).await;
    }
}

/// RenamePet (9): ChangeNameCost money; the slot is sent even when empty.
async fn rename_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let place = pkg.read_int()?;
    let name = pkg.read_string()?;
    let cost = world.tables.pets.config_i32("ChangeNameCost");
    if crate::actives::money_direct(world, client, d, cost).await {
        if !(0..CAPACITY).contains(&place) {
            anyhow::bail!("RenamePet: place {place} (IndexOutOfRangeException)");
        }
        let s = sink(world, client, d);
        if let Some(p) = d.pets.get_mut(place) {
            p.name = Some(name);
            p.dirty = true;
        }
        d.pets.on_place_changed(&s, place);
        out::send_message(client, 0, &tr(world, "PetHandler.Msg20", &[]));
    }
    Ok(())
}

/// FightPet (17): equip / unequip a pet for fights.
async fn fight_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let place = pkg.read_int()?;
    let is_equip = pkg.read_bool()?;
    let Some(pet) = d.pets.get(place) else { return Ok(()) };
    if pet.level > max_level_by_grade(world, d) && !pet.is_equip {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg21", &[]));
        return Ok(());
    }
    let s = sink(world, client, d);
    if d.pets.equip_pet(&s, place, is_equip) {
        props::update_player_properties(world, client, d).await;
    } else {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg22", &[]));
    }
    Ok(())
}

/// PetInventory.OnChangedPetEquip: UpdatePlayerProperties when the pet is equipped, then
/// OnPlaceChanged.
async fn on_changed_pet_equip(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, place: i32) {
    if d.pets.get(place).map(|p| p.is_equip).unwrap_or(false) {
        props::update_player_properties(world, client, d).await;
    }
    let s = sink(world, client, d);
    d.pets.on_place_changed(&s, place);
}

/// PetInventory.RemoveEqPet: the equip of that type back as an item.
async fn remove_eq_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, place: i32, eq_place: i32) -> bool {
    let Some(p) = d.pets.get_mut(place) else { return false };
    let Some(k) = p.equips.iter().position(|e| e.eq_type == eq_place) else { return false };
    let eq = p.equips.remove(k);
    equips_to_items(world, client, d, std::slice::from_ref(&eq)).await;
    true
}

/// RevertPet (18): RecycleCost money; the pet goes back to its BaseProp at level 1 and an item
/// 334100 keeps its GP, MaxGP and break stats.
async fn revert_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let place = pkg.read_int()?;
    let cost = world.tables.pets.config_i32("RecycleCost");
    if !crate::actives::money_direct(world, client, d, cost).await {
        return Ok(());
    }
    let Some(cur) = d.pets.get(place).cloned() else { return Ok(()) };
    let ogr: Option<serde_json::Value> = cur.base_prop.as_deref().filter(|s| !s.trim().is_empty()).and_then(|s| serde_json::from_str(s).ok()).filter(|v: &serde_json::Value| v.is_object());
    let Some(ogr) = ogr else {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg7", &[]));
        return Ok(());
    };
    let gi = |k: &str| ogr.get(k).and_then(|x| x.as_i64()).unwrap_or(0) as i32;
    let gs = |k: &str| ogr.get(k).and_then(|x| x.as_str()).map(|s| s.to_string());
    if let Some(t) = world.template(334100) {
        let mut item = ItemInfo::create_from_template(t, 1, 102);
        item.is_binds = true;
        item.defend_compose = cur.gp;
        item.agility_compose = cur.max_gp;
        item.hole[0] = cur.break_grade;
        item.hole[1] = cur.break_attack;
        item.hole[2] = cur.break_defence;
        item.hole[3] = cur.break_agility;
        item.hole[4] = cur.break_luck;
        item.blood = cur.break_blood;
        let clone = item.clone();
        if d.prop.add_template(&clone, 1, 0, d.prop.capacity - 1) {
            crate::bag::commit_bag(world, client, d, 1).await;
        } else {
            let full = tr(world, "UserChangeItemPlaceHandler.full", &[]);
            crate::store::send_item_to_mail(world, client, d, &item, &full, &full, crate::mail::MAIL_TYPE_ITEM_OVERDUE).await;
            crate::mail::send_mail_response(world, d.id(), crate::mail::MAIL_RESP_RECEIVER);
        }
    }
    {
        let Some(p) = d.pets.get_mut(place) else { return Ok(()) };
        p.break_grade = gi("breakGrade");
        p.break_attack = gi("breakAttack");
        p.break_defence = gi("breakDefence");
        p.break_agility = gi("breakAgility");
        p.break_luck = gi("breakLuck");
        p.break_blood = gi("breakBlood");
        p.attack = gi("Attack");
        p.defence = gi("Defence");
        p.agility = gi("Agility");
        p.luck = gi("Luck");
        p.blood = gi("Blood");
        p.attack_grow = gi("AttackGrow");
        p.defence_grow = gi("DefenceGrow");
        p.agility_grow = gi("AgilityGrow");
        p.luck_grow = gi("LuckGrow");
        p.blood_grow = gi("BloodGrow");
        p.template_id = gi("TemplateID");
        p.skill = gs("Skill");
        p.skill_equip = gs("SkillEquip");
        p.gp = 0;
        p.level = 1;
        p.max_gp = 55;
        p.dirty = true;
    }
    let pp = cur.place;
    for k in 0..3 {
        remove_eq_pet(world, client, d, pp, k).await;
    }
    on_changed_pet_equip(world, client, d, pp).await;
    out::send_message(client, 0, &tr(world, "PetHandler.Msg8", &[]));
    let s = sink(world, client, d);
    d.pets.update_pet(&s, pp);
    save(world, d, false).await;
    Ok(())
}

/// AddPetEquip (20): a pet equip item (category 50-52) onto the pet, one per type, three at most.
async fn add_pet_equip(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let bag_type = pkg.read_int()?;
    let slot = pkg.read_int()?;
    let place = pkg.read_int()?;
    let Some(item) = d.bag(bag_type).and_then(|b| b.get(slot)).cloned() else {
        out::send_message(client, 0, &tr(world, "AddPetEquip.WrongItem", &[]));
        return Ok(());
    };
    let cat = item.template.map(|t| t.category_id).unwrap_or(0);
    if !(item.template.is_some() && (50..=52).contains(&cat) && item.is_valid_item()) {
        out::send_message(client, 0, &tr(world, "AddPetEquip.WrongItem", &[]));
        return Ok(());
    }
    let need = item.template.map(|t| t.property2).unwrap_or(0);
    if d.pets.get(place).map(|p| p.level < need).unwrap_or(true) {
        out::send_message(client, 0, &tr(world, "AddPetEquip.WrongLevel", &[]));
        return Ok(());
    }
    let mut item = item;
    let mut start_local = false;
    if !item.is_used {
        item.is_used = true;
        item.begin_date = crate::world::now();
        start_local = true;
        if let Some(b) = d.bag_mut(bag_type) {
            if let Some(x) = b.get_mut(slot) {
                x.is_used = true;
                x.begin_date = item.begin_date;
                x.dirty = true;
            }
        }
    }
    let eq_type = match cat {
        51 => 1,
        52 => 2,
        _ => 0,
    };
    let added = match d.pets.get_mut(place) {
        Some(p) if p.equips.len() != 3 && !p.equips.iter().any(|e| e.eq_type == eq_type) => {
            p.equips.push(PetEquip { eq_type, eq_template_id: item.template_id, start_time: item.begin_date, start_local, valid_date: item.valid_date });
            true
        }
        _ => false,
    };
    if added {
        if let Some(b) = d.bag_mut(bag_type) {
            b.take_out_at(slot);
        }
        crate::bag::commit_bag(world, client, d, bag_type).await;
        on_changed_pet_equip(world, client, d, place).await;
        save(world, d, false).await;
        out::send_message(client, 0, &tr(world, "Trang bị vật phẩm PET thành công!", &[]));
    } else {
        out::send_message(client, 0, &tr(world, "Đã có lỗi sảy ra vui lòng liên hệ BQT!", &[]));
    }
    Ok(())
}

/// DelPetEquip (21): an equip back to the bag.
async fn del_pet_equip(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let num = pkg.read_int()?;
    let eq_place = pkg.read_int()?;
    if remove_eq_pet(world, client, d, num, eq_place).await {
        on_changed_pet_equip(world, client, d, num).await;
        let name = d.pets.get(num).and_then(|p| p.name.clone()).unwrap_or_default();
        crate::shop::add_log(world, d, "DEL_PET_EQUIP: ", &name).await;
    }
    Ok(())
}

/// PetRisingStar (22): star stones (11162) into star exp; at PetStarExp.Exp the pet becomes
/// NewID (a fresh CreatePet evolved to its level gives the grows and stats).
async fn rising_star(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let templete_id = pkg.read_int()?;
    let mut count = pkg.read_int()?;
    let pet_place = pkg.read_int()?;
    let mut success = false;
    if d.pets.get(pet_place).is_none() {
        out::send_message(client, 0, &tr(world, "PetRisingStar.PetNotFound", &[]));
    } else {
        let rising = 11162;
        match find_item(d, templete_id) {
            None => out::send_message(client, 0, &tr(world, "PetRisingStar.ItemNotFound", &[])),
            Some((bt, ipl)) => {
                let cur_tid = d.pets.get(pet_place).map(|p| p.template_id).unwrap_or(0);
                match world.tables.pets.star_exp.get(&cur_tid).copied() {
                    None => out::send_message(client, 0, &tr(world, "PetRisingStar.UnSupport", &[])),
                    Some((star_exp, new_id)) => {
                        let item = d.bag(bt).and_then(|b| b.get(ipl)).cloned().unwrap();
                        if item.template_id == rising {
                            if item.count < count {
                                count = item.count;
                            }
                            let p2 = item.template.map(|t| t.property2).unwrap_or(0);
                            let exp = p2 * count;
                            let cur_star = d.pets.get(pet_place).map(|p| p.current_star_exp).unwrap_or(0);
                            let total = cur_star + exp;
                            let vip = d.row.i32("VIPLevel");
                            if total >= star_exp {
                                let need = star_exp - cur_star;
                                if need < exp && p2 != 0 {
                                    count = (exp - need) / p2;
                                }
                                if remove_count_from_stack(d, bt, ipl, count) {
                                    crate::bag::commit_bag(world, client, d, bt).await;
                                    let by_grade = max_level_by_grade(world, d);
                                    let cur = d.pets.get(pet_place).cloned().unwrap();
                                    d.pets.get_mut(pet_place).unwrap().current_star_exp = 0;
                                    if let Some(info) = world.tables.pets.templates.get(&new_id) {
                                        if let Some(mut np) = create_pet(world, info, cur.user_id, cur.place, cur.level, vip) {
                                            let json = np.to_json(world);
                                            np.level = cur.level;
                                            np.vip_level = vip;
                                            update_evolution_pet(world, &mut np, cur.level, by_grade, vip);
                                            let p = d.pets.get_mut(pet_place).unwrap();
                                            p.base_prop = Some(json);
                                            p.template_id = np.template_id;
                                            p.attack_grow = np.attack_grow;
                                            p.defence_grow = np.defence_grow;
                                            p.agility_grow = np.agility_grow;
                                            p.luck_grow = np.luck_grow;
                                            p.blood_grow = np.blood_grow;
                                            p.damage_grow = np.damage_grow;
                                            p.guard_grow = np.guard_grow;
                                            p.attack = np.attack;
                                            p.defence = np.defence;
                                            p.agility = np.agility;
                                            p.luck = np.luck;
                                            p.blood = np.blood;
                                            p.damage = np.damage;
                                            p.guard = np.guard;
                                            success = true;
                                        }
                                    }
                                    d.pets.get_mut(pet_place).unwrap().dirty = true;
                                }
                            } else if remove_count_from_stack(d, bt, ipl, count) {
                                crate::bag::commit_bag(world, client, d, bt).await;
                                let p = d.pets.get_mut(pet_place).unwrap();
                                p.current_star_exp = total;
                                p.dirty = true;
                            }
                            let s = sink(world, client, d);
                            let pp = d.pets.get(pet_place).map(|p| p.place).unwrap_or(pet_place);
                            d.pets.update_pet(&s, pp);
                        } else {
                            out::send_message(client, 0, &tr(world, "PetRisingStar.ItemNotFound", &[]));
                        }
                    }
                }
            }
        }
    }
    let mut p = Packet::with_client(68, d.id());
    p.write_byte(22);
    p.write_bool(success);
    client.send(&mut p);
    Ok(())
}

/// PetEvolution (23): evolution stones (11163) into PlayerCharacter.evolutionExp/Grade.
async fn evolution(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let tid = pkg.read_int()?;
    let mut count = pkg.read_int()?;
    if tid != 11163 {
        return Ok(());
    }
    let mut exp = 0;
    let food = find_item(d, tid).and_then(|(bt, pl)| d.bag(bt).and_then(|b| b.get(pl)).cloned());
    if let Some(f) = &food {
        if count > 0 {
            if f.count < count {
                count = f.count;
            }
            exp = f.template.map(|t| t.property2).unwrap_or(0) * count;
        }
    }
    if exp > 0 {
        let food = food.unwrap();
        let mut up = false;
        let grade = d.row.i32("evolutionGrade");
        let total = d.row.i32("evolutionExp") + exp;
        let max = world.tables.pets.fight.len() as i32;
        for i in grade..=max {
            if let Some(f) = world.tables.pets.fight.get(&(i + 1)) {
                if f.exp <= total {
                    d.row.set("evolutionGrade", i + 1);
                    up = true;
                }
            }
        }
        d.row.set("evolutionExp", total);
        crate::quest::player_remove_template(world, d, tid, count);
        crate::bag::commit_bags(world, client, d, &[0, 1, 11, 51]).await;
        // food.Count after RemoveTemplate (the stack object; a removed stack keeps its count)
        let left = if food.count > count { food.count - count } else { food.count };
        let name = food.template.map(|t| t.name.clone()).unwrap_or_default();
        crate::shop::add_log(world, d, "PET_EVOLUTION: ", &format!("Count: {left}|Name: {name}")).await;
        props::update_player_properties(world, client, d).await;
        out::send_update_public_player(client, d);
        let mut p = Packet::with_client(68, d.id());
        p.write_byte(23);
        p.write_bool(up);
        client.send(&mut p);
    }
    Ok(())
}

/// EatPet (33): pets (type 1) or 201567 stones (type 2) into the weapon / clothes / hat moe
/// levels. Type 1 calls UpGrade once per pet with the running total.
async fn eat_pet(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let amor = pkg.read_int()?;
    let type_ = pkg.read_int()?;
    let eat_item = 201567;
    let e = d.pets.eat.clone();
    let hung = {
        let mut m = e.weapon_level.max(e.clothes_level).max(e.hat_level);
        if e.weapon_level == e.clothes_level && e.weapon_level == e.hat_level {
            m = -1;
        }
        m
    };
    if amor == 0 && hung == e.weapon_level {
        out::send_message(client, 0, "Vui lòng nâng cấp Áo hoặc Nón trước!");
        return Ok(());
    }
    if amor == 1 && hung == e.clothes_level {
        out::send_message(client, 0, "Vui lòng nâng cấp Vũ khí và Nón trước!");
        return Ok(());
    }
    if amor == 2 && hung == e.hat_level {
        out::send_message(client, 0, "Vui lòng nâng cấp Vũ khí và Áo trước!");
        return Ok(());
    }
    let mut total = 0i32;
    if type_ == 1 {
        let count = pkg.read_int()?;
        let s = sink(world, client, d);
        for _ in 0..count {
            let slot = pkg.read_int()?;
            let template_id = pkg.read_int()?;
            if let Some(p) = d.pets.get(slot) {
                if let Some(t) = world.tables.pets.templates.get(&template_id) {
                    total += (10f64.powi(t.star_level - 2) + 5.0 * ((p.level - 8) as f64).max(p.level as f64 * 0.2)) as i32;
                }
            }
            if let Some(eqs) = d.pets.remove_place(&s, slot) {
                equips_to_items(world, client, d, &eqs).await;
                up_grade(world, d, amor, type_, total, 0);
            }
        }
    } else {
        let mut count = pkg.read_int()?;
        let t = &world.tables.pets;
        let need_w = t.moe_need_exp(e.weapon_exp, e.weapon_level);
        let need_c = t.moe_need_exp(e.clothes_exp, e.clothes_level);
        let need_h = t.moe_need_exp(e.hat_exp, e.hat_level);
        let info = find_item(d, eat_item).and_then(|(bt, pl)| d.bag(bt).and_then(|b| b.get(pl)).cloned());
        let Some(info) = info.filter(|_| count > 0) else {
            out::send_message(client, 0, "Không đủ số lượng đá manh hóa!");
            return Ok(());
        };
        let p2 = info.template.map(|t| t.property2).unwrap_or(0);
        total += count * p2;
        let need = match amor {
            0 => need_w,
            1 => need_c,
            2 => need_h,
            _ => {
                out::send_message(client, 0, "Loại manh hóa không hợp lệ!.");
                return Ok(());
            }
        };
        if total > need {
            // (int)Math.Ceiling(decimal need / Property2)
            count = if p2 == 0 { 0 } else { (need as f64 / p2 as f64).ceil() as i32 };
            total = count * p2;
        }
        if crate::quest::player_remove_template(world, d, eat_item, count) {
            crate::bag::commit_bags(world, client, d, &[0, 1, 11, 51]).await;
            up_grade(world, d, amor, type_, total, p2);
        } else {
            out::send_message(client, 0, "Không đủ số lượng đá manh hóa!");
            return Ok(());
        }
    }
    send_eat_pets_info(client, d.id(), &d.pets.eat);
    props::update_player_properties(world, client, d).await;
    Ok(())
}

/// EatPet.UpGrade: the moe level of `amor` while PetMoeProperty(k + 1).Exp fits the exp.
fn up_grade(world: &World, d: &mut PlayerData, amor: i32, _type: i32, total: i32, _p2: i32) {
    let t = &world.tables.pets;
    let max = t.moe.len() as i32;
    let e = &mut d.pets.eat;
    let (exp_f, lv_f): (&mut i32, &mut i32) = match amor {
        0 => (&mut e.weapon_exp, &mut e.weapon_level),
        1 => (&mut e.clothes_exp, &mut e.clothes_level),
        2 => (&mut e.hat_exp, &mut e.hat_level),
        _ => return,
    };
    let mut exp = *exp_f + total;
    let old = *lv_f;
    for k in old..=max {
        if let Some(m) = t.moe.get(&(k + 1)) {
            if m.exp <= exp {
                *lv_f = k + 1;
                exp -= m.exp;
            }
        }
    }
    *exp_f = if *lv_f == max { 0 } else { exp };
    e.dirty = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_slots() {
        assert_eq!(active_equip_skill(1, 0), "0,0|-1,1|-1,2|-1,3|-1,4");
        assert_eq!(active_equip_skill(35, 7), "0,0|0,1|0,2|-1,3|0,4");
        assert_eq!(active_equip_skill(60, 0), "0,0|0,1|0,2|0,3|-1,4");
    }

    #[test]
    fn build_prop_level1() {
        let mut p = Pet { level: 1, blood_grow: 57, attack_grow: 123, defence_grow: 88, agility_grow: 99, luck_grow: 101, ..Default::default() };
        p.build_prop();
        // ceil(570/10)/10 = 5.7 -> 5; ceil(12.3)/10 = 1.3 -> 1; ceil(9.9)/10 = 1.0 -> 1
        assert_eq!((p.blood, p.attack, p.defence, p.agility, p.luck), (5, 1, 0, 1, 1));
    }

    #[test]
    fn json_dates() {
        let d = NaiveDateTime::parse_from_str("2026-12-16 10:20:30.1230000", "%Y-%m-%d %H:%M:%S%.f").unwrap();
        assert_eq!(json_datetime(&d, false), "2026-12-16T10:20:30.123");
        let d2 = NaiveDateTime::parse_from_str("2026-12-16 10:20:30", "%Y-%m-%d %H:%M:%S").unwrap();
        assert_eq!(json_datetime(&d2, false), "2026-12-16T10:20:30");
        assert_eq!(parse_json_datetime("2026-12-16T10:20:30.123+07:00"), (d, true));
    }

    #[test]
    fn json_escape() {
        let mut s = String::new();
        json_string(&mut s, "Gà \"con\"\n");
        assert_eq!(s, "\"Gà \\\"con\\\"\\n\"");
    }
}
