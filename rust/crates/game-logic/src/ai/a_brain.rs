//! C#: Game.Logic/AI/ABrain.cs (complete).

use crate::prelude::*;

/// C#: AI/ABrain.cs:3 fields of `abstract class ABrain`. Embedded by every brain.
#[derive(Default)]
pub struct ABrainData {
    /// C#: ABrain.cs:5 m_body (`Weak`: the NPC owns its brain)
    pub body: RefCell<Option<Weak<dyn LivingObj>>>,
    /// C#: ABrain.cs:7 m_game (`Weak`: the game owns the NPC)
    pub game: RefCell<Option<Weak<BaseGame>>>,
}

impl ABrainData {
    /// C#: ABrain.cs:9 property `Body` (get). None = C# null (never set, or the NPC is gone).
    pub fn body(&self) -> Option<Rc<dyn LivingObj>> {
        self.body.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// C#: ABrain.cs:9 property `Body` (set)
    pub fn set_body(&self, value: Option<&Rc<dyn LivingObj>>) {
        *self.body.borrow_mut() = value.map(Rc::downgrade);
    }
    /// C#: ABrain.cs:21 property `Game` (get). None = C# null.
    pub fn game(&self) -> Option<Rc<BaseGame>> {
        self.game.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// C#: ABrain.cs:21 property `Game` (set)
    pub fn set_game(&self, value: Option<&Rc<BaseGame>>) {
        *self.game.borrow_mut() = value.map(Rc::downgrade);
    }
}

/// C#: AI/ABrain.cs:3 `abstract class ABrain`. Provided methods = the C# `virtual` base bodies
/// (all empty): a brain overrides the ones its C# class overrides.
pub trait ABrain: Any {
    fn brain(&self) -> &ABrainData;

    /// `Body` (get).
    fn body(&self) -> Option<Rc<dyn LivingObj>> {
        self.brain().body()
    }
    /// `Game` (get).
    fn game(&self) -> Option<Rc<BaseGame>> {
        self.brain().game()
    }

    /// C#: ABrain.cs:33
    fn dispose(&self) {}
    /// C#: ABrain.cs:37
    fn on_after_taked_bomb(&self) {}
    /// C#: ABrain.cs:41
    fn on_after_taked_frozen(&self) {}
    /// C#: ABrain.cs:44
    fn on_before_taked_bomb(&self) {}
    /// C#: ABrain.cs:49
    fn on_begin_new_turn(&self) {}
    /// C#: ABrain.cs:53
    fn on_begin_self_turn(&self) {}
    /// C#: ABrain.cs:57
    fn on_created(&self) {}
    /// C#: ABrain.cs:61
    fn on_die(&self) {}
    /// C#: ABrain.cs:64
    fn die(&self) {}
    /// C#: ABrain.cs:68
    fn on_died_say(&self) {}
    /// C#: ABrain.cs:72
    fn on_kill_player_say(&self) {}
    /// C#: ABrain.cs:76 `OnShootedSay(int delay)`
    fn on_shooted_say_delay(&self, delay: i32) {}
    /// C#: ABrain.cs:80 `OnShootedSay()`
    fn on_shooted_say(&self) {}
    /// C#: ABrain.cs:84
    fn on_start_attacking(&self) {}
    /// C#: ABrain.cs:88
    fn on_stop_attacking(&self) {}
    /// C#: ABrain.cs:92
    fn on_died_event(&self) {}
    /// C#: ABrain.cs:96
    fn on_after_take_damage(&self, source: &Rc<dyn LivingObj>) {}
    /// C#: ABrain.cs:100
    fn on_before_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {}
    /// C#: ABrain.cs:104
    fn on_heal(&self, blood: i32) {}
    /// C#: ABrain.cs:107
    fn on_die_by_bomb(&self) {}
    /// C#: ABrain.cs:112
    fn on_die_new_method(&self) {}
}
