//! The C# delegate types of the battle engine.
//!
//! An event with one argument uses that argument directly (`Event<Rc<dyn LivingObj>>`). An event with
//! several arguments gets an args struct, passed by reference to every handler. `ref int` arguments
//! are `Cell`s in the struct: a handler writes them and the raiser reads them back after `raise`.

use crate::prelude::*;

/// C#: Phy/Object/LivingEventHandle.cs:3 `delegate void LivingEventHandle(Living living)`.
pub type LivingEvent = Event<Rc<dyn LivingObj>>;
/// C#: Phy/Object/TurnedLivingEventHandle.cs:3.
pub type TurnedLivingEvent = Event<Rc<dyn TurnedLivingObj>>;
/// C#: Phy/Object/PlayerEventHandle.cs:3.
pub type PlayerEvent = Event<Rc<Player>>;
/// C#: Phy/Object/PlayerMissionEventHandle.cs:3 (handlers may read the packet: it is cloned per raise).
pub type PlayerMissionEvent = Event<Packet>;
/// C#: GameEventHandle.cs:3 `delegate void GameEventHandle(AbstractGame game)`.
pub type GameEvent = Event<Rc<BaseGame>>;
/// C#: BaseGame.cs:18 `delegate void GameNpcDieEventHandle(int NpcId)`.
pub type GameNpcDieEvent = Event<i32>;

/// C#: Phy/Object/LivingCallBack.cs:3 `delegate void LivingCallBack()`.
pub type LivingCallBack = Rc<dyn Fn()>;
/// C#: Phy/Object/LivingCallBackHandle.cs:3 `delegate void LivingCallBackHandle(Living target)`.
pub type LivingCallBackHandle = Rc<dyn Fn(&Rc<dyn LivingObj>)>;

/// C#: Phy/Object/LivingTakedDamageEventHandle.cs:3
/// `(Living living, Living source, ref int damageAmount, ref int criticalAmount)`.
pub struct LivingTakedDamageArgs {
    pub living: Rc<dyn LivingObj>,
    pub source: Rc<dyn LivingObj>,
    /// `ref int damageAmount`: handlers change it, the raiser reads it back.
    pub damage_amount: Cell<i32>,
    /// `ref int criticalAmount`.
    pub critical_amount: Cell<i32>,
}

/// C#: Living.cs:572 `KillLivingEventHanlde(Living living, Living target, int damageAmount, int criticalAmount)`.
pub struct KillLivingArgs {
    pub living: Rc<dyn LivingObj>,
    pub target: Rc<dyn LivingObj>,
    pub damage_amount: i32,
    pub critical_amount: i32,
}

/// C#: Living.cs:574 `LivingMakeDamageEventHandle(Living living, Living target)`.
pub struct LivingMakeDamageArgs {
    pub living: Rc<dyn LivingObj>,
    pub target: Rc<dyn LivingObj>,
}

/// C#: Phy/Object/PlayerSecondWeaponEventHandle.cs:3 `(Player player, int value)`.
pub struct PlayerSecondWeaponArgs {
    pub player: Rc<Player>,
    pub value: i32,
}

/// C#: BaseGame.cs:20 `GameOverLogEventHandle(...)`.
pub struct GameOverLogArgs {
    pub room_id: i32,
    pub room_type: ERoomType,
    pub fight_type: EGameType,
    pub change_team: i32,
    pub play_begin: NaiveDateTime,
    pub play_end: NaiveDateTime,
    pub user_count: i32,
    pub map_id: i32,
    pub team_a: String,
    pub team_b: String,
    pub play_result: String,
    pub win_team: i32,
    pub boss_war: String,
}
