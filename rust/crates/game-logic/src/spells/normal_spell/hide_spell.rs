//! C#: Game.Logic/Spells/NormalSpell/HideSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/HideSpell.cs:8 `class HideSpell : ISpellHandler` [SpellAttibute(3)]
pub struct HideSpell;

impl ISpellHandler for HideSpell {
    /// C#: Spells/NormalSpell/HideSpell.cs:10
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/NormalSpell/HideSpell.cs:10")
    }
}
