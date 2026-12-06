//! C#: Game.Logic/Spells/NormalSpell/HideSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/NormalSpell/HideSpell.cs:8 `class HideSpell : ISpellHandler` [SpellAttibute(3)]
pub struct HideSpell;

impl ISpellHandler for HideSpell {
    /// C#: Spells/NormalSpell/HideSpell.cs:10
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        match item.property2 {
            0 => {
                if !player.is_living() {
                    if super::super::current_team_player(game, player).is_some() {
                        let cur: Rc<dyn LivingObj> = game.current_living().unwrap().me_living();
                        crate::effects::hide_effect::HideEffect::new(item.property3).start(&cur);
                    }
                } else {
                    let living: Rc<dyn LivingObj> = player.clone();
                    crate::effects::hide_effect::HideEffect::new(item.property3).start(&living);
                }
            }
            1 => {
                for player2 in player.game().get_all_fight_players().iter() {
                    if player2.is_living() && player2.team() == player.team() {
                        let living: Rc<dyn LivingObj> = player2.clone();
                        crate::effects::hide_effect::HideEffect::new(item.property3).start(&living);
                    }
                }
            }
            _ => {}
        }
    }
}
