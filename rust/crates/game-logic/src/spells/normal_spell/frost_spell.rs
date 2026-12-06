//! C#: Game.Logic/Spells/NormalSpell/FrostSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/FrostSpell.cs:7 `class FrostSpell : ISpellHandler` [SpellAttibute(2)]
pub struct FrostSpell;

impl ISpellHandler for FrostSpell {
    /// C#: Spells/NormalSpell/FrostSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, _item: &'static ItemTemplateInfo) {
        if player.is_living() {
            player.set_ball(1);
        } else if let Some(cur) = super::super::current_team_player(game, player) {
            cur.set_ball(1);
        }
    }
}
