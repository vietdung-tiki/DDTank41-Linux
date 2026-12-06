//! C#: Game.Logic/Spells/FightingSpell/BreachDefenceSpell.cs (complete skeleton).

use crate::prelude::*;

/// C#: Spells/FightingSpell/BreachDefenceSpell.cs:8 `class BreachDefenceSpell : ISpellHandler` [SpellAttibute(8)]
pub struct BreachDefenceSpell;

impl ISpellHandler for BreachDefenceSpell {
    /// C#: Spells/FightingSpell/BreachDefenceSpell.cs:10
    fn execute(&self, game: &Rc<BaseGame>, player: &Rc<Player>, _item: &'static ItemTemplateInfo) {
        if player.is_living() {
            player.ignore_armor.set(true);
            let living: Rc<dyn LivingObj> = player.clone();
            let action: Rc<dyn IAction> = crate::actions::fight_achievement_action::FightAchievementAction::new(&living, EFightAchievementType::IgnoreArmor, player.direction(), 1200);
            game.add_action(&action);
        } else if super::super::current_team_player(game, player).is_some() {
            let cur: Rc<dyn LivingObj> = game.current_living().unwrap().me_living();
            cur.living().ignore_armor.set(true);
            let action: Rc<dyn IAction> = crate::actions::fight_achievement_action::FightAchievementAction::new(&cur, EFightAchievementType::IgnoreArmor, cur.direction(), 1200);
            game.add_action(&action);
        }
    }
}
