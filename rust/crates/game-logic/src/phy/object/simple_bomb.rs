//! C#: Game.Logic/Phy/Object/SimpleBomb.cs (`SimpleBomb : BombObject`).

use crate::prelude::*;
use crate::actions::fight_achievement_action::FightAchievementAction;
use crate::actions::living_after_heal_action::LivingAfterHealAction;
use crate::actions::living_after_shooted_action::LivingAfterShootedAction;
use crate::actions::living_after_shooted_frozen::LivingAfterShootedFrozen;
use crate::actions::living_before_shooted_action::LivingBeforeShootedAction;
use crate::effects::ice_fronze_effect::IceFronzeEffect;

/// C#: Phy/Object/SimpleBomb.cs:13
pub struct SimpleBomb {
    pub me: Weak<SimpleBomb>,
    pub bo: BombObjectData,
    /// C#: 15 digMap
    pub dig_map: Cell<bool>,
    /// C#: 17 m_actions
    pub actions: RefCell<Vec<BombAction>>,
    /// C#: 19 m_bombed
    pub bombed: Cell<bool>,
    /// C#: 21 m_controled
    pub controled: Cell<bool>,
    /// C#: 23 m_game (back reference)
    pub game: Weak<BaseGame>,
    /// C#: 25 m_info
    pub info: &'static BallInfo,
    /// C#: 27 m_lifeTime
    pub life_time: Cell<f32>,
    /// C#: 29 m_owner (strong: the bomb is short-lived and C# keeps the owner alive)
    pub owner: Rc<dyn LivingObj>,
    /// C#: 31 m_petActions
    pub pet_actions: RefCell<Vec<BombAction>>,
    /// C#: 33 m_petRadius
    pub pet_radius: Cell<i32>,
    /// C#: 35 m_power
    pub power: Cell<f64>,
    /// C#: 37 m_radius
    pub radius: Cell<i32>,
    /// C#: 39 m_shape (may be null)
    pub shape: Option<&'static Tile>,
    /// C#: 41 m_type
    pub type_: Cell<BombType>,
    /// C#: 43 m_angle
    pub angle: Cell<i32>,
}

impl std::ops::Deref for SimpleBomb {
    type Target = BombObjectData;
    fn deref(&self) -> &BombObjectData {
        &self.bo
    }
}

impl SimpleBomb {
    /// C#: Phy/Object/SimpleBomb.cs:57
    pub fn new(id: i32, type_: BombType, owner: &Rc<dyn LivingObj>, game: &Rc<BaseGame>, info: &'static BallInfo, shape: Option<&'static Tile>, controled: bool, angle: i32) -> Rc<SimpleBomb> {
        let bo = BombObjectData::new(id, info.mass as f32, info.weight as f32, info.wind as f32, info.drag_index as f32);
        Rc::new_cyclic(|me| SimpleBomb {
            me: me.clone(),
            bo,
            dig_map: Cell::new(!info.is_special()),
            actions: RefCell::new(Vec::new()),
            bombed: Cell::new(false),
            controled: Cell::new(controled),
            game: Rc::downgrade(game),
            info,
            life_time: Cell::new(0.0),
            owner: owner.clone(),
            pet_actions: RefCell::new(Vec::new()),
            pet_radius: Cell::new(80),
            power: Cell::new(info.power),
            radius: Cell::new(info.radii),
            shape,
            type_: Cell::new(type_),
            angle: Cell::new(net_abs(angle)),
        })
    }
    pub fn me(&self) -> Rc<SimpleBomb> {
        self.me.upgrade().expect("bomb alive")
    }
    pub fn game(&self) -> Rc<BaseGame> {
        self.game.upgrade().expect("game alive")
    }
    /// C#: Phy/Object/SimpleBomb.cs:45 property `Actions`
    pub fn actions(&self) -> std::cell::Ref<'_, Vec<BombAction>> {
        self.actions.borrow()
    }
    /// C#: Phy/Object/SimpleBomb.cs:47 property `BallInfo`
    pub fn ball_info(&self) -> &'static BallInfo {
        self.info
    }
    /// C#: Phy/Object/SimpleBomb.cs:49 property `DigMap`
    pub fn dig_map(&self) -> bool {
        self.dig_map.get()
    }
    /// C#: Phy/Object/SimpleBomb.cs:51 property `LifeTime`
    pub fn life_time(&self) -> f32 {
        self.life_time.get()
    }
    /// C#: Phy/Object/SimpleBomb.cs:53 property `Owner`
    pub fn owner(&self) -> Rc<dyn LivingObj> {
        self.owner.clone()
    }
    /// C#: Phy/Object/SimpleBomb.cs:55 property `PetActions`
    pub fn pet_actions(&self) -> std::cell::Ref<'_, Vec<BombAction>> {
        self.pet_actions.borrow()
    }
    /// C#: Phy/Object/SimpleBomb.cs:82
    pub fn bomb(&self) {
        self.stop_moving();
        self.phys().is_living.set(false);
        self.bombed.set(true);
    }
    /// C#: Phy/Object/SimpleBomb.cs:89 (private)
    pub fn bomb_imp(&self) {
        let map = self.phys().map().expect("null: m_map");
        let players_around: Vec<Rc<dyn LivingObj>> = map.find_hit_by_hit_piont(self.get_collide_point(), self.radius.get());
        for p3 in &players_around {
            if let Some(pl) = p3.as_player() {
                pl.on_before_bomb(cast::f32_to_i32(self.life_time.get() * 1000f32) + 1000);
            }
            if p3.is_no_hole() || p3.living().no_hole_turn.get() {
                p3.living().no_hole_turn.set(true);
                if !self.info.is_special() {
                    self.dig_map.set(false);
                }
            }
            p3.living().set_sync_at_time(false);
        }
        self.owner.living().set_sync_at_time(false);
        // C#: try { .. } finally { restore SyncAtTime } (the exception, if any, is rethrown)
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.bomb_imp_body(&players_around)));
        self.owner.living().set_sync_at_time(true);
        for item in &players_around {
            item.living().set_sync_at_time(true);
        }
        if let Err(e) = result {
            std::panic::resume_unwind(e);
        }
    }
    /// C#: Phy/Object/SimpleBomb.cs:439 (protected)
    pub fn make_pet_damage(&self, target: &Rc<dyn LivingObj>, p: Point) -> i32 {
        let _ = p; // C#: unused parameter
        if target.as_player().is_none() && (target.living().config().have_shield.get() || !target.living().config().can_take_damage.get() || target.living().config().is_helper.get()) {
            return 0;
        }
        let owner = self.owner.living();
        let t = target.living();
        let base_damage = owner.base_damage.get();
        let mut base_guard = t.base_guard.get();
        let mut defend = t.defence.get();
        let attack = owner.attack.get();
        if t.add_armor.get() && target.as_player().expect("null: target as Player").deputy_weapon().is_some() {
            let w = target.as_player().unwrap().deputy_weapon().unwrap();
            let add_point = cast::to_i32(target.get_hert_addition(&w));
            base_guard += add_point as f64;
            defend += add_point as f64;
        }
        if owner.ignore_armor.get() {
            base_guard = 0.0;
            defend = 0.0;
        }
        let damage_plus = owner.current_damage_plus.get();
        let shoot_minus = owner.current_shoot_minus.get();
        let grade3 = (3 * owner.grade.get()) as f64;
        let lucky = owner.lucky.get();
        let dr1 = 0.95 * (base_guard - grade3) / (500.0 + base_guard - grade3);
        let dr2 = if defend - lucky >= 0.0 { 0.95 * (defend - lucky) / (600.0 + defend - lucky) } else { 0.357 + defend * 1E-05 };
        let dr3 = owner.fight_buffers().world_boss_add_damage.get() as f64 * (1.0 - (base_guard / 200.0 + defend * 0.003));
        let damage = (dr3 + base_damage * (1.0 + attack * 0.001) * (1.0 - (dr1 + dr2 - dr1 * dr2))) * damage_plus as f64 * shoot_minus as f64;
        if damage < 0.0 { 1 } else { cast::to_i32(damage) }
    }
    /// C#: Phy/Object/SimpleBomb.cs:469 (protected)
    pub fn take_damage_frozen(&self, target: &Rc<dyn LivingObj>) -> bool {
        let p = Point::new(self.x(), self.y());
        if target.distance_point(p) < self.radius.get() as f64 {
            return true;
        }
        false
    }
    /// C#: Phy/Object/SimpleBomb.cs:479 (protected)
    pub fn make_damage(&self, target: &Rc<dyn LivingObj>) -> i32 {
        {
            let cfg = target.living().config();
            if (!cfg.can_take_damage.get() || cfg.have_shield.get()) && (target.as_simple_boss().is_some() || target.as_simple_npc().is_some()) {
                return 0;
            }
        }
        let owner = self.owner.living();
        let t = target.living();
        let base_damage = owner.base_damage.get();
        let mut base_guard = t.base_guard.get();
        let mut defence = t.defence.get();
        let attack = owner.attack.get();
        if t.add_armor.get() && target.as_player().expect("null: target as Player").deputy_weapon().is_some() {
            let w = target.as_player().unwrap().deputy_weapon().unwrap();
            let add_point = cast::to_i32(target.get_hert_addition(&w));
            base_guard += add_point as f64;
            defence += add_point as f64;
        }
        if owner.ignore_armor.get() || t.config().cancel_guard.get() {
            base_guard = 0.0;
            defence = 0.0;
        }
        let damage_plus = owner.current_damage_plus.get();
        let shoot_minus = owner.current_shoot_minus.get();
        let grade3 = (3 * owner.grade.get()) as f64;
        let lucky = owner.lucky.get();
        let dr1 = 0.95 * (base_guard - grade3) / (500.0 + base_guard - grade3);
        let dr2 = if defence - lucky >= 0.0 { 0.95 * (defence - lucky) / (600.0 + defence - lucky) } else { 0.0 };
        let dr3 = owner.fight_buffers().world_boss_add_damage.get() as f64 * (1.0 - (base_guard / 200.0 + defence * 0.003));
        let mut damage = (dr3 + base_damage * (1.0 + attack * 0.001) * (1.0 - (dr1 + dr2 - dr1 * dr2))) * damage_plus as f64 * shoot_minus as f64;
        let p = Point::new(self.x(), self.y());
        let distance = target.distance_point(p);
        if distance < self.radius.get() as f64 {
            damage *= 1.0 - distance / self.radius.get() as f64 / 4.0;
            let same = std::ptr::addr_eq(Rc::as_ptr(target), Rc::as_ptr(&self.owner));
            if self.owner.as_player().is_some() && target.as_player().is_some() && !same && !same {
                let mut targets_diferentes = 0;
                let angle = self.angle.get();
                if (self.owner.direction() == 1 && angle >= 91) || (self.owner.direction() == -1 && angle <= 89) {
                    let v = owner.added_value_effect.get();
                    owner.added_value_effect.set(v + 1);
                    let a: Rc<dyn IAction> = FightAchievementAction::new(&self.owner, EFightAchievementType::EmperorOfPlayingBack, v, 1200);
                    self.game().add_action(&a);
                }
                let tid = target.phys().id();
                {
                    let mut ls = owner.last_shots.borrow_mut();
                    if ls.contains_key(&tid) {
                        *ls.get_mut(&tid).unwrap() += 1;
                    } else {
                        ls.try_add(tid, 1);
                    }
                }
                let hit9 = {
                    let ls = owner.last_shots.borrow();
                    ls.contains_key(&tid) && *ls.get(&tid).unwrap() >= 9
                };
                if owner.prop1.get() >= 1 && owner.prop2.get() >= 1 && hit9 {
                    let a: Rc<dyn IAction> = FightAchievementAction::new(&self.owner, EFightAchievementType::GodOfPrecision, self.owner.direction(), 1200);
                    self.game().add_action(&a);
                }
                for (_ids, v) in owner.last_shots.borrow().iter() {
                    if *v >= 1 {
                        targets_diferentes += 1;
                    }
                }
                if targets_diferentes >= 2 {
                    let v = owner.added_value_effect.get();
                    owner.added_value_effect.set(v + 1);
                    let a: Rc<dyn IAction> = FightAchievementAction::new(&self.owner, EFightAchievementType::AcrobatMaster, v, 1200);
                    self.game().add_action(&a);
                }
            }
            if damage < 0.0 {
                return 1;
            }
            return cast::to_i32(damage);
        }
        0
    }
}

impl SimpleBomb {
    /// `m_actions.Add(new BombAction(m_lifeTime, type, p1, p2, p3, p4))`
    fn add_action(&self, type_: ActionType, p1: i32, p2: i32, p3: i32, p4: i32) {
        let a = BombAction::new(self.life_time.get(), type_, p1, p2, p3, p4);
        self.actions.borrow_mut().push(a);
    }
    /// `m_petActions.Add(new BombAction(time, type, p1, p2, p3, p4))`
    fn add_pet_action(&self, time: f32, type_: ActionType, p1: i32, p2: i32, p3: i32, p4: i32) {
        self.pet_actions.borrow_mut().push(BombAction::new(time, type_, p1, p2, p3, p4));
    }

    /// C#: Phy/Object/SimpleBomb.cs:109-407, the `try` block of `BombImp`.
    fn bomb_imp_body(&self, players_around: &[Rc<dyn LivingObj>]) {
        let map = self.phys().map().expect("null: m_map");
        let owner = self.owner.clone();
        let lt = self.life_time.get();
        if self.dig_map.get() {
            map.dig(self.phys().x.get(), self.phys().y.get(), self.shape, None);
        }
        self.add_action(ActionType::BOMB, self.phys().x.get(), self.phys().y.get(), if self.dig_map.get() { 1 } else { 0 }, 0);
        let type_ = self.type_.get();
        if type_ == BombType::FORZEN {
            for item2 in players_around {
                let is_npc = item2.as_simple_npc().is_some();
                let is_boss = item2.as_simple_boss().is_some();
                if owner.as_simple_boss().is_some() && {
                    let effect: Rc<dyn Effect> = IceFronzeEffect::new(100);
                    effect.start(item2)
                } {
                    self.add_action(ActionType::FORZEN, item2.phys().id(), 0, 0, 0);
                } else if owner.as_player().is_some() && item2.as_player().is_none() && item2.living().config().damage_forzen.get() {
                    let v = unbox_i32(&item2.phys().properties2());
                    item2.phys().set_properties2(Some(Rc::new(v - 1)));
                    let delay = cast::to_i32((((lt + 1f32) * 1000f32) as f64).round_ties_even());
                    if unbox_i32(&item2.phys().properties2()) <= 0 {
                        item2.play_movie("die", delay, 0);
                        item2.die_delay(delay);
                    } else {
                        item2.play_movie("cry", delay, 0);
                    }
                } else if is_npc
                    || item2.as_player().is_some()
                    || (is_boss && item2.living().config().is_helper.get())
                    || (is_boss && item2.living().config().can_frost.get())
                {
                    if is_npc && item2.living().config().can_frost.get() {
                        self.add_action(ActionType::DO_ACTION, item2.phys().id(), 0, 0, item2.do_action());
                        item2.set_is_frost(true);
                    } else if {
                        let effect: Rc<dyn Effect> = IceFronzeEffect::new(2);
                        effect.start(item2)
                    } {
                        self.add_action(ActionType::FORZEN, item2.phys().id(), 0, 0, 0);
                    } else {
                        self.add_action(ActionType::FORZEN, -1, 0, 0, 0);
                        self.add_action(ActionType::UNANGLE, item2.phys().id(), 0, 0, 0);
                    }
                }
                if is_boss || is_npc {
                    let a: Rc<dyn IAction> = LivingAfterShootedFrozen::new(item2, cast::f32_to_i32((lt + 1f32) * 1000f32));
                    self.game().add_action(&a);
                }
                if item2.state() == 1 {
                    item2.living().set_sync_at_time(true);
                    item2.set_state(0);
                }
            }
        } else if type_ == BombType::FLY {
            if self.phys().y.get() > 10 && lt > 0.04f32 {
                if !map.is_empty(self.phys().x.get(), self.phys().y.get()) {
                    let mut point = PointF::new(0f32 - self.v_x(), 0f32 - self.v_y());
                    point = point.normalize(5f32);
                    self.phys().x.set(self.phys().x.get() - cast::f32_to_i32(point.x));
                    self.phys().y.set(self.phys().y.get() - cast::f32_to_i32(point.y));
                }
                owner.set_xy(self.phys().x.get(), self.phys().y.get());
                owner.start_moving();
                self.add_action(ActionType::TRANSLATE, self.phys().x.get(), self.phys().y.get(), 0, 0);
                self.add_action(ActionType::START_MOVE, owner.phys().id(), owner.x(), owner.y(), if owner.phys().is_living() { 1 } else { 0 });
                owner.as_player().expect("null: m_owner as Player").on_player_any_shell_throw();
            }
        } else if type_ == BombType::CURE {
            for item3 in players_around {
                let num: f64 = if map.find_players(self.get_collide_point(), self.radius.get()) { 0.4 } else { 1.0 };
                let mut num2: i32;
                if self.info.id == 10009 {
                    let num3 = cast::to_i32((lt as f64).round_ties_even());
                    num2 = owner.living().pet_effects().add_blood_percent.get() * item3.living().max_blood() / 100;
                    if num3 > 1 {
                        num2 *= num3;
                    }
                    if owner.living().team() == item3.living().team() {
                        item3.add_blood(num2);
                        let pl = item3.as_player().expect("InvalidCastException: (Player)item3");
                        pl.living().total_cure.set(pl.living().total_cure.get() + num2);
                        self.add_action(ActionType::CURE, item3.phys().id(), item3.living().blood(), num2, 0);
                    } else {
                        item3.add_blood_type(-num2, 1);
                        self.add_action(ActionType::KILL_PLAYER, item3.phys().id(), num2, 1, item3.living().blood());
                    }
                } else {
                    let op = owner.as_player().expect("InvalidCastException: (Player)m_owner");
                    let sw = op.player_detail().second_weapon().expect("null: SecondWeapon");
                    let tpl = sw.template.get().expect("null: SecondWeapon.Template");
                    num2 = cast::to_i32(tpl.property7 as f64 * 1.1f64.powf(sw.strengthen_level.get() as f64) * num);
                    num2 += owner.living().fight_buffers().consortion_add_blood_gun_count.get();
                    num2 += owner.living().pet_effects().increase_angelic_point.get();
                    if let Some(pl) = item3.as_player() {
                        pl.living().total_cure.set(pl.living().total_cure.get() + num2);
                        item3.add_blood(num2);
                        self.add_action(ActionType::CURE, item3.phys().id(), item3.living().blood(), num2, 0);
                    }
                    if (item3.as_simple_boss().is_some() || item3.as_simple_npc().is_some()) && item3.living().config().is_helper.get() {
                        let game = self.game();
                        if game.blood_buff.get() > 0 {
                            num2 = game.blood_buff.get();
                        }
                        item3.add_blood(num2);
                        let tc = &item3.living().total_cure;
                        tc.set(tc.get() + num2);
                        self.add_action(ActionType::CURE, item3.phys().id(), item3.living().blood(), num2, 0);
                        let a: Rc<dyn IAction> = LivingAfterHealAction::new(&owner, item3, num2, cast::f32_to_i32((lt + 1f32) * 1000f32));
                        game.add_action(&a);
                    }
                }
                if self.info.id != 10009 {
                    owner.as_player().expect("null: m_owner as Player").on_player_shoot_cure();
                }
                owner.as_player().expect("null: m_owner as Player").on_player_any_shell_throw();
            }
        } else {
            self.bomb_imp_damage(players_around, &map, &owner, lt);
        }
        self.die();
    }

    /// C#: Phy/Object/SimpleBomb.cs:251-404, the `default:` case of `BombImp` (`break` = return).
    fn bomb_imp_damage(&self, players_around: &[Rc<dyn LivingObj>], map: &Rc<Map>, owner: &Rc<dyn LivingObj>, lt: f32) {
        let mut friendly_boss: Option<Rc<SimpleBoss>> = None;
        let mut _is_front = true;
        let mut damage: i32;
        let mut critical: i32 = 0;
        for p2 in players_around {
            if owner.is_friendly(p2) || (owner.as_player().is_some() && p2.living().config().is_helper.get()) || (p2.as_player().is_none() && !p2.living().config().can_take_damage.get()) {
                continue;
            }
            // C#: `if ((p2 is SimpleBoss || p2 is SimpleNpc) && (HaveShield || BallCanDamage..)) damage = 0;`
            // is a dead store: MakeDamage overwrites `damage` below.
            let a: Rc<dyn IAction> = LivingBeforeShootedAction::new(owner, p2, cast::f32_to_i32((lt + 0.5f32) * 700f32));
            self.game().add_action(&a);
            p2.on_make_damage(p2);
            damage = self.make_damage(p2);
            if damage != 0 {
                critical = owner.make_critical_damage(p2, damage);
                owner.on_taked_damage(owner, &mut damage, &mut critical);
                if p2.take_damage(owner, &mut damage, &mut critical, "Fire") {
                    _is_front = false;
                    self.add_action(ActionType::KILL_PLAYER, p2.phys().id(), damage + critical, if critical == 0 { 1 } else { 2 }, p2.living().blood());
                    let fb = p2.living().config().friendly_boss.borrow().clone();
                    if p2.as_simple_boss().is_some() && fb.id != 0 && fb.can_share_damage {
                        friendly_boss = self.game().find_boss_with_id(fb.id);
                        if fb.action_str != "" {
                            // C#: SetActionStr(friendlyBoss) dereferences a null boss
                            let b = friendly_boss.as_ref().unwrap_or_else(|| panic!("NullReferenceException: friendlyBoss"));
                            fb.set_action_str(b);
                        }
                        if let Some(b) = &friendly_boss {
                            if b.share_damage(owner, &mut damage, &mut critical, "QuyDepTrai") {
                                self.add_action(ActionType::KILL_PLAYER, b.phys().id(), damage + critical, if critical == 0 { 1 } else { 2 }, b.living().blood());
                            }
                        }
                    }
                } else {
                    self.add_action(ActionType::UNFORZEN, p2.phys().id(), 0, 0, 0);
                }
                if owner.as_player().is_some() && p2.as_simple_boss().is_some() {
                    let t = &owner.living().total_dame_living;
                    t.set(t.get() + critical + damage);
                }
                if let Some(pl) = p2.as_player() {
                    let mut dander = pl.dander();
                    let reduce = owner.living().fight_buffers().consortion_reduce_dander.get();
                    if reduce > 0 {
                        dander -= dander * owner.living().fight_buffers().consortion_reduce_dander.get() / 100;
                        pl.set_dander_prop(dander);
                    }
                    self.add_action(ActionType::DANDER, p2.phys().id(), dander, 0, 0);
                }
                if p2.as_simple_boss().is_some() || p2.as_simple_npc().is_some() {
                    let game = self.game();
                    if !game.is_pve_game() {
                        panic!("InvalidCastException: (PVEGame)m_game");
                    }
                    game.on_shooted();
                    let a: Rc<dyn IAction> = LivingAfterShootedAction::new(owner, p2, cast::f32_to_i32((lt + 1f32) * 1000f32));
                    game.add_action(&a);
                    // C#: `if (p2.DoAction > -1) { /* DO_ACTION commented out */ }`
                }
            } else if damage == 0 && critical == 0 {
                if p2.as_simple_boss().is_some() && p2.do_action() > -1 {
                    self.add_action(ActionType::DO_ACTION, p2.phys().id(), 0, 0, p2.do_action());
                }
            }
            if p2.phys().is_living() {
                p2.start_moving_delay(cast::f32_to_i32((lt + 1f32) * 1000f32), 12);
                self.add_action(ActionType::START_MOVE, p2.phys().id(), p2.x(), p2.y(), if p2.phys().is_living() { 1 } else { 0 });
            }
            if let Some(b) = &friendly_boss {
                if b.phys().is_living() {
                    b.start_moving_delay(cast::f32_to_i32((lt + 1f32) * 1000f32), 12);
                    self.add_action(ActionType::START_MOVE, b.phys().id(), b.x(), b.y(), if b.phys().is_living() { 1 } else { 0 });
                }
            }
            p2.send_after_shooted_action(cast::to_i32((lt as f64 + 1.0) * 1000.0));
        }
        let player_around_for_pet = map.find_hit_by_hit_piont(self.get_collide_point(), self.pet_radius.get());
        if owner.as_player().is_none() || owner.as_player().unwrap().shoot_count() != 1 || owner.living().pet_effects().pet_base_att.get() == 0 {
            return;
        }
        if player_around_for_pet.is_empty() {
            self.add_pet_action(0f32, ActionType::NULLSHOOT, 0, 0, 0, 0);
            return;
        }
        for p in &player_around_for_pet {
            let cfg = p.living().config();
            if cfg.have_shield.get() || (cfg.keep_life.get() && p.living().blood() == 1) || (p.as_player().is_none() && !cfg.can_take_damage.get()) {
                self.add_pet_action(0f32, ActionType::NULLSHOOT, 0, 0, 0, 0);
            } else {
                if std::ptr::addr_eq(Rc::as_ptr(p), Rc::as_ptr(owner)) {
                    continue;
                }
                damage = self.make_pet_damage(p, self.get_collide_point());
                if damage <= 0 {
                    continue;
                }
                damage = damage * owner.living().pet_effects().pet_base_att.get() / 100;
                critical = owner.make_critical_damage(p, damage);
                if owner.as_player().is_some() {
                    owner.on_taked_pet_damage(owner, &mut damage, &mut critical);
                }
                owner.on_make_damage_ref(owner, p, &mut damage, &mut critical);
                if p.pet_take_damage(owner, &mut damage, &mut critical, "PetFire") {
                    let lt = self.life_time.get();
                    if let Some(pl) = p.as_player() {
                        self.add_pet_action(lt, ActionType::PET, p.phys().id(), damage + critical, pl.dander(), p.living().blood());
                    } else {
                        let fb = p.living().config().friendly_boss.borrow().clone();
                        if p.as_simple_boss().is_some() && fb.id != 0 && fb.can_share_damage {
                            friendly_boss = self.game().find_boss_with_id(fb.id);
                            if let Some(b) = &friendly_boss {
                                if b.pet_share_damage(owner, &mut damage, &mut critical, "QuyDepTrai") {
                                    self.add_pet_action(lt, ActionType::PET, b.phys().id(), damage + critical, 0, b.living().blood());
                                }
                            }
                        }
                        self.add_pet_action(lt, ActionType::PET, p.phys().id(), damage + critical, 0, p.living().blood());
                    }
                }
            }
        }
    }
}
impl PhysObj for SimpleBomb {
    fn phys(&self) -> &PhysicsData {
        &self.bo.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_bomb_object(&self) -> Option<Rc<dyn BombObj>> {
        Some(self.me())
    }
    fn as_simple_bomb(&self) -> Option<Rc<SimpleBomb>> {
        Some(self.me())
    }
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        physics::base_collided_by_object(self, phy)
    }
    fn die(&self) {
        physics::base_die(self)
    }
    fn dispose(&self) {
        physics::base_dispose(self)
    }
    fn get_collide_point(&self) -> Point {
        physics::base_get_collide_point(self)
    }
    fn prepare_new_turn(&self) {
        physics::base_prepare_new_turn(self)
    }
    fn set_map(&self, map: Option<&Rc<Map>>) {
        bomb_object::base_set_map(self, map)
    }
    fn set_xy(&self, x: i32, y: i32) {
        bomb_object::base_set_xy(self, x, y)
    }
    /// C#: Phy/Object/SimpleBomb.cs:551 (override)
    fn start_moving(&self) {
        physics::base_start_moving(self);
        *self.actions.borrow_mut() = Vec::new();
        *self.pet_actions.borrow_mut() = Vec::new();
        let _ = self.game().life_time();
        while self.phys().is_moving.get() && self.phys().is_living.get() {
            self.life_time.set(self.life_time.get() + 0.04f32);
            let point = self.complete_next_move_point(0.04f32);
            self.move_to(point.x, point.y);
            if self.phys().is_living.get() {
                if ((self.life_time.get() * 100f32) as f64).round_ties_even() % 40.0 == 0.0 && point.y > 0 {
                    self.game().add_temp_point(point.x, point.y);
                }
                if self.controled.get() && self.v_y() > 0f32 {
                    let map = self.phys().map().expect("null: m_map");
                    let living = map.find_nearest_enemy(self.phys().x.get(), self.phys().y.get(), 150.0, &self.owner);
                    if let Some(living) = living {
                        let mut point2 = if living.as_simple_boss().is_none() {
                            Point::new(living.x() - self.phys().x.get(), living.y() - self.phys().y.get())
                        } else {
                            let dis = living.get_direct_demage_rect();
                            Point::new(dis.x - self.phys().x.get() + 20, dis.y + dis.height - self.phys().y.get())
                        };
                        point2 = point2.normalize(1000);
                        self.set_speed_xy(point2.x, point2.y);
                        self.update_force_factor(0f32, 0f32, 0f32);
                        self.controled.set(false);
                        self.add_action(ActionType::CHANGE_SPEED, point2.x, point2.y, 0, 0);
                    }
                }
            }
            if self.bombed.get() {
                self.bombed.set(false);
                self.bomb_imp();
            }
        }
    }
    fn stop_moving(&self) {
        physics::base_stop_moving(self)
    }
}

impl BombObj for SimpleBomb {
    fn bomb_obj(&self) -> &BombObjectData {
        &self.bo
    }
    fn me_bomb(&self) -> Rc<dyn BombObj> {
        self.me()
    }
    /// C#: Phy/Object/SimpleBomb.cs:418 (protected override)
    fn collide_ground(&self) {
        bomb_object::base_collide_ground(self);
        self.bomb();
    }
    /// C#: Phy/Object/SimpleBomb.cs:424 (protected override)
    fn collide_objects(&self, list: &[Rc<dyn PhysObj>]) {
        for physics in list {
            physics.collided_by_object(&self.me_phys());
            self.add_action(ActionType::PICK, physics.phys().id(), 0, 0, 0);
        }
    }
    /// C#: Phy/Object/SimpleBomb.cs:433 (protected override)
    fn flyout_map(&self) {
        self.add_action(ActionType::FLY_OUT, 0, 0, 0, 0);
        bomb_object::base_flyout_map(self);
    }
}

/// C# `(int)obj` unboxing of `Properties2` (null -> NullReferenceException, other type -> InvalidCastException).
fn unbox_i32(v: &Option<Rc<dyn Any>>) -> i32 {
    match v {
        Some(o) => *o.downcast_ref::<i32>().expect("InvalidCastException: (int)Properties2"),
        None => panic!("NullReferenceException: (int)Properties2"),
    }
}

/// `Math.Abs(int)`: OverflowException for int.MinValue.
fn net_abs(v: i32) -> i32 {
    if v == i32::MIN {
        panic!("OverflowException: Math.Abs");
    }
    v.abs()
}
