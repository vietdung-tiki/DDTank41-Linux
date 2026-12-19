//! C#: Game.Logic/PetMgr.cs. Pets are out of scope: Fighting.Server never calls `PetMgr.Init`, so
//! only the static initial state exists (`m_gameNeedPetSkillInfos` empty, every other dictionary
//! null). C# then throws on the first lookup, so a player who brings a pet (or a bot that copies one)
//! makes `CreateBattleGame` fail and the room never gets a game (CSHARP_BUGS_TODO.md). Rust treats the
//! tables as empty instead: the pet comes along with no skills and no fight-property bonus.

use crate::prelude::*;

/// Rust only: see `PetMgr::get_game_need_pet_skill`.
static GAME_NEED_PET_SKILLS: super::MgrCell<Vec<&'static GameNeedPetSkillInfo>> = super::MgrCell::new();

/// C#: PetMgr.cs:12
pub struct PetMgr;

impl PetMgr {
    /// C#: PetMgr.cs:114 (`m_gameNeedPetSkillInfos` = `new List<>()`, never filled in C# Fighting).
    /// Rust: what `init_game_need_pet_skill` loaded. The client counts the effect of every equipped pet
    /// skill in its battle loading and only loads the effects listed here (START_LOADING), so with an
    /// empty list a player with a pet stops below 100 % and is dropped when the wait ends.
    pub fn get_game_need_pet_skill() -> Vec<&'static GameNeedPetSkillInfo> {
        GAME_NEED_PET_SKILLS.try_get().map(|v| v.clone()).unwrap_or_default()
    }
    /// Rust only: `LoadGameNeedPetSkill` (PetMgr.cs:118) without the rest of `PetMgr.ReLoad`: one entry
    /// per distinct non-empty EffectPic of SP_PetSkillInfo_All, then SP_PetSkillElementInfo_All, the
    /// first row of each ID kept (the C# dictionaries), in the C# order.
    pub fn init_game_need_pet_skill() -> bool {
        let mut list: Vec<&'static GameNeedPetSkillInfo> = Vec::new();
        let mut effect_pics: Vec<String> = Vec::new();
        for procedure in ["SP_PetSkillInfo_All", "SP_PetSkillElementInfo_All"] {
            let mut ids: Vec<i32> = Vec::new();
            for r in super::read_proc(super::bussiness::CROSS_DB, procedure) {
                let id = r.i32("ID");
                if ids.contains(&id) {
                    continue;
                }
                ids.push(id);
                let effect = r.str("EffectPic");
                if !effect.is_empty() && !effect_pics.contains(&effect) {
                    list.push(super::leak(GameNeedPetSkillInfo { pic: r.i32("Pic"), effect_pic: effect.clone() }));
                    effect_pics.push(effect);
                }
            }
        }
        tracing::info!("PetMgr: {} pet skill effects for the battle loading", list.len());
        GAME_NEED_PET_SKILLS.set(list);
        true
    }
    /// C#: PetMgr.cs:209 (`m_fightProperty` is null in Fighting: NullReferenceException; Rust: no bonus)
    pub fn find_fight_property(_level: i32) -> Option<Rc<PetFightPropertyInfo>> {
        None
    }
    /// C#: PetMgr.cs:280 (`m_skillElements == null` -> `Init()`, which loads every pet table from
    /// the DB; pet loading is out of scope for the Fighting port)
    /// Rust: not found (see the module doc).
    pub fn find_pet_skill_element(_skill_id: i32) -> Option<Rc<PetSkillElementInfo>> {
        None
    }
    /// C#: PetMgr.cs:290 (`m_skills == null` -> `Init()`: pet loading is out of scope)
    /// Rust: not found (see the module doc), so `InitPetSkillEffect` adds no skill.
    pub fn find_pet_skill(_skill_id: i32) -> Option<Rc<PetSkillInfo>> {
        None
    }
    /// C#: PetMgr.cs:322 (`m_templateIds` is null in Fighting: NullReferenceException)
    pub fn find_pet_template(template_id: i32) -> Option<&'static PetTemplateInfo> {
        panic!("NullReferenceException: PetMgr.m_templateIds (PetMgr never initialised in Fighting; FindPetTemplate({template_id}))")
    }
}
