//! C#: Game.Logic/Spells/NormalSpell/FrostSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/FrostSpell.cs:7 `class FrostSpell : ISpellHandler` [SpellAttibute(2)]
pub struct FrostSpell;

impl ISpellHandler for FrostSpell {
    /// C#: Spells/NormalSpell/FrostSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/NormalSpell/FrostSpell.cs:9")
    }
}
