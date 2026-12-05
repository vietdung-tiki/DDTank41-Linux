//! C#: Game.Logic/Phy/Object/TurnedLiving.cs (class TurnedLiving : Living) -- skeleton (phase 2); see DESIGN.md.

use crate::prelude::*;

/// C#: TurnedLiving.cs:5 (fields). Embedded in Player; `Deref`s to [`LivingData`].
pub struct TurnedLivingData {
    pub living: LivingData,
    /// C#: 7 DefaultDelay
    pub default_delay: Cell<i32>,
    /// C#: 9 m_psychic
    pub psychic: Cell<i32>,
    /// C#: 11 m_delay
    pub delay: Cell<i32>,
    /// C#: 13 m_dander
    pub dander: Cell<i32>,
    /// C#: 15 int_8
    pub int_8: Cell<i32>,
    /// C#: 17 m_petMP
    pub pet_mp: Cell<i32>,
}

impl std::ops::Deref for TurnedLivingData {
    type Target = LivingData;
    fn deref(&self) -> &LivingData {
        &self.living
    }
}

impl TurnedLivingData {
    /// C#: TurnedLiving.cs:111 (ctor): `base(...)`, then m_psychic = 999, int_8 = 100, m_petMP = 10.
    pub fn new(me: Weak<dyn LivingObj>, id: i32, game: &Rc<BaseGame>, team: i32, name: &str, model_id: &str, max_blood: i32, immunity: i32, direction: i32) -> Self {
        TurnedLivingData {
            living: LivingData::new(me, id, game, team, name, model_id, max_blood, immunity, direction),
            default_delay: Cell::new(0),
            psychic: Cell::new(999),
            delay: Cell::new(0),
            dander: Cell::new(0),
            int_8: Cell::new(100),
            pet_mp: Cell::new(10),
        }
    }
    /// C#: Phy/Object/TurnedLiving.cs:19 property `Delay`
    pub fn delay(&self) -> i32 { self.delay.get() }
    pub fn set_delay(&self, value: i32) { self.delay.set(value) }
    /// C#: Phy/Object/TurnedLiving.cs:31 property `Dander`
    pub fn dander(&self) -> i32 { self.dander.get() }
    pub fn set_dander_prop(&self, value: i32) { self.dander.set(value) }
    /// C#: Phy/Object/TurnedLiving.cs:43 property `PetMP`
    pub fn pet_mp(&self) -> i32 { self.pet_mp.get() }
    pub fn set_pet_mp(&self, value: i32) { self.pet_mp.set(value) }
    /// C#: Phy/Object/TurnedLiving.cs:55 property `PetMaxMP`
    pub fn pet_max_mp(&self) -> i32 { self.int_8.get() }
    pub fn set_pet_max_mp(&self, value: i32) { self.int_8.set(value) }
    /// C#: Phy/Object/TurnedLiving.cs:67 property `psychic`
    pub fn psychic(&self) -> i32 { self.psychic.get() }
    pub fn set_psychic(&self, value: i32) { self.psychic.set(value) }
}

/// `TurnedLiving`'s members (see [`LivingObj`] for the conventions).
pub trait TurnedLivingObj: LivingObj {
    fn tl(&self) -> &TurnedLivingData;
    /// `this` as `TurnedLiving`.
    fn me_turned(&self) -> Rc<dyn TurnedLivingObj>;

    /// C#: Phy/Object/TurnedLiving.cs:183 (virtual)
    fn start_game(&self);
    /// C#: Phy/Object/TurnedLiving.cs:187 (virtual)
    fn skip(&self, spend_time: i32);

    /// C#: Phy/Object/TurnedLiving.cs:79
    fn add_pet_mp(&self, value: i32) {
        todo!("C#: Phy/Object/TurnedLiving.cs:79")
    }
    /// C#: Phy/Object/TurnedLiving.cs:99
    fn remove_pet_mp(&self, value: i32) {
        todo!("C#: Phy/Object/TurnedLiving.cs:99")
    }
    /// C#: Phy/Object/TurnedLiving.cs:132
    fn add_delay(&self, value: i32) {
        todo!("C#: Phy/Object/TurnedLiving.cs:132")
    }
    /// C#: Phy/Object/TurnedLiving.cs:161
    fn get_turn_delay(&self) -> i32 {
        todo!("C#: Phy/Object/TurnedLiving.cs:161")
    }
    /// C#: Phy/Object/TurnedLiving.cs:166
    fn add_dander(&self, value: i32) {
        todo!("C#: Phy/Object/TurnedLiving.cs:166")
    }
    /// C#: Phy/Object/TurnedLiving.cs:174
    fn set_dander(&self, value: i32) {
        todo!("C#: Phy/Object/TurnedLiving.cs:174")
    }
}

/// C#: Phy/Object/TurnedLiving.cs:119 (override) -- base body
pub fn base_reset<T: TurnedLivingObj + ?Sized>(this: &T) {
    todo!("C#: Phy/Object/TurnedLiving.cs:119")
}
/// C#: Phy/Object/TurnedLiving.cs:144 (override) -- base body
pub fn base_prepare_self_turn<T: TurnedLivingObj + ?Sized>(this: &T) {
    todo!("C#: Phy/Object/TurnedLiving.cs:144")
}
/// C#: Phy/Object/TurnedLiving.cs:183 (virtual) -- base body
pub fn base_start_game<T: TurnedLivingObj + ?Sized>(this: &T) {
    todo!("C#: Phy/Object/TurnedLiving.cs:183")
}
/// C#: Phy/Object/TurnedLiving.cs:187 (virtual) -- base body
pub fn base_skip<T: TurnedLivingObj + ?Sized>(this: &T, spend_time: i32) {
    todo!("C#: Phy/Object/TurnedLiving.cs:187")
}
