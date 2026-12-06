//! C#: Game.Logic/Spells/FightingSpell/NoHoleSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/NoHoleSpell.cs:8 `class NoHoleSpell : ISpellHandler` [SpellAttibute(9)]
pub struct NoHoleSpell;

impl ISpellHandler for NoHoleSpell {
    /// C#: Spells/FightingSpell/NoHoleSpell.cs:10
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        if player.is_living() {
            let living: Rc<dyn LivingObj> = player.clone();
            crate::effects::no_hole_effect::NoHoleEffect::new(item.property3).start(&living);
        } else if super::super::current_team_player(game, player).is_some() {
            let cur: Rc<dyn LivingObj> = game.current_living().unwrap().me_living();
            crate::effects::no_hole_effect::NoHoleEffect::new(item.property3).start(&cur);
        }
    }
}
