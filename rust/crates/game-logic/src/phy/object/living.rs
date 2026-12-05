//! C#: Game.Logic/Living.cs (class Living : Physics) -- skeleton (phase 2); see DESIGN.md.

use crate::prelude::*;

/// C#: Living.cs:18 (fields). Embedded in TurnedLivingData; `Deref`s to [`PhysicsData`].
pub struct LivingData {
    pub phys: PhysicsData,
    /// C#: 20 AddArmor
    pub add_armor: Cell<bool>,
    /// C#: 22 Agility
    pub agility: Cell<f64>,
    /// C#: 24 Attack
    pub attack: Cell<f64>,
    /// C#: 26 BaseDamage
    pub base_damage: Cell<f64>,
    /// C#: 28 BaseGuard
    pub base_guard: Cell<f64>,
    /// C#: 30 m_blockTurn
    pub block_turn: Cell<bool>,
    /// C#: 32 ControlBall
    pub control_ball: Cell<bool>,
    /// C#: 34 ReduceCritFisrtGem
    pub reduce_crit_fisrt_gem: Cell<i32>,
    /// C#: 36 ReduceCritSecondGem
    pub reduce_crit_second_gem: Cell<i32>,
    /// C#: 38 countBoom
    pub count_boom: Cell<i32>,
    /// C#: 40 totalCritical
    pub total_critical: Cell<i32>,
    /// C#: 42 totalShotTurn
    pub total_shot_turn: Cell<i32>,
    /// C#: 44 CurrentDamagePlus
    pub current_damage_plus: Cell<f32>,
    /// C#: 46 CurrentIsHitTarget
    pub current_is_hit_target: Cell<bool>,
    /// C#: 48 CurrentShootMinus
    pub current_shoot_minus: Cell<f32>,
    /// C#: 50 Defence
    pub defence: Cell<f64>,
    /// C#: 52 EffectsCount
    pub effects_count: Cell<i32>,
    /// C#: 54 EffectTrigger
    pub effect_trigger: Cell<bool>,
    /// C#: 56 Experience
    pub experience: Cell<i32>,
    /// C#: 58 FlyingPartical
    pub flying_partical: Cell<i32>,
    /// C#: 64 Grade
    pub grade: Cell<i32>,
    /// C#: 66 IgnoreArmor
    pub ignore_armor: Cell<bool>,
    /// C#: 68 LastLifeTimeShoot
    pub last_life_time_shoot: Cell<i32>,
    /// C#: 70 Lucky
    pub lucky: Cell<f64>,
    /// C#: 72 m_action
    pub action: RefCell<String>,
    /// C#: 74 m_autoBoot
    pub auto_boot: Cell<bool>,
    /// C#: 76 m_blood
    pub blood: Cell<i32>,
    /// C#: 78 m_config
    pub config: RefCell<Rc<LivingConfig>>,
    /// C#: 80 m_demageRect
    pub demage_rect: Cell<Rectangle>,
    /// C#: 82 m_direction
    pub direction: Cell<i32>,
    /// C#: 84 AddedValueEffect
    pub added_value_effect: Cell<i32>,
    /// C#: 86 m_doAction
    pub do_action: Cell<i32>,
    /// C#: 88 m_effectList
    pub effect_list: EffectList,
    /// C#: 90 m_FallCount
    pub fall_count: Cell<i32>,
    /// C#: 92 m_fightBufferInfo
    pub fight_buffer_info: RefCell<Rc<FightBufferInfo>>,
    /// C#: 94 m_FindCount
    pub find_count: Cell<i32>,
    /// C#: 96 m_game
    pub game: Weak<BaseGame>,
    /// C#: 98 m_isAttacking
    pub is_attacking: Cell<bool>,
    /// C#: 100 m_isFrost
    pub is_frost: Cell<bool>,
    /// C#: 102 m_isHide
    pub is_hide: Cell<bool>,
    /// C#: 104 m_isNoHole
    pub is_no_hole: Cell<bool>,
    /// C#: 106 m_isSeal
    pub is_seal: Cell<bool>,
    /// C#: 108 m_isSeal_pet
    pub is_seal_pet: Cell<bool>,
    /// C#: 110 m_maxBlood
    pub max_blood: Cell<i32>,
    /// C#: 112 m_modelId
    pub model_id: RefCell<String>,
    /// C#: 114 m_name
    pub name: RefCell<String>,
    /// C#: 116 m_degree
    pub degree: Cell<i32>,
    /// C#: 118 m_petEffects
    pub pet_effects: RefCell<Rc<PetEffectInfo>>,
    /// C#: 120 m_pictureTurn
    pub picture_turn: Cell<i32>,
    /// C#: 122 m_specialSkillDelay
    pub special_skill_delay: Cell<i32>,
    /// C#: 124 m_state
    pub state: Cell<i32>,
    /// C#: 126 m_syncAtTime
    pub sync_at_time: Cell<bool>,
    /// C#: 128 lastShots
    pub last_shots: RefCell<NetDict<i32, i32>>,
    /// C#: 130 m_team
    pub team: Cell<i32>,
    /// C#: 132 m_type
    pub type_: Cell<ELivingType>,
    /// C#: 134 m_vaneOpen
    pub vane_open: Cell<bool>,
    /// C#: 136 mau
    pub mau: Cell<i32>,
    /// C#: 138 MaxBeatDis
    pub max_beat_dis: Cell<i32>,
    /// C#: 140 NoHoleTurn
    pub no_hole_turn: Cell<bool>,
    /// C#: 142 PetEffectTrigger
    pub pet_effect_trigger: Cell<bool>,
    // C#: 144 Random rand: never drawn (engine.md 4.1); not ported
    /// C#: 146 ScoreArr
    pub score_arr: RefCell<Vec<i32>>,
    /// C#: 148 ShootMovieDelay
    pub shoot_movie_delay: Cell<i32>,
    /// C#: 150 TotalDameLiving
    pub total_dame_living: Cell<i32>,
    /// C#: 152 TotalHitTargetCount
    pub total_hit_target_count: Cell<i32>,
    /// C#: 154 TotalHurt
    pub total_hurt: Cell<i32>,
    /// C#: 156 TotalKill
    pub total_kill: Cell<i32>,
    /// C#: 158 TotalShootCount
    pub total_shoot_count: Cell<i32>,
    /// C#: 160 TurnNum
    pub turn_num: Cell<i32>,
    /// C#: 162 TotalCure
    pub total_cure: Cell<i32>,
    /// C#: 164 m_petEffectList
    pub pet_effect_list: PetEffectList,
    /// C#: 166 m_IsPet
    pub is_pet: Cell<bool>,
    /// C#: 168 AttackGemLimit
    pub attack_gem_limit: Cell<i32>,
    /// C#: 170 DefendGemLimit
    pub defend_gem_limit: Cell<i32>,
    /// C#: 172 Prop1
    pub prop1: Cell<i32>,
    /// C#: 174 Prop2
    pub prop2: Cell<i32>,
    // C#: 176 NpcInfo m_npcInfo: PVE only, not ported
    /// C#: 565 event LivingEventHandle BeginUseProp
    pub begin_use_prop: Event<Rc<dyn LivingObj>>,
    /// C#: 578 event LivingMakeDamageEventHandle BeforeMakeDamage
    pub before_make_damage: Event<LivingMakeDamageArgs>,
    /// C#: 579 event LivingMakeDamageEventHandle AfterMakeDamage
    pub after_make_damage: Event<LivingMakeDamageArgs>,
    /// C#: 581 event LivingTakedDamageEventHandle BeforeTakeDamage
    pub before_take_damage: Event<LivingTakedDamageArgs>,
    /// C#: 583 event LivingEventHandle BeginAttacked
    pub begin_attacked: Event<Rc<dyn LivingObj>>,
    /// C#: 585 event LivingEventHandle BeginAttacking
    pub begin_attacking: Event<Rc<dyn LivingObj>>,
    /// C#: 587 event LivingEventHandle BeginNextTurn
    pub begin_next_turn: Event<Rc<dyn LivingObj>>,
    /// C#: 589 event LivingEventHandle BeginSelfTurn
    pub begin_self_turn: Event<Rc<dyn LivingObj>>,
    /// C#: 591 event LivingEventHandle Died
    pub died: Event<Rc<dyn LivingObj>>,
    /// C#: 593 event LivingEventHandle EndAttacking
    pub end_attacking: Event<Rc<dyn LivingObj>>,
    /// C#: 595 event LivingTakedDamageEventHandle TakePlayerDamage
    pub take_player_damage: Event<LivingTakedDamageArgs>,
    /// C#: 597 event LivingTakedDamageEventHandle TakePetDamage
    pub take_pet_damage: Event<LivingTakedDamageArgs>,
    /// C#: 609 isequipturn (= false)
    pub isequipturn: Cell<bool>,
    /// C#: 2273 event LivingEventHandle PropUseItem
    pub prop_use_item: Event<Rc<dyn LivingObj>>,
    /// C#: 2287 event LivingTakedDamageEventHandle OnMakeDamageEvent
    pub on_make_damage_event: Event<LivingTakedDamageArgs>,
    /// C#: 2289 event KillLivingEventHanlde AfterKilledByLiving
    pub after_killed_by_living: Event<KillLivingArgs>,
    /// C#: 2291 event KillLivingEventHanlde AfterKillingLiving
    pub after_killing_living: Event<KillLivingArgs>,
    /// C#: 335 auto-property FireX
    pub fire_x: Cell<i32>,
    /// C#: 337 auto-property FireY
    pub fire_y: Cell<i32>,
    /// C#: 400 auto-property IsSay
    pub is_say: Cell<bool>,
    /// C#: 563 auto-property CardEffectList
    pub card_effect_list: CardEffectList,
    /// C#: 1631 auto-property KeepLife
    pub keep_life: Cell<bool>,
    /// C#: 2285 auto-property KeepLifeCount
    pub keep_life_count: Cell<i32>,
}

impl std::ops::Deref for LivingData {
    type Target = PhysicsData;
    fn deref(&self) -> &PhysicsData {
        &self.phys
    }
}

impl LivingData {
    /// C#: Living.cs:622 `Living(int id, BaseGame game, int team, string name, string modelId, int maxBlood, int immunity, int direction)`.
    /// `me` is the Weak of the concrete object being built (Rc::new_cyclic). SetupPetEffect() is inlined
    /// (it only resets PetEffectInfo fields to their defaults).
    pub fn new(me: Weak<dyn LivingObj>, id: i32, game: &Rc<BaseGame>, team: i32, name: &str, model_id: &str, max_blood: i32, immunity: i32, direction: i32) -> Self {
        todo!("C#: Living.cs:622 (field initialisation; build EffectList/PetEffectList/CardEffectList with `me`)")
    }
    /// C#: Living.cs:60 static MOVE_SPEED
    pub const MOVE_SPEED: i32 = 2;
    /// C#: Living.cs:62 static GHOST_MOVE_SPEED
    pub const GHOST_MOVE_SPEED: i32 = 8;
    /// C#: Living.cs:178 property `isPet`
    pub fn is_pet(&self) -> bool { self.is_pet.get() }
    pub fn set_is_pet(&self, value: bool) { self.is_pet.set(value) }
    /// C#: Living.cs:190 property `ActionStr`
    pub fn action_str(&self) -> String { self.action.borrow().clone() }
    pub fn set_action_str(&self, value: &str) { *self.action.borrow_mut() = value.to_string() }
    /// C#: Living.cs:202 property `AutoBoot`
    pub fn auto_boot(&self) -> bool { self.auto_boot.get() }
    pub fn set_auto_boot(&self, value: bool) { self.auto_boot.set(value) }
    /// C#: Living.cs:214 property `BlockTurn`
    pub fn block_turn(&self) -> bool { self.block_turn.get() }
    pub fn set_block_turn(&self, value: bool) { self.block_turn.set(value) }
    /// C#: Living.cs:226 property `Blood`
    pub fn blood(&self) -> i32 { self.blood.get() }
    pub fn set_blood(&self, value: i32) { self.blood.set(value) }
    /// C#: Living.cs:238 property `Config`
    pub fn config(&self) -> Rc<LivingConfig> { self.config.borrow().clone() }
    pub fn set_config(&self, value: Rc<LivingConfig>) { *self.config.borrow_mut() = value }
    /// C#: Living.cs:250 property `Degree`
    pub fn degree(&self) -> i32 { self.degree.get() }
    pub fn set_degree(&self, value: i32) { self.degree.set(value) }
    /// C#: Living.cs:297 property `EffectList`
    pub fn effect_list(&self) -> &EffectList { &self.effect_list }
    /// C#: Living.cs:299 property `FallCount`
    pub fn fall_count(&self) -> i32 { self.fall_count.get() }
    pub fn set_fall_count(&self, value: i32) { self.fall_count.set(value) }
    /// C#: Living.cs:311 property `FightBuffers`
    pub fn fight_buffers(&self) -> Rc<FightBufferInfo> { self.fight_buffer_info.borrow().clone() }
    pub fn set_fight_buffers(&self, value: Rc<FightBufferInfo>) { *self.fight_buffer_info.borrow_mut() = value }
    /// C#: Living.cs:323 property `FindCount`
    pub fn find_count(&self) -> i32 { self.find_count.get() }
    pub fn set_find_count(&self, value: i32) { self.find_count.set(value) }
    /// C#: Living.cs:335 property `FireX`
    pub fn fire_x(&self) -> i32 { self.fire_x.get() }
    pub fn set_fire_x(&self, value: i32) { self.fire_x.set(value) }
    /// C#: Living.cs:337 property `FireY`
    pub fn fire_y(&self) -> i32 { self.fire_y.get() }
    pub fn set_fire_y(&self, value: i32) { self.fire_y.set(value) }
    /// C#: Living.cs:339 property `Game`
    pub fn game(&self) -> Rc<BaseGame> { self.game.upgrade().expect("null: m_game") }
    /// C#: Living.cs:341 property `IsAttacking`
    pub fn is_attacking(&self) -> bool { self.is_attacking.get() }
    /// C#: Living.cs:400 property `IsSay`
    pub fn is_say(&self) -> bool { self.is_say.get() }
    pub fn set_is_say(&self, value: bool) { self.is_say.set(value) }
    /// C#: Living.cs:402 property `MaxBlood`
    pub fn max_blood(&self) -> i32 { self.max_blood.get() }
    pub fn set_max_blood(&self, value: i32) { self.max_blood.set(value) }
    /// C#: Living.cs:414 property `ModelId`
    pub fn model_id(&self) -> String { self.model_id.borrow().clone() }
    /// C#: Living.cs:416 property `Name`
    pub fn name(&self) -> String { self.name.borrow().clone() }
    /// C#: Living.cs:418 property `PetEffects`
    pub fn pet_effects(&self) -> Rc<PetEffectInfo> { self.pet_effects.borrow().clone() }
    pub fn set_pet_effects(&self, value: Rc<PetEffectInfo>) { *self.pet_effects.borrow_mut() = value }
    /// C#: Living.cs:430 property `PictureTurn`
    pub fn picture_turn(&self) -> i32 { self.picture_turn.get() }
    pub fn set_picture_turn(&self, value: i32) { self.picture_turn.set(value) }
    /// C#: Living.cs:461 property `SpecialSkillDelay`
    pub fn special_skill_delay(&self) -> i32 { self.special_skill_delay.get() }
    pub fn set_special_skill_delay(&self, value: i32) { self.special_skill_delay.set(value) }
    /// C#: Living.cs:492 property `SyncAtTime`
    pub fn sync_at_time(&self) -> bool { self.sync_at_time.get() }
    pub fn set_sync_at_time(&self, value: bool) { self.sync_at_time.set(value) }
    /// C#: Living.cs:504 property `Team`
    pub fn team(&self) -> i32 { self.team.get() }
    /// C#: Living.cs:506 property `Type`
    pub fn type_(&self) -> ELivingType { self.type_.get() }
    pub fn set_type_(&self, value: ELivingType) { self.type_.set(value) }
    /// C#: Living.cs:518 property `VaneOpen`
    pub fn vane_open(&self) -> bool { self.vane_open.get() }
    pub fn set_vane_open(&self, value: bool) { self.vane_open.set(value) }
    /// C#: Living.cs:559 property `PetEffectList`
    pub fn pet_effect_list(&self) -> &PetEffectList { &self.pet_effect_list }
    // C#: Living.cs:561 property NpcInfo: PVE only, not ported
    /// C#: Living.cs:563 property `CardEffectList`
    pub fn card_effect_list(&self) -> &CardEffectList { &self.card_effect_list }
    /// C#: Living.cs:610 property `IsAddQuipTurn`
    pub fn is_add_quip_turn(&self) -> bool { self.isequipturn.get() }
    pub fn set_is_add_quip_turn(&self, value: bool) { self.isequipturn.set(value) }
    /// C#: Living.cs:1631 property `KeepLife`
    pub fn keep_life(&self) -> bool { self.keep_life.get() }
    pub fn set_keep_life(&self, value: bool) { self.keep_life.set(value) }
    /// C#: Living.cs:2285 property `KeepLifeCount`
    pub fn keep_life_count(&self) -> i32 { self.keep_life_count.get() }
    pub fn set_keep_life_count(&self, value: i32) { self.keep_life_count.set(value) }
}

/// `Living`'s virtual and non-virtual methods. Required methods = C# `virtual` declared in Living;
/// provided methods = non-virtual members (never override them). Base bodies: `living::base_*`.
pub trait LivingObj: PhysObj {
    fn living(&self) -> &LivingData;
    /// `this` as `Living`.
    fn me_living(&self) -> Rc<dyn LivingObj>;

    /// C#: Living.cs:667 (virtual)
    fn add_blood(&self, value: i32) -> i32;
    /// C#: Living.cs:672 (virtual)
    fn add_blood_type(&self, value: i32, type_: i32) -> i32;
    /// C#: Living.cs:860 (virtual)
    fn die_delay(&self, delay: i32);
    /// C#: Living.cs:865 (virtual)
    fn die_delay_send(&self, delay: i32, send_to_client: bool);
    /// C#: Living.cs:873 (virtual)
    fn die_send(&self, send_client: bool);
    /// C#: Living.cs:1163 (virtual)
    fn on_heal(&self, blood: i32);
    /// C#: Living.cs:1169 (virtual)
    fn on_die(&self);
    /// C#: Living.cs:1283 (virtual)
    fn on_after_killing_living(&self, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32);
    /// C#: Living.cs:1307 (virtual)
    fn on_after_taked_bomb(&self);
    /// C#: Living.cs:1310 (virtual)
    fn on_before_taked_bomb(&self);
    /// C#: Living.cs:1322 (virtual)
    fn on_after_taked_frozen(&self);
    /// C#: Living.cs:1326 (virtual)
    fn on_after_take_damage(&self, source: &Rc<dyn LivingObj>);
    /// C#: Living.cs:1470 (virtual)
    fn pick_phy(&self, phy: &Rc<dyn PhysicalObject>);
    /// C#: Living.cs:1524 (virtual)
    fn pick_box(&self, box_: &Rc<GameBox>);
    /// C#: Living.cs:1588 (virtual)
    fn prepare_self_turn(&self);
    /// C#: Living.cs:1610 (virtual)
    fn reduced_blood(&self, value: i32) -> i32;
    /// C#: Living.cs:1633 (virtual)
    fn reset(&self);
    /// C#: Living.cs:1872 (virtual)
    fn pet_take_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool;
    /// C#: Living.cs:1895 (virtual)
    fn pet_share_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool;
    /// C#: Living.cs:1921 (virtual)
    fn speed_mult_x(&self, value: i32);
    /// C#: Living.cs:1954 (virtual)
    fn on_die_by_bomb(&self);
    /// C#: Living.cs:1959 (virtual)
    fn start_attacking(&self);
    /// C#: Living.cs:1973 (virtual)
    fn start_moving_delay(&self, delay: i32, speed: i32);
    /// C#: Living.cs:2006 (virtual)
    fn stop_attacking(&self);
    /// C#: Living.cs:2015 (virtual)
    fn before_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32);
    /// C#: Living.cs:2117 (virtual)
    fn take_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool;
    /// C#: Living.cs:2189 (virtual)
    fn share_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool;
    /// C#: Living.cs:2268 (virtual)
    fn remove_blood(&self, value: i32) -> i32;
    /// C#: Living.cs:2293 (virtual)
    fn on_die_new_method(&self);

    /// C#: Living.cs:262 property `Direction` (get)
    fn direction(&self) -> i32 {
        todo!("C#: Living.cs:262")
    }
    /// C#: Living.cs:262 property `Direction` (set)
    fn set_direction(&self, value: i32) {
        todo!("C#: Living.cs:262")
    }
    /// C#: Living.cs:282 property `DoAction` (get)
    fn do_action(&self) -> i32 {
        todo!("C#: Living.cs:282")
    }
    /// C#: Living.cs:282 property `DoAction` (set)
    fn set_do_action(&self, value: i32) {
        todo!("C#: Living.cs:282")
    }
    /// C#: Living.cs:343 property `IsFrost` (get)
    fn is_frost(&self) -> bool {
        todo!("C#: Living.cs:343")
    }
    /// C#: Living.cs:343 property `IsFrost` (set)
    fn set_is_frost(&self, value: bool) {
        todo!("C#: Living.cs:343")
    }
    /// C#: Living.cs:362 property `IsHide` (get)
    fn is_hide(&self) -> bool {
        todo!("C#: Living.cs:362")
    }
    /// C#: Living.cs:362 property `IsHide` (set)
    fn set_is_hide(&self, value: bool) {
        todo!("C#: Living.cs:362")
    }
    /// C#: Living.cs:381 property `IsNoHole` (get)
    fn is_no_hole(&self) -> bool {
        todo!("C#: Living.cs:381")
    }
    /// C#: Living.cs:381 property `IsNoHole` (set)
    fn set_is_no_hole(&self, value: bool) {
        todo!("C#: Living.cs:381")
    }
    /// C#: Living.cs:442 property `SetSeal2` (get)
    fn set_seal2(&self) -> bool {
        todo!("C#: Living.cs:442")
    }
    /// C#: Living.cs:442 property `SetSeal2` (set)
    fn set_set_seal2(&self, value: bool) {
        todo!("C#: Living.cs:442")
    }
    /// C#: Living.cs:473 property `State` (get)
    fn state(&self) -> i32 {
        todo!("C#: Living.cs:473")
    }
    /// C#: Living.cs:473 property `State` (set)
    fn set_state(&self, value: i32) {
        todo!("C#: Living.cs:473")
    }
    /// C#: Living.cs:530 property `STEP_X` (get)
    fn step_x(&self) -> i32 {
        todo!("C#: Living.cs:530")
    }
    /// C#: Living.cs:542 property `STEP_Y` (get)
    fn step_y(&self) -> i32 {
        todo!("C#: Living.cs:542")
    }
    /// C#: Living.cs:554
    fn show_imprisonment(&self, state: bool) {
        todo!("C#: Living.cs:554")
    }
    /// C#: Living.cs:567 (protected)
    fn on_begin_use_prop(&self) {
        todo!("C#: Living.cs:567")
    }
    /// C#: Living.cs:599
    fn on_before_make_damage(&self, target: &Rc<dyn LivingObj>) {
        todo!("C#: Living.cs:599")
    }
    /// C#: Living.cs:604
    fn on_after_make_damage(&self, target: &Rc<dyn LivingObj>) {
        todo!("C#: Living.cs:604")
    }
    /// C#: Living.cs:690
    fn add_blood_delay(&self, value: i32, type_: i32, delay: i32) {
        todo!("C#: Living.cs:690")
    }
    /// C#: Living.cs:694
    fn add_effect(&self, effect: &Rc<dyn Effect>, delay: i32) {
        todo!("C#: Living.cs:694")
    }
    /// C#: Living.cs:699
    fn add_pet_effect(&self, effect: &Rc<dyn PetEffect>, delay: i32) {
        todo!("C#: Living.cs:699")
    }
    /// C#: Living.cs:704
    fn send_after_shooted_frozen(&self, delay: i32) {
        todo!("C#: Living.cs:704")
    }
    /// C#: Living.cs:709
    fn send_after_shooted_action(&self, delay: i32) {
        todo!("C#: Living.cs:709")
    }
    /// C#: Living.cs:714
    fn add_remove_energy(&self, value: i32) {
        todo!("C#: Living.cs:714")
    }
    /// C#: Living.cs:722
    fn make_critical_damage(&self, target: &Rc<dyn LivingObj>, base_damage: i32) -> i32 {
        todo!("C#: Living.cs:722")
    }
    /// C#: Living.cs:773
    fn bolt_move(&self, x: i32, y: i32, delay: i32) {
        todo!("C#: Living.cs:773")
    }
    /// C#: Living.cs:778
    fn bound_distance(&self, p: Point) -> f64 {
        todo!("C#: Living.cs:778")
    }
    /// C#: Living.cs:797
    fn call_fuction(&self, func: LivingCallBack, delay: i32) {
        todo!("C#: Living.cs:797")
    }
    /// C#: Living.cs:804
    fn call_fuction_target(&self, func: LivingCallBackHandle, target: &Rc<dyn LivingObj>, delay: i32) {
        todo!("C#: Living.cs:804")
    }
    /// C#: Living.cs:835
    fn change_direction(&self, obj: &Rc<dyn LivingObj>, delay: i32) {
        todo!("C#: Living.cs:835")
    }
    /// C#: Living.cs:848
    fn change_direction_to(&self, direction: i32, delay: i32) {
        todo!("C#: Living.cs:848")
    }
    /// C#: Living.cs:921
    fn distance_point(&self, p: Point) -> f64 {
        todo!("C#: Living.cs:921")
    }
    /// C#: Living.cs:938
    fn fall_from(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32) -> bool {
        todo!("C#: Living.cs:938")
    }
    /// C#: Living.cs:943
    fn fall_from_cb(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32, callback: LivingCallBack) -> bool {
        todo!("C#: Living.cs:943")
    }
    /// C#: Living.cs:958
    fn fall_from_to(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32, callback: LivingCallBack) -> bool {
        todo!("C#: Living.cs:958")
    }
    /// C#: Living.cs:964
    fn find_direction(&self, obj: &Rc<dyn LivingObj>) -> i32 {
        todo!("C#: Living.cs:964")
    }
    /// C#: Living.cs:985
    fn get_direct_demage_rect(&self) -> Rectangle {
        todo!("C#: Living.cs:985")
    }
    /// C#: Living.cs:990
    fn get_direct_boud_rect(&self) -> Vec<Rectangle> {
        todo!("C#: Living.cs:990")
    }
    /// C#: Living.cs:998
    fn get_hert_addition(&self, item: &Rc<ItemInfo>) -> f64 {
        todo!("C#: Living.cs:998")
    }
    /// C#: Living.cs:1009
    fn get_seal_state(&self) -> bool {
        todo!("C#: Living.cs:1009")
    }
    /// C#: Living.cs:1014
    fn get_seal_state_pet(&self) -> bool {
        todo!("C#: Living.cs:1014")
    }
    /// C#: Living.cs:1019
    fn get_shoot_force_and_angle(&self, x: &mut i32, y: &mut i32, bomb_id: i32, min_time: i32, max_time: i32, bomb_count: i32, time: f32, force: &mut i32, angle: &mut i32) {
        todo!("C#: Living.cs:1019")
    }
    /// C#: Living.cs:1062
    fn get_shoot_point(&self) -> Point {
        todo!("C#: Living.cs:1062")
    }
    /// C#: Living.cs:1067
    fn icon_picture(&self, type_: EMirariType, result: bool) -> bool {
        todo!("C#: Living.cs:1067")
    }
    /// C#: Living.cs:1073
    fn is_friendly(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Living.cs:1073")
    }
    /// C#: Living.cs:1103 (protected)
    fn make_damage(&self, target: &Rc<dyn LivingObj>) -> i32 {
        todo!("C#: Living.cs:1103")
    }
    /// C#: Living.cs:1133
    fn make_damage_them(&self, target: &Rc<dyn LivingObj>, them: bool) -> i32 {
        todo!("C#: Living.cs:1133")
    }
    /// C#: Living.cs:1275
    fn no_fly(&self, value: bool) {
        todo!("C#: Living.cs:1275")
    }
    /// C#: Living.cs:1314
    fn on_after_taked_damage(&self, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: Living.cs:1314")
    }
    /// C#: Living.cs:1330 (protected)
    fn on_before_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Living.cs:1330")
    }
    /// C#: Living.cs:1338 (protected)
    fn on_begin_new_turn(&self) {
        todo!("C#: Living.cs:1338")
    }
    /// C#: Living.cs:1346 (protected)
    fn on_begin_self_turn(&self) {
        todo!("C#: Living.cs:1346")
    }
    /// C#: Living.cs:1354 (protected)
    fn on_died(&self) {
        todo!("C#: Living.cs:1354")
    }
    /// C#: Living.cs:1370
    fn on_small_map(&self, state: bool) {
        todo!("C#: Living.cs:1370")
    }
    /// C#: Living.cs:1378 (protected)
    fn on_start_attacked(&self) {
        todo!("C#: Living.cs:1378")
    }
    /// C#: Living.cs:1386 (protected)
    fn on_start_attacking(&self) {
        todo!("C#: Living.cs:1386")
    }
    /// C#: Living.cs:1394 (protected)
    fn on_stop_attacking(&self) {
        todo!("C#: Living.cs:1394")
    }
    /// C#: Living.cs:1402
    fn on_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Living.cs:1402")
    }
    /// C#: Living.cs:1560
    fn play_movie(&self, action: &str, delay: i32, movie_time: i32) {
        todo!("C#: Living.cs:1560")
    }
    /// C#: Living.cs:1565
    fn play_movie_cb(&self, action: &str, delay: i32, movie_time: i32, call: LivingCallBack) {
        todo!("C#: Living.cs:1565")
    }
    /// C#: Living.cs:1595
    fn prepare_attack_gem_lilit(&self) {
        todo!("C#: Living.cs:1595")
    }
    /// C#: Living.cs:1602
    fn prepare_defend_gem_lilit(&self) {
        todo!("C#: Living.cs:1602")
    }
    /// C#: Living.cs:1650
    fn say(&self, msg: &str, type_: i32, delay: i32) {
        todo!("C#: Living.cs:1650")
    }
    /// C#: Living.cs:1655
    fn say_finish(&self, msg: &str, type_: i32, delay: i32, finish_time: i32) {
        todo!("C#: Living.cs:1655")
    }
    /// C#: Living.cs:1660
    fn seal_player(&self, player: &Rc<Player>, type_: i32, delay: i32) {
        todo!("C#: Living.cs:1660")
    }
    /// C#: Living.cs:1665
    fn seal(&self, target: &Rc<dyn LivingObj>, type_: i32, delay: i32) {
        todo!("C#: Living.cs:1665")
    }
    /// C#: Living.cs:1670
    fn set_hidden(&self, state: bool) {
        todo!("C#: Living.cs:1670")
    }
    /// C#: Living.cs:1678
    fn set_ice_fronze(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Living.cs:1678")
    }
    /// C#: Living.cs:1684
    fn set_indian(&self, state: bool) {
        todo!("C#: Living.cs:1684")
    }
    /// C#: Living.cs:1692
    fn set_niutou(&self, state: bool) {
        todo!("C#: Living.cs:1692")
    }
    /// C#: Living.cs:1700
    fn set_offset_y(&self, p: i32) {
        todo!("C#: Living.cs:1700")
    }
    /// C#: Living.cs:1705
    fn re_set_rect_with_dir(&self) {
        todo!("C#: Living.cs:1705")
    }
    /// C#: Living.cs:1712
    fn set_relate_demagem_rect(&self, x: i32, y: i32, width: i32, height: i32) {
        todo!("C#: Living.cs:1712")
    }
    /// C#: Living.cs:1720
    fn set_seal(&self, state: bool) {
        todo!("C#: Living.cs:1720")
    }
    /// C#: Living.cs:1732
    fn setup_pet_effect(&self) {
        todo!("C#: Living.cs:1732")
    }
    /// C#: Living.cs:1743
    fn set_visible(&self, state: bool) {
        todo!("C#: Living.cs:1743")
    }
    /// C#: Living.cs:1748
    fn set_system_state(&self, state: bool) {
        todo!("C#: Living.cs:1748")
    }
    /// C#: Living.cs:1761
    fn shoot_imp(&self, bomb_id: i32, x: i32, y: i32, force: i32, angle: i32, bomb_count: i32, shoot_count: i32) -> bool {
        todo!("C#: Living.cs:1761")
    }
    /// C#: Living.cs:1910
    fn shoot_point(&self, x: i32, y: i32, bomb_id: i32, min_time: i32, max_time: i32, bomb_count: i32, time: f32, delay: i32) -> bool {
        todo!("C#: Living.cs:1910")
    }
    /// C#: Living.cs:1915
    fn shoot_point_cb(&self, x: i32, y: i32, bomb_id: i32, min_time: i32, max_time: i32, bomb_count: i32, time: f32, delay: i32, call_back: LivingCallBack) -> bool {
        todo!("C#: Living.cs:1915")
    }
    /// C#: Living.cs:1929
    fn speed_mult_x_type(&self, value: i32, _tpye: &str) {
        todo!("C#: Living.cs:1929")
    }
    /// C#: Living.cs:1937
    fn speed_mult_y(&self, value: i32) {
        todo!("C#: Living.cs:1937")
    }
    /// C#: Living.cs:1945
    fn off_seal(&self, target: &Rc<dyn LivingObj>, delay: i32) {
        todo!("C#: Living.cs:1945")
    }
    /// C#: Living.cs:1950
    fn start_attacked(&self) {
        todo!("C#: Living.cs:1950")
    }
    /// C#: Living.cs:2020 (private)
    fn load_kill_suit(&self, userid: i32) -> i32 {
        todo!("C#: Living.cs:2020")
    }
    /// C#: Living.cs:2212
    fn on_make_damage(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Living.cs:2212")
    }
    /// C#: Living.cs:2220
    fn on_make_damage_ref(&self, source: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Living.cs:2220")
    }
    /// C#: Living.cs:2226
    fn change_damage(&self, value: f64) {
        todo!("C#: Living.cs:2226")
    }
    /// C#: Living.cs:2260
    fn on_taked_pet_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Living.cs:2260")
    }
    /// C#: Living.cs:2275
    fn on_prop_use_item(&self) {
        todo!("C#: Living.cs:2275")
    }
    /// C#: Living.cs:2280
    fn make_damage1(&self, living0: &Rc<dyn LivingObj>) -> i32 {
        todo!("C#: Living.cs:2280")
    }
}

/// C#: Living.cs:667 (virtual) -- base body
pub fn base_add_blood<T: LivingObj + ?Sized>(this: &T, value: i32) -> i32 {
    todo!("C#: Living.cs:667")
}
/// C#: Living.cs:672 (virtual) -- base body
pub fn base_add_blood_type<T: LivingObj + ?Sized>(this: &T, value: i32, type_: i32) -> i32 {
    todo!("C#: Living.cs:672")
}
/// C#: Living.cs:812 (override) -- base body
pub fn base_collided_by_object<T: LivingObj + ?Sized>(this: &T, phy: &Rc<dyn PhysObj>) {
    todo!("C#: Living.cs:812")
}
/// C#: Living.cs:820
pub fn comput_dx(v: f64, m: f32, af: f32, f: f32, dt: f32) -> f64 {
    todo!("C#: Living.cs:820")
}
/// C#: Living.cs:825
pub fn compute_vx(dx: f64, m: f32, af: f32, f: f32, t: f32) -> f64 {
    todo!("C#: Living.cs:825")
}
/// C#: Living.cs:830
pub fn compute_vy(dx: f64, m: f32, af: f32, f: f32, t: f32) -> f64 {
    todo!("C#: Living.cs:830")
}
/// C#: Living.cs:860 (virtual) -- base body
pub fn base_die_delay<T: LivingObj + ?Sized>(this: &T, delay: i32) {
    todo!("C#: Living.cs:860")
}
/// C#: Living.cs:865 (virtual) -- base body
pub fn base_die_delay_send<T: LivingObj + ?Sized>(this: &T, delay: i32, send_to_client: bool) {
    todo!("C#: Living.cs:865")
}
/// C#: Living.cs:873 (virtual) -- base body
pub fn base_die_send<T: LivingObj + ?Sized>(this: &T, send_client: bool) {
    todo!("C#: Living.cs:873")
}
/// C#: Living.cs:897 (override) -- base body
pub fn base_die<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:897")
}
/// C#: Living.cs:1163 (virtual) -- base body
pub fn base_on_heal<T: LivingObj + ?Sized>(this: &T, blood: i32) {
    todo!("C#: Living.cs:1163")
}
/// C#: Living.cs:1169 (virtual) -- base body
pub fn base_on_die<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1169")
}
/// C#: Living.cs:1283 (virtual) -- base body
pub fn base_on_after_killing_living<T: LivingObj + ?Sized>(this: &T, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
    todo!("C#: Living.cs:1283")
}
/// C#: Living.cs:1307 (virtual) -- base body
pub fn base_on_after_taked_bomb<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1307")
}
/// C#: Living.cs:1310 (virtual) -- base body
pub fn base_on_before_taked_bomb<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1310")
}
/// C#: Living.cs:1322 (virtual) -- base body
pub fn base_on_after_taked_frozen<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1322")
}
/// C#: Living.cs:1326 (virtual) -- base body
pub fn base_on_after_take_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>) {
    todo!("C#: Living.cs:1326")
}
/// C#: Living.cs:1470 (virtual) -- base body
pub fn base_pick_phy<T: LivingObj + ?Sized>(this: &T, phy: &Rc<dyn PhysicalObject>) {
    todo!("C#: Living.cs:1470")
}
/// C#: Living.cs:1524 (virtual) -- base body
pub fn base_pick_box<T: LivingObj + ?Sized>(this: &T, box_: &Rc<GameBox>) {
    todo!("C#: Living.cs:1524")
}
/// C#: Living.cs:1570 (override) -- base body
pub fn base_prepare_new_turn<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1570")
}
/// C#: Living.cs:1588 (virtual) -- base body
pub fn base_prepare_self_turn<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1588")
}
/// C#: Living.cs:1610 (virtual) -- base body
pub fn base_reduced_blood<T: LivingObj + ?Sized>(this: &T, value: i32) -> i32 {
    todo!("C#: Living.cs:1610")
}
/// C#: Living.cs:1633 (virtual) -- base body
pub fn base_reset<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1633")
}
/// C#: Living.cs:1872 (virtual) -- base body
pub fn base_pet_take_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
    todo!("C#: Living.cs:1872")
}
/// C#: Living.cs:1895 (virtual) -- base body
pub fn base_pet_share_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
    todo!("C#: Living.cs:1895")
}
/// C#: Living.cs:1921 (virtual) -- base body
pub fn base_speed_mult_x<T: LivingObj + ?Sized>(this: &T, value: i32) {
    todo!("C#: Living.cs:1921")
}
/// C#: Living.cs:1954 (virtual) -- base body
pub fn base_on_die_by_bomb<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1954")
}
/// C#: Living.cs:1959 (virtual) -- base body
pub fn base_start_attacking<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1959")
}
/// C#: Living.cs:1968 (override) -- base body
pub fn base_start_moving<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:1968")
}
/// C#: Living.cs:1973 (virtual) -- base body
pub fn base_start_moving_delay<T: LivingObj + ?Sized>(this: &T, delay: i32, speed: i32) {
    todo!("C#: Living.cs:1973")
}
/// C#: Living.cs:2006 (virtual) -- base body
pub fn base_stop_attacking<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:2006")
}
/// C#: Living.cs:2015 (virtual) -- base body
pub fn base_before_taked_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
    todo!("C#: Living.cs:2015")
}
/// C#: Living.cs:2117 (virtual) -- base body
pub fn base_take_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
    todo!("C#: Living.cs:2117")
}
/// C#: Living.cs:2189 (virtual) -- base body
pub fn base_share_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
    todo!("C#: Living.cs:2189")
}
/// C#: Living.cs:2268 (virtual) -- base body
pub fn base_remove_blood<T: LivingObj + ?Sized>(this: &T, value: i32) -> i32 {
    todo!("C#: Living.cs:2268")
}
/// C#: Living.cs:2293 (virtual) -- base body
pub fn base_on_die_new_method<T: LivingObj + ?Sized>(this: &T) {
    todo!("C#: Living.cs:2293")
}

// Not ported (PVE only: NPC/boss AI movement and melee):
//   Beat (C#: Living.cs:739)
//   Beat (C#: Living.cs:744)
//   BeatDirect (C#: Living.cs:768)
//   FlyTo (C#: Living.cs:973)
//   FlyTo (C#: Living.cs:978)
//   JumpTo (C#: Living.cs:1082)
//   JumpTo (C#: Living.cs:1087)
//   JumpTo (C#: Living.cs:1092)
//   MoveTo (C#: Living.cs:1173)
//   MoveTo (C#: Living.cs:1178)
//   MoveTo (C#: Living.cs:1183)
//   MoveTo (C#: Living.cs:1188)
//   MoveTo (C#: Living.cs:1193)
//   MoveTo (C#: Living.cs:1198)
//   MoveTo (C#: Living.cs:1203)
//   MoveTo (C#: Living.cs:1208)
//   MoveTo (C#: Living.cs:1213)
//   GetPointOfBall (C#: Living.cs:1410)
//   PickBall (C#: Living.cs:1454)
//   PlayerBeat (C#: Living.cs:1547)
//   RangeAttacking (C#: Living.cs:2235)
//   RangeAttacking (C#: Living.cs:2240)
//   RangeAttacking (C#: Living.cs:2245)
//   RangeAttacking (C#: Living.cs:2250)
