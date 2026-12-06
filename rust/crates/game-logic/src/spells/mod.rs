//! C#: Game.Logic/Spells. `SpellMgr` finds handlers by reflection over `[SpellAttibute(type)]`;
//! here the registry is a static table built from those attributes.

use crate::prelude::*;

pub mod e_spell_type;
pub mod fighting_spell;
pub mod normal_spell;

/// C#: Spells/ISpellHandler.cs:6
pub trait ISpellHandler: Sync {
    /// C#: Spells/ISpellHandler.cs:8
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo);
}

/// C#: Spells/SpellMgr.cs:11 `SpellMgr`
pub struct SpellMgr;

impl SpellMgr {
    /// The `handles` dictionary (SpellAttibute.Type -> handler).
    pub fn handlers() -> &'static [(i32, &'static dyn ISpellHandler)] {
        static HANDLERS: &[(i32, &dyn ISpellHandler)] = &[
            (1, &normal_spell::add_life_spell::AddLifeSpell),
            (2, &normal_spell::frost_spell::FrostSpell),
            (3, &normal_spell::hide_spell::HideSpell),
            (5, &normal_spell::carry_spell::CarrySpell),
            (6, &normal_spell::beckon_spell::BeckonSpell),
            (7, &normal_spell::vane_spell::VaneSpell),
            (8, &fighting_spell::breach_defence_spell::BreachDefenceSpell),
            (9, &fighting_spell::no_hole_spell::NoHoleSpell),
            (10, &fighting_spell::a_bomb_spell::ABombSpell),
            (11, &fighting_spell::attack_up_spell::AttackUpSpell),
            (12, &fighting_spell::shoot_straight_spell::ShootStraightSpell),
            (13, &fighting_spell::add_woud_spell::AddWoudSpell),
            (14, &fighting_spell::add_attack_spell::AddAttackSpell),
            (15, &fighting_spell::add_ball_spell::AddBallSpell),
            (30, &fighting_spell::seal_spell::SealSpell),
        ];
        HANDLERS
    }
    /// C#: Spells/SpellMgr.cs:17 `ExecuteSpell` (any exception is logged and swallowed)
    pub fn execute_spell(game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        // try { LoadSpellHandler(item.Property1).Execute(...) } catch (Exception) { log.Error(...) }
        let _ = try_catch(|| {
            Self::load_spell_handler(item.property1).execute(game, player, item);
        });
    }
    /// C#: Spells/SpellMgr.cs:29 `LoadSpellHandler(int code)` (`handles[code]`: KeyNotFoundException when missing)
    pub fn load_spell_handler(code: i32) -> &'static dyn ISpellHandler {
        Self::handlers().iter().find(|(c, _)| *c == code).map(|(_, h)| *h).expect("KeyNotFoundException")
    }
}

/// The spells' common test `game.CurrentLiving != null && game.CurrentLiving is Player &&
/// game.CurrentLiving.Team == player.Team`, returning `game.CurrentLiving as Player` when it holds.
pub(crate) fn current_team_player(game: &Rc<BaseGame>, player: &Rc<Player>) -> Option<Rc<Player>> {
    let cur = game.current_living()?;
    let p = cur.as_player()?;
    if cur.living().team() == player.team() {
        Some(p)
    } else {
        None
    }
}

/// C#: Spells/SpellAttibute.cs:5 `[SpellAttibute(type)]` (the registry above lists each handler's type)
#[derive(Clone, Copy, Debug)]
pub struct SpellAttibute {
    pub type_: i32,
}
