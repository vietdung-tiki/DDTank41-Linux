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
        if value <= 0 {
            return;
        }
        let t = self.tl();
        if self.phys().is_living() && t.pet_mp() < t.pet_max_mp() {
            t.pet_mp.set(t.pet_mp.get() + value);
            if t.pet_mp.get() > t.pet_max_mp() {
                t.pet_mp.set(t.pet_max_mp());
            }
        } else {
            t.pet_mp.set(t.pet_max_mp());
        }
    }
    /// C#: Phy/Object/TurnedLiving.cs:99
    fn remove_pet_mp(&self, value: i32) {
        let t = self.tl();
        if value > 0 && self.phys().is_living() && t.pet_mp() > 0 {
            t.pet_mp.set(t.pet_mp.get() - value);
            if t.pet_mp.get() < 0 {
                t.pet_mp.set(0);
            }
        }
    }
    /// C#: Phy/Object/TurnedLiving.cs:132
    fn add_delay(&self, value: i32) {
        let t = self.tl();
        let game = t.game();
        if game.is_pve_game() {
            // C#: `((PVEGame)base.Game).MissionInfo.IncrementDelay` (null MissionInfo throws)
            let info = game.mission_info().unwrap_or_else(|| panic!("NullReferenceException: PVEGame.MissionInfo"));
            t.delay.set(info.increment_delay);
        } else {
            t.delay.set(t.delay.get() + value);
        }
    }
    /// C#: Phy/Object/TurnedLiving.cs:161
    fn get_turn_delay(&self) -> i32 {
        let l = self.living();
        let agility = l.agility.get();
        crate::cast::to_i32(1600.0 - 1200.0 * agility / (agility + 1200.0) + l.attack.get() / 10.0)
    }
    /// C#: Phy/Object/TurnedLiving.cs:166
    fn add_dander(&self, value: i32) {
        if value > 0 && self.phys().is_living() {
            self.set_dander(self.tl().dander.get() + value);
        }
    }
    /// C#: Phy/Object/TurnedLiving.cs:174
    fn set_dander(&self, value: i32) {
        let t = self.tl();
        t.dander.set(value.min(200));
        if t.sync_at_time.get() {
            t.game().send_game_update_dander(&self.me_turned());
        }
    }
}

/// C#: Phy/Object/TurnedLiving.cs:119 (override) -- base body
pub fn base_reset<T: TurnedLivingObj + ?Sized>(this: &T) {
    living::base_reset(this);
    if this.as_player().is_some() {
        this.tl().delay.set(this.get_turn_delay());
    } else {
        this.tl().delay.set(crate::cast::to_i32(this.living().agility.get()));
    }
}
/// C#: Phy/Object/TurnedLiving.cs:144 (override) -- base body
pub fn base_prepare_self_turn<T: TurnedLivingObj + ?Sized>(this: &T) {
    let t = this.tl();
    t.default_delay.set(t.delay.get());
    if this.is_frost() || t.block_turn.get() {
        if this.as_player().is_some() {
            this.add_delay(this.get_turn_delay());
        } else {
            // C#: AddDelay((this as SimpleBoss).NpcInfo.Delay): null dereference for any other type
            let boss = this.as_simple_boss().unwrap_or_else(|| panic!("NullReferenceException: this as SimpleBoss"));
            this.add_delay(boss.npc_info().delay);
        }
    }
    living::base_prepare_self_turn(this);
}
/// C#: Phy/Object/TurnedLiving.cs:183 (virtual) -- base body
pub fn base_start_game<T: TurnedLivingObj + ?Sized>(_this: &T) {}
/// C#: Phy/Object/TurnedLiving.cs:187 (virtual) -- base body
pub fn base_skip<T: TurnedLivingObj + ?Sized>(this: &T, _spend_time: i32) {
    if this.living().is_attacking.get() {
        this.stop_attacking();
        this.living().game().check_state(0);
    }
}
