//! C#: Game.Logic/Actions/LivingBeatDirectAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/LivingBeatDirectAction.cs:8 `class LivingBeatDirectAction : BaseAction`
pub struct LivingBeatDirectAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 10 living_0
    pub living_0: Rc<dyn LivingObj>,
    /// C#: 12 living_1
    pub living_1: Rc<dyn LivingObj>,
    /// C#: 14 string_0 (null-safe: written as "" when empty)
    pub string_0: String,
    /// C#: 16 int_0 (livingCount)
    pub int_0: i32,
    /// C#: 18 int_1 (attackEffect)
    pub int_1: i32,
}

impl LivingBeatDirectAction {
    /// C#: Actions/LivingBeatDirectAction.cs:20 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, action: &str, delay: i32, living_count: i32, attack_effect: i32) -> Rc<Self> {
        Rc::new(LivingBeatDirectAction {
            base: BaseActionData::new(delay),
            living_0: living.clone(),
            living_1: target.clone(),
            string_0: action.to_string(),
            int_0: living_count,
            int_1: attack_effect,
        })
    }

    /// C#: Actions/LivingBeatDirectAction.cs:72 (protected)
    pub fn make_critical_damage(&self, base_damage: i32) -> i32 {
        let lucky = self.living_0.living().lucky.get();
        // C#: ThreadSafeRandom.NextStatic(100)
        if lucky * 45.0 / (800.0 + lucky) > rnd::next_max(100) as f64 {
            let t = self.living_1.living();
            let num = t.reduce_crit_fisrt_gem.get() + t.reduce_crit_second_gem.get();
            let mut num2 = cast::to_i32((0.5 + lucky * 0.00015) * base_damage as f64);
            num2 = num2 * (100 - num) / 100;
            let fb = self.living_0.living().fight_buffers();
            if fb.consortion_add_critical.get() > 0 {
                num2 += fb.consortion_add_critical.get();
            }
            return num2;
        }
        0
    }
}

impl IAction for LivingBeatDirectAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingBeatDirectAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingBeatDirectAction.cs:30 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        self.living_1.living().set_sync_at_time(false);
        base_action::try_finally(
            || {
                let id = self.living_0.phys().id();
                let mut pkg = Packet::with_client(91, id);
                pkg.param1 = id;
                pkg.write_byte(58);
                pkg.write_string(&self.string_0);
                pkg.write_int(self.int_0);
                let mut i = 1;
                while i <= self.int_0 {
                    let mut damage_amount = self.living_0.make_damage(&self.living_1);
                    let mut critical_amount = self.make_critical_damage(damage_amount);
                    let mut val = 0;
                    if let Some(p) = self.living_1.as_player() {
                        val = p.dander();
                    }
                    if self.living_1.is_frost() {
                        self.living_1.set_is_frost(false);
                        game.method_30(&self.living_1);
                    }
                    if !self.living_1.take_damage(&self.living_0, &mut damage_amount, &mut critical_amount, "小怪伤血") {
                        // C#: Console.WriteLine("//error beat direct damage")
                    }
                    pkg.write_int(self.living_1.phys().id());
                    pkg.write_int(damage_amount + critical_amount);
                    pkg.write_int(self.living_1.living().blood());
                    pkg.write_int(val);
                    pkg.write_int(self.int_1);
                    i += 1;
                }
                game.send_to_all(&mut pkg);
                self.base.finish(tick);
            },
            || self.living_1.living().set_sync_at_time(true),
        );
    }
}
