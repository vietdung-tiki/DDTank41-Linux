//! C#: Game.Logic/Spells/FightingSpell/SealSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/SealSpell.cs:8 `class SealSpell : ISpellHandler` [SpellAttibute(30)]
pub struct SealSpell;

impl ISpellHandler for SealSpell {
    /// C#: Spells/FightingSpell/SealSpell.cs:10
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        if player.is_living() {
            let living: Rc<dyn LivingObj> = player.clone();
            crate::effects::seal_effect::SealEffect::new(item.property3).start(&living);
        } else if super::super::current_team_player(game, player).is_some() {
            let cur: Rc<dyn LivingObj> = game.current_living().unwrap().me_living();
            crate::effects::seal_effect::SealEffect::new(item.property3).start(&cur);
        }
    }
}
