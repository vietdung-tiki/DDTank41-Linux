//! C#: Game.Logic/PetEffects/AbstractPetEffect.cs. Pets are out of scope for phase 2: the type is
//! here because `Living` keeps a `PetEffectList`; no concrete pet effect is ported yet.

use crate::prelude::*;

/// C#: PetEffects/AbstractPetEffect.cs:5 (fields; `rand` removed, draws use crate::rnd)
pub struct AbstractPetEffectData {
    /// m_type
    pub type_: EPetEffectType,
    /// m_living
    pub living: RefCell<Option<Weak<dyn LivingObj>>>,
    /// IsTrigger
    pub is_trigger: Cell<bool>,
    /// m_eleInfo (PetMgr.FindPetSkillElement or a default element)
    pub ele_info: Rc<PetSkillElementInfo>,
}

impl AbstractPetEffectData {
    /// C#: PetEffects/AbstractPetEffect.cs:13 `AbstractPetEffect(ePetEffectType type, string ElementID)`
    pub fn new(type_: EPetEffectType, element_id: &str) -> Self {
        // C#: rand = Det.NewRandom() (no draw; removed, draws use crate::rnd)
        // int.Parse: FormatException -> panic
        let id: i32 = element_id.trim().parse().expect("FormatException: int.Parse(ElementID)");
        let ele_info = match PetMgr::find_pet_skill_element(id) {
            Some(e) => e,
            None => Rc::new(PetSkillElementInfo { effect_pic: String::new(), pic: -1, value: 1, ..Default::default() }),
        };
        AbstractPetEffectData { type_, living: RefCell::new(None), is_trigger: Cell::new(false), ele_info }
    }
    pub fn living(&self) -> Option<Rc<dyn LivingObj>> {
        self.living.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// property `ElementInfo`
    pub fn element_info(&self) -> Rc<PetSkillElementInfo> {
        self.ele_info.clone()
    }
    /// property `Type`
    pub fn type_(&self) -> EPetEffectType {
        self.type_
    }
    /// property `TypeValue`
    pub fn type_value(&self) -> i32 {
        self.type_.0
    }
}

pub trait PetEffect: Any {
    fn ape(&self) -> &AbstractPetEffectData;
    fn me_pet_effect(&self) -> Rc<dyn PetEffect>;
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool;
    fn stop(&self) -> bool;
    fn pause(&self) -> bool;
    fn on_attached(&self, living: &Rc<dyn LivingObj>);
    fn on_removed(&self, living: &Rc<dyn LivingObj>);
    fn on_paused(&self, living: &Rc<dyn LivingObj>);
}

pub fn base_start<T: PetEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) -> bool {
    *this.ape().living.borrow_mut() = Some(Rc::downgrade(living));
    living.living().pet_effect_list.add(&this.me_pet_effect())
}
pub fn base_stop<T: PetEffect + ?Sized>(this: &T) -> bool {
    match this.ape().living() {
        Some(living) => living.living().pet_effect_list.remove(&this.me_pet_effect()),
        None => false,
    }
}
pub fn base_pause<T: PetEffect + ?Sized>(this: &T) -> bool {
    match this.ape().living() {
        Some(living) => living.living().pet_effect_list.pause(&this.me_pet_effect()),
        None => false,
    }
}
