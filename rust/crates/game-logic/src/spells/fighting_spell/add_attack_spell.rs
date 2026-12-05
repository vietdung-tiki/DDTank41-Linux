//! C#: Game.Logic/Spells/FightingSpell/AddAttackSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/AddAttackSpell.cs:7 `class AddAttackSpell : ISpellHandler` [SpellAttibute(14)]
pub struct AddAttackSpell;

impl ISpellHandler for AddAttackSpell {
    /// C#: Spells/FightingSpell/AddAttackSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/FightingSpell/AddAttackSpell.cs:9")
    }
}
