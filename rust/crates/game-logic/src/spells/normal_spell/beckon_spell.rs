//! C#: Game.Logic/Spells/NormalSpell/BeckonSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/BeckonSpell.cs:7 `class BeckonSpell : ISpellHandler` [SpellAttibute(6)]
pub struct BeckonSpell;

impl ISpellHandler for BeckonSpell {
    /// C#: Spells/NormalSpell/BeckonSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/NormalSpell/BeckonSpell.cs:9")
    }
}
