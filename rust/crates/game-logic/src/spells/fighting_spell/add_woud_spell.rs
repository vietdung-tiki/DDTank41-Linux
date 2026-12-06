//! C#: Game.Logic/Spells/FightingSpell/AddWoudSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/AddWoudSpell.cs:7 `class AddWoudSpell : ISpellHandler` [SpellAttibute(13)]
pub struct AddWoudSpell;

impl ISpellHandler for AddWoudSpell {
    /// C#: Spells/FightingSpell/AddWoudSpell.cs:9
    fn execute(&self, _game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        player.current_damage_plus.set(player.current_damage_plus.get() + item.property2 as f32 / 100f32);
    }
}
