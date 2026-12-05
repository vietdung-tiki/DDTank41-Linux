//! C#: Game.Logic/PetMgr.cs. Pets are out of phase-2 scope: only the lookups the PVP code calls,
//! all `todo!`.

use crate::prelude::*;

/// C#: PetMgr.cs:12
pub struct PetMgr;

impl PetMgr {
    /// C#: PetMgr.cs:114
    pub fn get_game_need_pet_skill() -> Vec<&'static GameNeedPetSkillInfo> {
        todo!("C#: PetMgr.cs:114 (pet)")
    }
    /// C#: PetMgr.cs:209
    pub fn find_fight_property(level: i32) -> Option<Rc<PetFightPropertyInfo>> {
        todo!("C#: PetMgr.cs:209 (pet)")
    }
    /// C#: PetMgr.cs:280
    pub fn find_pet_skill_element(skill_id: i32) -> Option<Rc<PetSkillElementInfo>> {
        todo!("C#: PetMgr.cs:280 (pet)")
    }
    /// C#: PetMgr.cs:290
    pub fn find_pet_skill(skill_id: i32) -> Option<Rc<PetSkillInfo>> {
        todo!("C#: PetMgr.cs:290 (pet)")
    }
    /// C#: PetMgr.cs:322
    pub fn find_pet_template(template_id: i32) -> Option<&'static PetTemplateInfo> {
        todo!("C#: PetMgr.cs:322 (pet)")
    }
}
