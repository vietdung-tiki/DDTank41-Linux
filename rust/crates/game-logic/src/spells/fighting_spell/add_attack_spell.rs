//! C#: Game.Logic/Spells/FightingSpell/AddAttackSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/AddAttackSpell.cs:7 `class AddAttackSpell : ISpellHandler` [SpellAttibute(14)]
pub struct AddAttackSpell;

impl ISpellHandler for AddAttackSpell {
    /// C#: Spells/FightingSpell/AddAttackSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, item: &'static ItemTemplateInfo) {
        if player.is_living() {
            let ball_id = player.current_ball().expect("null: CurrentBall").id;
            if (ball_id != 3 && ball_id != 5 && ball_id != 1) || (item.template_id != 10001 && item.template_id != 10002) {
                player.set_shoot_count(player.shoot_count() + item.property2);
                if item.property2 == 2 {
                    player.current_shoot_minus.set(player.current_shoot_minus.get() * 0.6f32);
                } else {
                    player.current_shoot_minus.set(player.current_shoot_minus.get() * 0.9f32);
                }
            } else {
                player.set_shoot_count(1);
            }
        } else {
            let cur = match super::super::current_team_player(game, player) {
                Some(c) => c,
                None => return,
            };
            // C# quirk: the ball test reads the item user's CurrentBall, not the current living's
            let ball_id = player.current_ball().expect("null: CurrentBall").id;
            if (ball_id != 3 && ball_id != 5 && ball_id != 1) || (item.template_id != 10001 && item.template_id != 10002) {
                cur.set_shoot_count(cur.shoot_count() + item.property2);
                if item.property2 == 2 {
                    cur.current_shoot_minus.set(cur.current_shoot_minus.get() * 0.6f32);
                } else {
                    cur.current_shoot_minus.set(cur.current_shoot_minus.get() * 0.9f32);
                }
            } else {
                cur.set_shoot_count(1);
            }
        }
    }
}
