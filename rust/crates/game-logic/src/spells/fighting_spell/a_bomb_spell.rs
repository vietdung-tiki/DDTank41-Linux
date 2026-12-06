//! C#: Game.Logic/Spells/FightingSpell/ABombSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/ABombSpell.cs:7 `class ABombSpell : ISpellHandler` [SpellAttibute(10)]
pub struct ABombSpell;

impl ISpellHandler for ABombSpell {
    /// C#: Spells/FightingSpell/ABombSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, _item: &'static ItemTemplateInfo) {
        if player.is_living() {
            player.set_ball(4);
        } else if let Some(cur) = super::super::current_team_player(game, player) {
            cur.set_ball(4);
        }
    }
}
