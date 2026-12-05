//! C#: Game.Logic/Spells/FightingSpell/AttackUpSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/AttackUpSpell.cs:7 `class AttackUpSpell : ISpellHandler` [SpellAttibute(11)]
pub struct AttackUpSpell;

impl ISpellHandler for AttackUpSpell {
    /// C#: Spells/FightingSpell/AttackUpSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        todo!("C#: Spells/FightingSpell/AttackUpSpell.cs:9")
    }
}
