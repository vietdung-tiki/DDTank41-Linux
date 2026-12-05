//! C#: Game.Logic/Spells/NormalSpell/VaneSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/VaneSpell.cs:7 `class VaneSpell : ISpellHandler` [SpellAttibute(7)]
pub struct VaneSpell;

impl ISpellHandler for VaneSpell {
    /// C#: Spells/NormalSpell/VaneSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/NormalSpell/VaneSpell.cs:9")
    }
}
