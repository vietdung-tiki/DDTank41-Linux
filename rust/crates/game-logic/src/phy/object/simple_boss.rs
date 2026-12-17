//! C#: Game.Logic/Phy/Object/SimpleBoss.cs (complete). `SimpleBoss : TurnedLiving`, a PVE boss
//! that takes turns, driven by its brain (`NpcInfo.Script`). `SimpleWingBoss : SimpleBoss` is the
//! same Rust struct with `wing == true` (see simple_wing_boss.rs).

use crate::actions::living_say_action::LivingSayAction;
use crate::ai::{script_mgr, ABrain, SimpleBrain};
use crate::prelude::*;

/// Key of `Dictionary<Player, int>`: C# reference equality (and the default object hash).
#[derive(Clone)]
pub struct PlayerKey(pub Rc<Player>);

impl PartialEq for PlayerKey {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// C#: Phy/Object/SimpleBoss.cs:15 `class SimpleBoss : TurnedLiving`
pub struct SimpleBoss {
    pub me: Weak<SimpleBoss>,
    pub tl: TurnedLivingData,
    // C#: 17 static ILog ilog_1: tracing
    /// C#: 19 `new NpcInfo npcInfo_0` (hides Living.m_npcInfo, which stays null)
    pub npc_info: &'static NpcInfo,
    /// C#: 21 abrain_0 (owned: the brain holds `Weak`s back to this boss and its game)
    pub abrain: RefCell<Rc<dyn ABrain>>,
    /// C#: 23 list_0 (`Child`)
    pub list_0: RefCell<Vec<Rc<SimpleNpc>>>,
    /// C#: 25 dictionary_0 (damage taken per player, for FindMostHatefulPlayer)
    pub dictionary_0: RefCell<NetDict<PlayerKey, i32>>,
    /// The C# runtime type is SimpleWingBoss (SimpleWingBoss.cs:6): `x is SimpleWingBoss`.
    pub wing: bool,
}

impl std::ops::Deref for SimpleBoss {
    type Target = TurnedLivingData;
    fn deref(&self) -> &TurnedLivingData {
        &self.tl
    }
}

/// `ilog_1.ErrorFormat(fmt, ex)` after a caught brain exception.
fn log_brain_error(what: &str) {
    tracing::error!("{what}");
}

impl SimpleBoss {
    /// `this` (strong).
    pub fn me(&self) -> Rc<SimpleBoss> {
        self.me.upgrade().expect("SimpleBoss dropped")
    }

    /// C#: Phy/Object/SimpleBoss.cs:47 `SimpleBoss(int id, BaseGame game, NpcInfo npcInfo, int direction, int type, string actions)`.
    /// `npc_info` None = C# null: `npcInfo.Camp` in the base call throws.
    pub fn new(id: i32, game: &Rc<BaseGame>, npc_info: Option<&'static NpcInfo>, direction: i32, type_: i32, actions: &str) -> Rc<SimpleBoss> {
        SimpleBoss::new_imp(id, game, npc_info, direction, type_, actions, false)
    }

    /// The SimpleBoss ctor; `wing` = the object being built is a SimpleWingBoss.
    pub(crate) fn new_imp(id: i32, game: &Rc<BaseGame>, npc_info: Option<&'static NpcInfo>, direction: i32, type_: i32, actions: &str, wing: bool) -> Rc<SimpleBoss> {
        let npc_info = npc_info.unwrap_or_else(|| panic!("NullReferenceException: npcInfo"));
        // `: base(id, game, npcInfo.Camp, npcInfo.Name, npcInfo.ModelID, npcInfo.Blood, npcInfo.Immunity, direction)`
        let this = Rc::new_cyclic(|w: &Weak<SimpleBoss>| {
            let me_l: Weak<dyn LivingObj> = w.clone();
            SimpleBoss {
                me: w.clone(),
                tl: TurnedLivingData::new(me_l, id, game, npc_info.camp, &npc_info.name, &npc_info.model_id, npc_info.blood, npc_info.immunity, direction),
                npc_info,
                // placeholder until the ctor body below picks the brain
                abrain: RefCell::new(SimpleBrain::simple()),
                list_0: RefCell::new(Vec::new()),
                dictionary_0: RefCell::new(NetDict::new()),
                wing,
            }
        });
        // ctor body
        match type_ {
            0 => this.set_type_(ELivingType::ClearEnemy),
            1 => this.set_type_(ELivingType::SimpleBoss),
            2 => this.set_type_(ELivingType::SimpleNpc1),
            3 => this.set_type_(ELivingType::BossSpecialDie),
            _ => this.set_type_(ELivingType(type_)),
        }
        this.set_action_str(actions);
        let mut abrain = script_mgr::create_instance(Some(&npc_info.script)).and_then(|s| s.as_brain());
        if abrain.is_none() {
            tracing::error!("Can't create abrain :{}", npc_info.script);
            abrain = Some(SimpleBrain::simple());
        }
        let abrain = abrain.unwrap();
        *this.abrain.borrow_mut() = abrain.clone();
        abrain.brain().set_game(Some(&this.game()));
        let me_l: Rc<dyn LivingObj> = this.clone();
        abrain.brain().set_body(Some(&me_l));
        if try_catch(|| abrain.on_created()).is_none() {
            log_brain_error("SimpleBoss Created error");
        }
        this
    }

    /// `abrain_0` (cloned out of the cell before calling into the script).
    pub fn brain(&self) -> Rc<dyn ABrain> {
        self.abrain.borrow().clone()
    }

    /// C#: SimpleBoss.cs:27 `new NpcInfo NpcInfo` (hides `LivingData::npc_info`)
    pub fn npc_info(&self) -> &'static NpcInfo {
        self.npc_info
    }

    /// C#: SimpleBoss.cs:29 property `Child` (the live list)
    pub fn child(&self) -> RefMut<'_, Vec<Rc<SimpleNpc>>> {
        self.list_0.borrow_mut()
    }

    /// C#: SimpleBoss.cs:31 property `CurrentLivingNpcNum`
    pub fn current_living_npc_num(&self) -> i32 {
        let child = self.list_0.borrow();
        let mut num = 0;
        for item in child.iter() {
            if !item.is_living() {
                num += 1;
            }
        }
        child.len() as i32 - num
    }

    /// C#: Phy/Object/SimpleBoss.cs:121
    pub fn find_child_livings(&self) -> Vec<Rc<SimpleNpc>> {
        let mut simple_npcs = Vec::new();
        // lock (list_0): one game thread
        for list0 in self.list_0.borrow().iter() {
            if !list0.is_living() {
                continue;
            }
            simple_npcs.push(list0.clone());
        }
        simple_npcs
    }

    /// C#: Phy/Object/SimpleBoss.cs:139
    pub fn clear_died_living(&self) {
        let mut npcs: Vec<Rc<SimpleNpc>> = Vec::new();
        for child in self.list_0.borrow().iter() {
            if child.is_living() {
                continue;
            }
            npcs.push(child.clone());
        }
        let mut list = self.list_0.borrow_mut();
        for npc in npcs.iter() {
            // List.Remove: first element that is the same object
            if let Some(i) = list.iter().position(|x| Rc::ptr_eq(x, npc)) {
                list.remove(i);
            }
        }
    }

    /// C#: Phy/Object/SimpleBoss.cs:176
    pub fn find_most_hateful_player(&self) -> Option<Rc<Player>> {
        let d = self.dictionary_0.borrow();
        if d.len() > 0 {
            let mut key_value_pair = d.iter().next().map(|(k, v)| (k.clone(), *v)).unwrap();
            for (k, v) in d.iter() {
                if key_value_pair.1 < *v {
                    key_value_pair = (k.clone(), *v);
                }
            }
            return Some(key_value_pair.0 .0);
        }
        None
    }

    /// C#: Phy/Object/SimpleBoss.cs:193 `CreateBoss(int id, int x, int y, int direction, int type)` (creates a child NPC)
    pub fn create_boss(&self, id: i32, x: i32, y: i32, direction: i32, type_: i32) -> Rc<SimpleNpc> {
        let simple_npc = self.game().create_npc_dir(id, x, y, type_, direction);
        self.list_0.borrow_mut().push(simple_npc.clone());
        simple_npc
    }

    /// C#: Phy/Object/SimpleBoss.cs:200 `CreateChild(id, x, y, disToSecond, maxCount)`
    pub fn create_child(&self, id: i32, x: i32, y: i32, dis_to_second: i32, max_count: i32) {
        self.create_child_dir(id, x, y, dis_to_second, max_count, -1);
    }

    /// C#: Phy/Object/SimpleBoss.cs:205 `CreateChild(id, x, y, disToSecond, maxCount, direction)`
    pub fn create_child_dir(&self, id: i32, x: i32, y: i32, dis_to_second: i32, max_count: i32, direction: i32) {
        if self.current_living_npc_num() < max_count {
            if max_count - self.current_living_npc_num() >= 2 {
                let npc = self.game().create_npc_dir(id, x + dis_to_second, y, 1, direction);
                self.list_0.borrow_mut().push(npc);
                let npc = self.game().create_npc_dir(id, x, y, 1, direction);
                self.list_0.borrow_mut().push(npc);
            } else if max_count - self.current_living_npc_num() == 1 {
                let npc = self.game().create_npc_dir(id, x, y, 1, direction);
                self.list_0.borrow_mut().push(npc);
            }
        }
    }

    /// C#: Phy/Object/SimpleBoss.cs:221 `CreateChild(id, x, y, showBlood, config)`
    pub fn create_child_config(&self, id: i32, x: i32, y: i32, show_blood: bool, config: Option<Rc<LivingConfig>>) -> Rc<SimpleNpc> {
        self.create_child_type_dir_config(id, x, y, 1, -1, show_blood, config)
    }

    /// C#: Phy/Object/SimpleBoss.cs:226 `CreateChild(id, x, y, dir, showBlood, config)`
    pub fn create_child_dir_config(&self, id: i32, x: i32, y: i32, dir: i32, show_blood: bool, config: Option<Rc<LivingConfig>>) -> Rc<SimpleNpc> {
        self.create_child_type_dir_config(id, x, y, 1, dir, show_blood, config)
    }

    /// C#: Phy/Object/SimpleBoss.cs:231 `CreateChild(id, x, y, type, dir, showBlood, config)`
    pub fn create_child_type_dir_config(&self, id: i32, x: i32, y: i32, type_: i32, dir: i32, show_blood: bool, config: Option<Rc<LivingConfig>>) -> Rc<SimpleNpc> {
        let game = self.game();
        let simple_npc = game.create_npc_dir_config(id, x, y, type_, dir, config);
        self.list_0.borrow_mut().push(simple_npc.clone());
        if !show_blood {
            let l: Rc<dyn LivingObj> = simple_npc.clone();
            game.send_living_show_blood(&l, 0);
        }
        simple_npc
    }

    /// C#: Phy/Object/SimpleBoss.cs:242 `CreateChild(int id, Point[] brithPoint, int maxCount, int maxCountForOnce, int type)`
    /// (`type` is unused in C#: the children are created with type 1 through CreateChild(.., 4, maxCount)).
    pub fn create_child_points(&self, id: i32, brith_point: &[Point], max_count: i32, max_count_for_once: i32, type_: i32) {
        let mut num;
        let num2 = rnd::next_range(0, max_count_for_once);
        for _i in 0..num2 {
            num = rnd::next_range(0, brith_point.len() as i32);
            let p = brith_point.get(num as usize).copied().unwrap_or_else(|| panic!("IndexOutOfRangeException: brithPoint[{num}]"));
            self.create_child(id, p.x, p.y, 4, max_count);
        }
    }

    /// C#: Phy/Object/SimpleBoss.cs:253
    pub fn find_child_living(&self, npc_id: i32) -> Vec<Rc<SimpleNpc>> {
        let mut list = Vec::new();
        for item in self.list_0.borrow().iter() {
            if item.is_living() && item.npc_info().id == npc_id {
                list.push(item.clone());
            }
        }
        list
    }

    /// C#: Phy/Object/SimpleBoss.cs:266
    pub fn remove_all_child(&self) {
        // C# iterates the live list; Die() does not touch it on valid paths.
        let child: Vec<Rc<SimpleNpc>> = self.list_0.borrow().clone();
        for item in child.iter() {
            if item.is_living() {
                item.die();
            }
        }
        *self.list_0.borrow_mut() = Vec::new();
    }

    /// C#: Phy/Object/SimpleBoss.cs:278
    pub fn random_say(&self, msg: &[&str], type_: i32, delay: i32, finish_time: i32) {
        let num = rnd::next_range(0, msg.len() as i32);
        let text = *msg.get(num as usize).unwrap_or_else(|| panic!("IndexOutOfRangeException: msg[{num}]"));
        let a: Rc<dyn IAction> = LivingSayAction::new(&self.me_living(), text, type_, delay, finish_time);
        self.game().add_action(&a);
    }
}

impl PhysObj for SimpleBoss {
    fn phys(&self) -> &PhysicsData {
        &self.tl.living.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_living(&self) -> Option<Rc<dyn LivingObj>> {
        Some(self.me())
    }
    fn as_turned_living(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        Some(self.me())
    }
    fn as_simple_boss(&self) -> Option<Rc<SimpleBoss>> {
        Some(self.me())
    }
    fn as_simple_wing_boss(&self) -> Option<Rc<SimpleBoss>> {
        if self.wing {
            Some(self.me())
        } else {
            None
        }
    }
    /// Physics base
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    /// Physics base
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    /// base: living
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        living::base_collided_by_object(self, phy)
    }
    /// C#: Phy/Object/SimpleBoss.cs:112 (override: only `base.Die()`)
    fn die(&self) {
        living::base_die(self)
    }
    /// C#: Phy/Object/SimpleBoss.cs:418 (override)
    fn dispose(&self) {
        physics::base_dispose(self);
        let brain = self.brain();
        if try_catch(|| brain.dispose()).is_none() {
            log_brain_error("SimpleBoss Dispose error");
        }
    }
    /// Physics base
    fn get_collide_point(&self) -> Point {
        physics::base_get_collide_point(self)
    }
    /// C#: Phy/Object/SimpleBoss.cs:286 (override)
    fn prepare_new_turn(&self) {
        living::base_prepare_new_turn(self);
        let brain = self.brain();
        if try_catch(|| brain.on_begin_new_turn()).is_none() {
            log_brain_error("SimpleBoss BeginNewTurn error");
        }
    }
    /// Physics base
    fn set_map(&self, map: Option<&Rc<Map>>) {
        physics::base_set_map(self, map)
    }
    /// Physics base
    fn set_xy(&self, x: i32, y: i32) {
        physics::base_set_xy(self, x, y)
    }
    /// base: living
    fn start_moving(&self) {
        living::base_start_moving(self)
    }
    /// Physics base
    fn stop_moving(&self) {
        physics::base_stop_moving(self)
    }
}

impl LivingObj for SimpleBoss {
    fn living(&self) -> &LivingData {
        &self.tl.living
    }
    fn me_living(&self) -> Rc<dyn LivingObj> {
        self.me()
    }
    /// base: living
    fn add_blood(&self, value: i32) -> i32 {
        living::base_add_blood(self, value)
    }
    /// base: living
    fn add_blood_type(&self, value: i32, type_: i32) -> i32 {
        living::base_add_blood_type(self, value, type_)
    }
    /// C#: Phy/Object/SimpleBoss.cs:117 (override `Die(int delay)`: only `base.Die(delay)`)
    fn die_delay(&self, delay: i32) {
        living::base_die_delay(self, delay)
    }
    /// base: living
    fn die_delay_send(&self, delay: i32, send_to_client: bool) {
        living::base_die_delay_send(self, delay, send_to_client)
    }
    /// base: living
    fn die_send(&self, send_client: bool) {
        living::base_die_send(self, send_client)
    }
    /// C#: Phy/Object/SimpleBoss.cs:392 (override)
    fn on_heal(&self, blood: i32) {
        let brain = self.brain();
        if try_catch(|| brain.on_heal(blood)).is_none() {
            log_brain_error("SimpleBoss OnHeal error");
        }
        living::base_on_heal(self, blood);
    }
    /// C#: Phy/Object/SimpleBoss.cs:405 (override)
    fn on_die(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_die()).is_none() {
            log_brain_error("SimpleBoss OnDie Error");
        }
        living::base_on_die(self);
    }
    /// base: living
    fn on_after_killing_living(&self, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        living::base_on_after_killing_living(self, target, damage_amount, critical_amount)
    }
    /// C#: Phy/Object/SimpleBoss.cs:345 (override)
    fn on_after_taked_bomb(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_after_taked_bomb()).is_none() {
            log_brain_error("SimpleBoss OnAfterTakedBomb error");
        }
    }
    /// C#: Phy/Object/SimpleBoss.cs:329 (override; the C# catch does not log)
    fn on_before_taked_bomb(&self) {
        let brain = self.brain();
        let _ = try_catch(|| brain.on_before_taked_bomb());
    }
    /// C#: Phy/Object/SimpleBoss.cs:380 (override)
    fn on_after_taked_frozen(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_after_taked_frozen()).is_none() {
            log_brain_error("SimpleBoss OnAfterTakedFrozen error");
        }
    }
    /// C#: Phy/Object/SimpleBoss.cs:368 (override)
    fn on_after_take_damage(&self, source: &Rc<dyn LivingObj>) {
        let brain = self.brain();
        if try_catch(|| brain.on_after_take_damage(source)).is_none() {
            log_brain_error("SimpleBoss OnAfterTakedDamage error");
        }
    }
    /// base: living
    fn pick_phy(&self, phy: &Rc<dyn PhysicalObject>) {
        living::base_pick_phy(self, phy)
    }
    /// base: living
    fn pick_box(&self, box_: &Rc<GameBox>) {
        living::base_pick_box(self, box_)
    }
    /// base: living
    fn pick_ball(&self, ball: &Rc<Ball>) {
        living::base_pick_ball(self, ball)
    }
    /// C#: Phy/Object/SimpleBoss.cs:299 (override)
    fn prepare_self_turn(&self) {
        turned_living::base_prepare_self_turn(self);
        self.add_delay(self.npc_info.delay);
        let brain = self.brain();
        if try_catch(|| brain.on_begin_self_turn()).is_none() {
            log_brain_error("SimpleBoss BeginSelfTurn error");
        }
    }
    /// base: living
    fn reduced_blood(&self, value: i32) -> i32 {
        living::base_reduced_blood(self, value)
    }
    /// C#: Phy/Object/SimpleBoss.cs:90 (override)
    fn reset(&self) {
        let n = self.npc_info;
        self.max_blood.set(n.blood);
        self.base_damage.set(n.base_damage as f64);
        self.base_guard.set(n.base_guard as f64);
        self.attack.set(n.attack as f64);
        self.defence.set(n.defence as f64);
        self.agility.set(n.agility as f64);
        self.lucky.set(n.lucky as f64);
        self.grade.set(n.level);
        self.experience.set(n.experience);
        self.set_rect(n.x, n.y, n.width, n.height);
        self.set_relate_demagem_rect(n.x, n.y, n.width, n.height);
        if self.direction.get() == 1 {
            self.re_set_rect_with_dir();
        }
        self.set_fire_x(n.fire_x);
        self.set_fire_y(n.fire_y);
        turned_living::base_reset(self);
    }
    /// base: living
    fn pet_take_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_pet_take_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// base: living
    fn pet_share_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_pet_share_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// base: living
    fn speed_mult_x(&self, value: i32) {
        living::base_speed_mult_x(self, value)
    }
    /// C#: Phy/Object/SimpleBoss.cs:356 (override)
    fn on_die_by_bomb(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_die_by_bomb()).is_none() {
            log_brain_error("SimpleBoss OnDieByBomb error");
        }
    }
    /// C#: Phy/Object/SimpleBoss.cs:313 (override)
    fn start_attacking(&self) {
        living::base_start_attacking(self);
        let brain = self.brain();
        if try_catch(|| brain.on_start_attacking()).is_none() {
            log_brain_error("SimpleBoss StartAttacking error");
        }
        if self.is_attacking() {
            self.stop_attacking();
        }
    }
    /// base: living
    fn start_moving_delay(&self, delay: i32, speed: i32) {
        living::base_start_moving_delay(self, delay, speed)
    }
    /// C#: Phy/Object/SimpleBoss.cs:340 (override: only `base.StopAttacking()`)
    fn stop_attacking(&self) {
        living::base_stop_attacking(self)
    }
    /// base: living
    fn before_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        living::base_before_taked_damage(self, source, damage_amount, critical_amount)
    }
    /// C#: Phy/Object/SimpleBoss.cs:159 (override)
    fn take_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        let result = living::base_take_damage(self, source, damage_amount, critical_amount, msg);
        if let Some(key) = source.as_player() {
            let num = *damage_amount + *critical_amount;
            let key = PlayerKey(key);
            let mut d = self.dictionary_0.borrow_mut();
            if let Some(v) = d.get_mut(&key) {
                *v += num;
                return result;
            }
            d.insert(key, num);
        }
        result
    }
    /// base: living
    fn share_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_share_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// base: living
    fn remove_blood(&self, value: i32) -> i32 {
        living::base_remove_blood(self, value)
    }
    /// C#: Phy/Object/SimpleBoss.cs:436 (override)
    fn on_die_new_method(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_die_new_method()).is_none() {
            log_brain_error("SimpleBoss OnDie Error");
        }
        living::base_on_die_new_method(self);
    }
}

impl TurnedLivingObj for SimpleBoss {
    fn tl(&self) -> &TurnedLivingData {
        &self.tl
    }
    fn me_turned(&self) -> Rc<dyn TurnedLivingObj> {
        self.me()
    }
    /// base: turned_living
    fn start_game(&self) {
        turned_living::base_start_game(self)
    }
    /// base: turned_living
    fn skip(&self, spend_time: i32) {
        turned_living::base_skip(self, spend_time)
    }
}
