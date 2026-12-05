//! C#: Game.Logic/Spells/FightingSpell/NoHoleSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/NoHoleSpell.cs:8 `class NoHoleSpell : ISpellHandler` [SpellAttibute(9)]
pub struct NoHoleSpell;

impl ISpellHandler for NoHoleSpell {
    /// C#: Spells/FightingSpell/NoHoleSpell.cs:10
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/FightingSpell/NoHoleSpell.cs:10")
    }
}
