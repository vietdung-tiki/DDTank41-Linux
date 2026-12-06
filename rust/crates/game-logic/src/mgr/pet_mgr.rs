//! C#: Game.Logic/PetMgr.cs. Pets are out of scope: Fighting.Server never calls `PetMgr.Init`, so
//! only the static initial state exists (`m_gameNeedPetSkillInfos` empty, every other dictionary
//! null). The lookups reproduce what C# does in that state.

use crate::prelude::*;

/// C#: PetMgr.cs:12
pub struct PetMgr;

impl PetMgr {
    /// C#: PetMgr.cs:114 (`m_gameNeedPetSkillInfos` = `new List<>()`, never filled in Fighting)
    pub fn get_game_need_pet_skill() -> Vec<&'static GameNeedPetSkillInfo> {
        Vec::new()
    }
    /// C#: PetMgr.cs:209 (`m_fightProperty` is null in Fighting: NullReferenceException)
    pub fn find_fight_property(level: i32) -> Option<Rc<PetFightPropertyInfo>> {
        panic!("NullReferenceException: PetMgr.m_fightProperty (PetMgr never initialised in Fighting; FindFightProperty({level}))")
    }
    /// C#: PetMgr.cs:280 (`m_skillElements == null` -> `Init()`, which loads every pet table from
    /// the DB; pet loading is out of scope for the Fighting port)
    pub fn find_pet_skill_element(skill_id: i32) -> Option<Rc<PetSkillElementInfo>> {
        panic!("PetMgr.Init: pet data is not ported (FindPetSkillElement({skill_id}))")
    }
    /// C#: PetMgr.cs:290 (`m_skills == null` -> `Init()`: pet loading is out of scope)
    pub fn find_pet_skill(skill_id: i32) -> Option<Rc<PetSkillInfo>> {
        panic!("PetMgr.Init: pet data is not ported (FindPetSkill({skill_id}))")
    }
    /// C#: PetMgr.cs:322 (`m_templateIds` is null in Fighting: NullReferenceException)
    pub fn find_pet_template(template_id: i32) -> Option<&'static PetTemplateInfo> {
        panic!("NullReferenceException: PetMgr.m_templateIds (PetMgr never initialised in Fighting; FindPetTemplate({template_id}))")
    }
}
