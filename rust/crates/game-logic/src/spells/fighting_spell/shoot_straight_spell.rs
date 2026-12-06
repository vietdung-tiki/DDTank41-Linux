//! C#: Game.Logic/Spells/FightingSpell/ShootStraightSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/ShootStraightSpell.cs:7 `class ShootStraightSpell : ISpellHandler` [SpellAttibute(12)]
pub struct ShootStraightSpell;

impl ISpellHandler for ShootStraightSpell {
    /// C#: Spells/FightingSpell/ShootStraightSpell.cs:9
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, _item: &'static ItemTemplateInfo) {
        if player.is_living() {
            player.control_ball.set(true);
            player.current_shoot_minus.set(player.current_shoot_minus.get() * 0.5f32);
        } else if super::super::current_team_player(game, player).is_some() {
            let cur: Rc<dyn LivingObj> = game.current_living().unwrap().me_living();
            cur.living().control_ball.set(true);
            cur.living().current_shoot_minus.set(cur.living().current_shoot_minus.get() * 0.5f32);
        }
    }
}
