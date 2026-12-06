//! C#: Game.Logic/Spells/NormalSpell/BeckonSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/BeckonSpell.cs:7 `class BeckonSpell : ISpellHandler` [SpellAttibute(6)]
pub struct BeckonSpell;

impl ISpellHandler for BeckonSpell {
    /// C#: Spells/NormalSpell/BeckonSpell.cs:9
    fn execute(&self, _game: &Rc<BaseGame>, _player: &Rc<Player>, _item: &'static ItemTemplateInfo) {
        // empty in C#
    }
}
