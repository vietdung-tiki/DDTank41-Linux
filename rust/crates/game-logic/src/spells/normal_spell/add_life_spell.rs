//! C#: Game.Logic/Spells/NormalSpell/AddLifeSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/AddLifeSpell.cs:7 `class AddLifeSpell : ISpellHandler` [SpellAttibute(1)]
pub struct AddLifeSpell;

impl ISpellHandler for AddLifeSpell {
    /// C#: Spells/NormalSpell/AddLifeSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/NormalSpell/AddLifeSpell.cs:9")
    }
}
