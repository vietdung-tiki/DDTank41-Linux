//! C#: Game.Logic/Phy/Object/SimpleNpc.cs (complete). `SimpleNpc : Living`, a PVE monster driven
//! by its brain (`NpcInfo.Script`, created through the script registry).

use crate::ai::{script_mgr, ABrain, SimpleBrain};
use crate::prelude::*;

/// C#: Phy/Object/SimpleNpc.cs:12 `class SimpleNpc : Living`
pub struct SimpleNpc {
    pub me: Weak<SimpleNpc>,
    pub living: LivingData,
    // C#: 14 static ILog ilog_1: tracing
    /// C#: 16 `new NpcInfo npcInfo_0` (hides Living.m_npcInfo, which stays null)
    pub npc_info: &'static NpcInfo,
    /// C#: 18 abrain_0 (owned: the brain holds `Weak`s back to this NPC and its game)
    pub abrain: RefCell<Rc<dyn ABrain>>,
}

impl std::ops::Deref for SimpleNpc {
    type Target = LivingData;
    fn deref(&self) -> &LivingData {
        &self.living
    }
}

/// `ilog_1.ErrorFormat(fmt, ex)` after a caught brain exception.
fn log_brain_error(what: &str) {
    tracing::error!("{what}");
}

impl SimpleNpc {
    /// `this` (strong).
    pub fn me(&self) -> Rc<SimpleNpc> {
        self.me.upgrade().expect("SimpleNpc dropped")
    }

    /// C#: Phy/Object/SimpleNpc.cs:22 `SimpleNpc(int id, BaseGame game, NpcInfo npcInfo, int type, int direction, string action)`.
    /// `npc_info` None = C# null (`NPCInfoMgr.GetNpcInfoById` of an unknown id): `npcInfo.Camp` in the
    /// base call throws.
    pub fn new(id: i32, game: &Rc<BaseGame>, npc_info: Option<&'static NpcInfo>, type_: i32, direction: i32, action: &str) -> Rc<SimpleNpc> {
        let npc_info = npc_info.unwrap_or_else(|| panic!("NullReferenceException: npcInfo"));
        // `: base(id, game, npcInfo.Camp, npcInfo.Name, npcInfo.ModelID, npcInfo.Blood, npcInfo.Immunity, direction)`
        let this = Rc::new_cyclic(|w: &Weak<SimpleNpc>| {
            let me_l: Weak<dyn LivingObj> = w.clone();
            SimpleNpc {
                me: w.clone(),
                living: LivingData::new(me_l, id, game, npc_info.camp, &npc_info.name, &npc_info.model_id, npc_info.blood, npc_info.immunity, direction),
                npc_info,
                // placeholder until the ctor body below picks the brain
                abrain: RefCell::new(SimpleBrain::simple()),
            }
        });
        // ctor body
        if type_ == 0 {
            this.set_type_(ELivingType::SimpleNpc);
        } else {
            this.set_type_(ELivingType::SimpleNpc1);
        }
        this.set_action_str(action);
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
            log_brain_error("SimpleNpc Created error");
        }
        this
    }

    /// `abrain_0` (cloned out of the cell before calling into the script).
    pub fn brain(&self) -> Rc<dyn ABrain> {
        self.abrain.borrow().clone()
    }

    /// C#: SimpleNpc.cs:20 `new NpcInfo NpcInfo` (hides `LivingData::npc_info`)
    pub fn npc_info(&self) -> &'static NpcInfo {
        self.npc_info
    }

    /// C#: Phy/Object/SimpleNpc.cs:73
    pub fn get_drop_item_info(&self) {
        let game = self.game();
        let p = match game.current_living().and_then(|c| c.as_player()) {
            None => return,
            Some(p) => p,
        };
        let mut gold = 0;
        let mut money = 0;
        let mut gifttoken = 0;
        let mut infos: Vec<Rc<ItemInfo>> = Vec::new();
        // C# `infos == null`: NPCDrop leaves it null unless it returns true. (C# also keeps it null
        // when GetDropItems returned true without creating one item; Rust then calls AddGold(0),
        // AddMoney(0), AddGiftToken(0) below.)
        if !DropInventory::npc_drop(self.npc_info.drop_id, &mut infos) {
            return;
        }
        for info in infos.iter() {
            let temp_info = ItemInfo::find_special_item_info(info, &mut gold, &mut money, &mut gifttoken);
            if let Some(temp_info) = temp_info {
                let category_id = temp_info.template.get().expect("null: Template").category_id;
                if category_id == 10 {
                    p.player_detail().add_template(&temp_info, EBageType::FightBag, info.count.get(), EGameView::dungeonTypeGet);
                } else {
                    p.player_detail().add_template(&temp_info, EBageType::TempBag, info.count.get(), EGameView::dungeonTypeGet);
                }
            }
        }
        p.player_detail().add_gold(gold);
        p.player_detail().add_money(money);
        p.player_detail().add_gift_token(gifttoken);
    }
}

impl PhysObj for SimpleNpc {
    fn phys(&self) -> &PhysicsData {
        &self.living.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_living(&self) -> Option<Rc<dyn LivingObj>> {
        Some(self.me())
    }
    fn as_simple_npc(&self) -> Option<Rc<SimpleNpc>> {
        Some(self.me())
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
    /// C#: Phy/Object/SimpleNpc.cs:109 (override)
    fn die(&self) {
        self.get_drop_item_info();
        living::base_die(self);
    }
    /// C#: Phy/Object/SimpleNpc.cs:174 (override)
    fn dispose(&self) {
        physics::base_dispose(self);
        let brain = self.brain();
        if try_catch(|| brain.dispose()).is_none() {
            log_brain_error("SimpleNpc Dispose error");
        }
    }
    /// Physics base
    fn get_collide_point(&self) -> Point {
        physics::base_get_collide_point(self)
    }
    /// C#: Phy/Object/SimpleNpc.cs:121 (override)
    fn prepare_new_turn(&self) {
        living::base_prepare_new_turn(self);
        let brain = self.brain();
        if try_catch(|| brain.on_begin_new_turn()).is_none() {
            log_brain_error("SimpleNpc BeginNewTurn error");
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

impl LivingObj for SimpleNpc {
    fn living(&self) -> &LivingData {
        &self.living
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
    /// C#: Phy/Object/SimpleNpc.cs:115 (override `Die(int delay)`)
    fn die_delay(&self, delay: i32) {
        self.get_drop_item_info();
        living::base_die_delay(self, delay);
    }
    /// base: living
    fn die_delay_send(&self, delay: i32, send_to_client: bool) {
        living::base_die_delay_send(self, delay, send_to_client)
    }
    /// base: living
    fn die_send(&self, send_client: bool) {
        living::base_die_send(self, send_client)
    }
    /// C#: Phy/Object/SimpleNpc.cs:223 (override)
    fn on_heal(&self, blood: i32) {
        let brain = self.brain();
        if try_catch(|| brain.on_heal(blood)).is_none() {
            log_brain_error("SimpleNpc OnHeal error");
        }
        living::base_on_heal(self, blood);
    }
    /// C#: Phy/Object/SimpleNpc.cs:236 (override)
    fn on_die(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_die()).is_none() {
            log_brain_error("SimpleNpc OnDie Error");
        }
        living::base_on_die(self);
    }
    /// base: living
    fn on_after_killing_living(&self, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        living::base_on_after_killing_living(self, target, damage_amount, critical_amount)
    }
    /// C#: Phy/Object/SimpleNpc.cs:187 (override)
    fn on_after_taked_bomb(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_after_taked_bomb()).is_none() {
            log_brain_error("SimpleNpc OnAfterTakedBomb error");
        }
    }
    /// C#: Phy/Object/SimpleNpc.cs:146 (override)
    fn on_before_taked_bomb(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_before_taked_bomb()).is_none() {
            log_brain_error("SimpleNpc OnBeforeTakedBomb error");
        }
    }
    /// C#: Phy/Object/SimpleNpc.cs:211 (override)
    fn on_after_taked_frozen(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_after_taked_frozen()).is_none() {
            log_brain_error("SimpleBoss OnAfterTakedFrozen error");
        }
    }
    /// C#: Phy/Object/SimpleNpc.cs:199 (override)
    fn on_after_take_damage(&self, source: &Rc<dyn LivingObj>) {
        let brain = self.brain();
        if try_catch(|| brain.on_after_take_damage(source)).is_none() {
            log_brain_error("SimpleNpc OnAfterTakedDamage error");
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
    /// base: living
    fn prepare_self_turn(&self) {
        living::base_prepare_self_turn(self)
    }
    /// base: living
    fn reduced_blood(&self, value: i32) -> i32 {
        living::base_reduced_blood(self, value)
    }
    /// C#: Phy/Object/SimpleNpc.cs:53 (override)
    fn reset(&self) {
        let n = self.npc_info;
        self.agility.set(n.agility as f64);
        self.attack.set(n.attack as f64);
        self.base_damage.set(n.base_damage as f64);
        self.base_guard.set(n.base_guard as f64);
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
        living::base_reset(self);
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
    /// C#: Phy/Object/SimpleNpc.cs:158 (override)
    fn on_die_by_bomb(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_die_by_bomb()).is_none() {
            log_brain_error("SimpleNpc OnDieByBomb error");
        }
    }
    /// C#: Phy/Object/SimpleNpc.cs:134 (override)
    fn start_attacking(&self) {
        living::base_start_attacking(self);
        let brain = self.brain();
        if try_catch(|| brain.on_start_attacking()).is_none() {
            log_brain_error("SimpleNpc StartAttacking error");
        }
    }
    /// base: living
    fn start_moving_delay(&self, delay: i32, speed: i32) {
        living::base_start_moving_delay(self, delay, speed)
    }
    /// C#: Phy/Object/SimpleNpc.cs:170 (override: only `base.StopAttacking()`)
    fn stop_attacking(&self) {
        living::base_stop_attacking(self)
    }
    /// base: living
    fn before_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        living::base_before_taked_damage(self, source, damage_amount, critical_amount)
    }
    /// base: living
    fn take_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_take_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// base: living
    fn share_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_share_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// base: living
    fn remove_blood(&self, value: i32) -> i32 {
        living::base_remove_blood(self, value)
    }
    /// C#: Phy/Object/SimpleNpc.cs:254 (override)
    fn on_die_new_method(&self) {
        let brain = self.brain();
        if try_catch(|| brain.on_die_new_method()).is_none() {
            log_brain_error("SimpleNpc OnDie Error");
        }
        living::base_on_die_new_method(self);
    }
}
