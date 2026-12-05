//! C#: Game.Logic/Spells/NormalSpell/CarrySpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/CarrySpell.cs:7 `class CarrySpell : ISpellHandler` [SpellAttibute(5)]
pub struct CarrySpell;

impl ISpellHandler for CarrySpell {
    /// C#: Spells/NormalSpell/CarrySpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/NormalSpell/CarrySpell.cs:9")
    }
}
