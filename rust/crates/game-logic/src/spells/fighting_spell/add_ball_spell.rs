//! C#: Game.Logic/Spells/FightingSpell/AddBallSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/AddBallSpell.cs:7 `class AddBallSpell : ISpellHandler` [SpellAttibute(15)]
pub struct AddBallSpell;

impl ISpellHandler for AddBallSpell {
    /// C#: Spells/FightingSpell/AddBallSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/FightingSpell/AddBallSpell.cs:9")
    }
}
