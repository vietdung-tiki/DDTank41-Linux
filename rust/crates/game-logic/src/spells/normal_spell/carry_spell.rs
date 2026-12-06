//! C#: Game.Logic/Spells/NormalSpell/CarrySpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/CarrySpell.cs:7 `class CarrySpell : ISpellHandler` [SpellAttibute(5)]
pub struct CarrySpell;

impl ISpellHandler for CarrySpell {
    /// C#: Spells/NormalSpell/CarrySpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, _item: &'static ItemTemplateInfo) {
        if player.is_living() {
            player.set_ball(3);
        } else if let Some(cur) = super::super::current_team_player(game, player) {
            cur.set_ball(3);
        }
    }
}
