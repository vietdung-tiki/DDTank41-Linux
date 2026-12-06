//! C#: Game.Logic/Spells/NormalSpell/AddLifeSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/AddLifeSpell.cs:7 `class AddLifeSpell : ISpellHandler` [SpellAttibute(1)]
pub struct AddLifeSpell;

impl ISpellHandler for AddLifeSpell {
    /// C#: Spells/NormalSpell/AddLifeSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        match item.property2 {
            0 => {
                let mut num = item.property3;
                if !player.is_living() {
                    if super::super::current_team_player(game, player).is_some() {
                        let cur: Rc<dyn LivingObj> = game.current_living().unwrap().me_living();
                        cur.add_blood(num);
                    }
                    return;
                }
                if player.fight_buffers().consortion_add_spell_count.get() > 0 {
                    num += player.fight_buffers().consortion_add_spell_count.get();
                }
                player.add_blood(num);
            }
            1 => {
                for player2 in player.game().get_all_fight_players().iter() {
                    if player2.is_living() && player2.team() == player.team() {
                        player2.add_blood(item.property3);
                    }
                }
            }
            _ => {}
        }
    }
}
