//! C#: Game.Logic/Spells/FightingSpell/ABombSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/ABombSpell.cs:7 `class ABombSpell : ISpellHandler` [SpellAttibute(10)]
pub struct ABombSpell;

impl ISpellHandler for ABombSpell {
    /// C#: Spells/FightingSpell/ABombSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/FightingSpell/ABombSpell.cs:9")
    }
}
