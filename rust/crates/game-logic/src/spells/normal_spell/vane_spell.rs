//! C#: Game.Logic/Spells/NormalSpell/VaneSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/VaneSpell.cs:7 `class VaneSpell : ISpellHandler` [SpellAttibute(7)]
pub struct VaneSpell;

impl ISpellHandler for VaneSpell {
    /// C#: Spells/NormalSpell/VaneSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, _player: &Rc<Player>, _item: &'static ItemTemplateInfo) {
        game.update_wind(0f32 - game.wind(), true);
    }
}
