//! C#: Game.Logic/Spells/FightingSpell/SealSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/SealSpell.cs:8 `class SealSpell : ISpellHandler` [SpellAttibute(30)]
pub struct SealSpell;

impl ISpellHandler for SealSpell {
    /// C#: Spells/FightingSpell/SealSpell.cs:10
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/FightingSpell/SealSpell.cs:10")
    }
}
