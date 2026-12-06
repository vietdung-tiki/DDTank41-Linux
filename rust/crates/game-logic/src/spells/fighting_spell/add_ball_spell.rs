//! C#: Game.Logic/Spells/FightingSpell/AddBallSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/AddBallSpell.cs:7 `class AddBallSpell : ISpellHandler` [SpellAttibute(15)]
pub struct AddBallSpell;

impl ISpellHandler for AddBallSpell {
    /// C#: Spells/FightingSpell/AddBallSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        if player.is_special_skill() {
            return;
        }
        if player.is_living() {
            let ball_id = player.current_ball().expect("null: CurrentBall").id;
            if (ball_id == 3 || ball_id == 5 || ball_id == 1) && item.template_id == 10003 {
                player.set_ball_count(1);
                return;
            }
            player.current_damage_plus.set(player.current_damage_plus.get() * 0.5f32);
            player.set_ball_count(item.property2);
        } else if let Some(cur) = super::super::current_team_player(game, player) {
            let ball_id = cur.current_ball().expect("null: CurrentBall").id;
            if (ball_id == 3 || ball_id == 5 || ball_id == 1) && item.template_id == 10003 {
                cur.set_ball_count(1);
                return;
            }
            cur.current_damage_plus.set(cur.current_damage_plus.get() * 0.5f32);
            cur.set_ball_count(item.property2);
        }
    }
}
