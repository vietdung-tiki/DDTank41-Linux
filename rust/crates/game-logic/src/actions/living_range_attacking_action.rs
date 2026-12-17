//! C#: Game.Logic/Actions/LivingRangeAttackingAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/LivingRangeAttackingAction.cs:8 `class LivingRangeAttackingAction : BaseAction`
pub struct LivingRangeAttackingAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 10 living
    pub living: Rc<dyn LivingObj>,
    /// C#: 12 players (None = C# null)
    pub players: Option<Vec<Rc<Player>>>,
    /// C#: 14 fx
    pub fx: i32,
    /// C#: 16 tx
    pub tx: i32,
    /// C#: 18 action
    pub action: String,
    /// C#: 20 removeFrost
    pub remove_frost: bool,
    /// C#: 22 directDamage
    pub direct_damage: bool,
    /// C#: 24 fy
    pub fy: i32,
    /// C#: 26 ty
    pub ty: i32,
    /// C#: 27 _damagePlus
    pub damage_plus: f32,
}

impl LivingRangeAttackingAction {
    /// C#: Actions/LivingRangeAttackingAction.cs:29 (constructor; C# default `damagePlus = 0f`)
    pub fn new(living: &Rc<dyn LivingObj>, fx: i32, tx: i32, action: &str, delay: i32, remove_frost: bool, direct_damage: bool, players: Option<&[Rc<Player>]>, fy: i32, ty: i32, damage_plus: f32) -> Rc<Self> {
        Rc::new(LivingRangeAttackingAction {
            base: BaseActionData::new_finish(delay, 1000),
            living: living.clone(),
            players: players.map(|p| p.to_vec()),
            fx,
            tx,
            action: action.to_string(),
            remove_frost,
            direct_damage,
            fy,
            ty,
            damage_plus,
        })
    }

    /// C#: Actions/LivingRangeAttackingAction.cs:112 (private)
    fn make_damage(&self, current_living: &Rc<dyn LivingObj>) -> i32 {
        let me = self.living.living();
        let cl = current_living.living();
        let base_damage = me.base_damage.get();
        let mut base_guard = cl.base_guard.get();
        let mut defence = cl.defence.get();
        let attack = me.attack.get();
        if cl.add_armor.get() && current_living.as_player().and_then(|p| p.deputy_weapon()).is_some() {
            let dw = current_living.as_player().unwrap().deputy_weapon().unwrap();
            let property7 = dw.template.get().expect("null: DeputyWeapon.Template").property7 + cast::to_i32(1.1f64.powf(dw.strengthen_level.get() as f64));
            base_guard += property7 as f64;
            defence += property7 as f64;
        }
        if me.ignore_armor.get() {
            base_guard = 0.0;
            defence = 0.0;
        }
        // float + float, then widened
        let current_damage_plus = me.current_damage_plus.get() + self.damage_plus;
        let current_shoot_minus = me.current_shoot_minus.get();
        let g3 = (3 * me.grade.get()) as f64;
        let grade = 0.95 * (base_guard - g3) / (500.0 + base_guard - g3);
        let lucky = me.lucky.get();
        let num = if defence - lucky >= 0.0 { 0.95 * (defence - lucky) / (600.0 + defence - lucky) } else { 0.0 };
        let mut num1 = base_damage * (1.0 + attack * 0.001) * (1.0 - (grade + num - grade * num)) * current_damage_plus as f64 * current_shoot_minus as f64;
        if !self.direct_damage {
            let r = current_living.get_direct_demage_rect();
            let (lx, ly) = (self.living.x(), self.living.y());
            // int arithmetic (unchecked), then Math.Sqrt
            let dx = r.x.wrapping_sub(lx);
            let dy = r.y.wrapping_sub(ly);
            let num2 = (dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy)) as f64).sqrt();
            let span = (self.tx - self.fx).checked_abs().expect("OverflowException: Math.Abs");
            num1 = num1 * (1.0 - num2 / span as f64 / 4.0);
        }
        if num1 < 0.0 {
            return 1;
        }
        cast::to_i32(num1)
    }

    /// C#: Actions/LivingRangeAttackingAction.cs:151 (private)
    fn make_critical_damage(&self, current_living: &Rc<dyn LivingObj>, damage: i32) -> i32 {
        let lucky = self.living.living().lucky.get();
        // C#: Det.NewRandom().Next(100000)
        if 75000.0 * lucky / (lucky + 800.0) <= rnd::next_max(100000) as f64 {
            return 0;
        }
        let cl = current_living.living();
        let reduce_crit_fisrt_gem = cl.reduce_crit_fisrt_gem.get() + cl.reduce_crit_second_gem.get();
        cast::to_i32((0.5 + lucky * 0.0003) * damage as f64) * (100 - reduce_crit_fisrt_gem) / 100
    }
}

impl IAction for LivingRangeAttackingAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingRangeAttackingAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingRangeAttackingAction.cs:44 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        let id = self.living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(61);
        let map = game.map();
        let mut livings = map.find_players_rect(self.fx, self.tx, self.players.as_deref(), self.fy, self.ty);
        if self.living.as_player().is_some() {
            livings.clear();
            livings.extend(map.get_all_livings());
            livings.extend(map.get_all_players());
        }
        let mut count = livings.len() as i32;
        for current_living in livings.iter() {
            if self.living.is_friendly(current_living) {
                count -= 1;
            }
        }
        pkg.write_int(count);
        self.living.living().set_sync_at_time(false);
        base_action::try_finally(
            || {
                for current_living in livings.iter() {
                    current_living.living().set_sync_at_time(false);
                    if self.living.is_friendly(current_living) {
                        continue;
                    }
                    let mut dander = 0;
                    if current_living.is_hide() {
                        current_living.set_is_hide(false);
                        game.send_game_update_hide_state(current_living);
                    }
                    if self.remove_frost && current_living.is_frost() {
                        current_living.set_is_frost(false);
                    }
                    let mut damage = self.make_damage(current_living);
                    let mut critical = self.make_critical_damage(current_living, damage);
                    let mut total_damage = 0;
                    if current_living.as_player().is_some() {
                        current_living.on_taked_damage(current_living, &mut damage, &mut critical);
                    }
                    if current_living.take_damage(&self.living, &mut damage, &mut critical, "范围攻击") {
                        total_damage = damage + critical;
                        if let Some(player) = current_living.as_player() {
                            dander = player.dander();
                        }
                    }
                    pkg.write_int(current_living.phys().id());
                    pkg.write_int(total_damage);
                    pkg.write_int(current_living.living().blood());
                    pkg.write_int(dander);
                    pkg.write_int(1);
                }
                game.send_to_all(&mut pkg);
                self.base.finish(tick);
            },
            || {
                self.living.living().set_sync_at_time(true);
                for living2 in livings.iter() {
                    living2.living().set_sync_at_time(true);
                }
            },
        );
    }
}
