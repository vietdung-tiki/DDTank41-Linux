//! C#: Game.Logic/Living.cs (class Living : Physics) -- skeleton (phase 2); see DESIGN.md.

use crate::prelude::*;
use crate::actions::call_function_action::CallFunctionAction;
use crate::actions::fight_achievement_action::FightAchievementAction;
use crate::actions::living_add_blood_action::LivingAddBloodAction;
use crate::actions::living_after_shooted_action::LivingAfterShootedAction;
use crate::actions::living_after_shooted_frozen::LivingAfterShootedFrozen;
use crate::actions::living_beat_action::LivingBeatAction;
use crate::actions::living_beat_direct_action::LivingBeatDirectAction;
use crate::actions::living_bolt_move_action::LivingBoltMoveAction;
use crate::actions::living_call_function_action::LivingCallFunctionAction;
use crate::actions::living_change_direction_action::LivingChangeDirectionAction;
use crate::actions::living_delay_effect_action::LivingDelayEffectAction;
use crate::actions::living_delay_pet_effect_action::LivingDelayPetEffectAction;
use crate::actions::living_die_action::LivingDieAction;
use crate::actions::living_die_by_bomb_action::LivingDieByBombAction;
use crate::actions::living_falling_action::LivingFallingAction;
use crate::actions::living_fly_to_action::LivingFlyToAction;
use crate::actions::living_jump_action::LivingJumpAction;
use crate::actions::living_move_to_action::LivingMoveToAction;
use crate::actions::living_off_seal_action::LivingOffSealAction;
use crate::actions::living_playe_movie_action::LivingPlayeMovieAction;
use crate::actions::living_range_attacking_action::LivingRangeAttackingAction;
use crate::actions::living_say_action::LivingSayAction;
use crate::actions::living_seal_action::LivingSealAction;
use crate::actions::living_shoot_action::LivingShootAction;
use crate::effects::hide_effect::HideEffect;
use crate::effects::ice_fronze_effect::IceFronzeEffect;
use crate::effects::no_hole_effect::NoHoleEffect;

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
    /// C#: 176 m_npcInfo. Never assigned in C#: SimpleNpc/SimpleBoss hide `NpcInfo` with their own
    /// `npcInfo_0` (`new`), so through a `Living` reference it is always null (None).
    pub npc_info: Cell<Option<&'static NpcInfo>>,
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
        // C#: SetupPetEffect() replaces m_petEffects with a fresh PetEffectInfo whose listed fields
        // are set to their defaults (0 / false): PetEffectInfo::default() is the same object.
        let pet_effects = PetEffectInfo::default();
        pet_effects.pet_delay.set(0);
        pet_effects.pet_base_att.set(0);
        pet_effects.crit_active.set(false);
        pet_effects.active_pet_hit.set(false);
        pet_effects.current_use_skill.set(0);
        pet_effects.active_guard.set(false);
        LivingData {
            // C#: base(id)
            phys: PhysicsData::new(id),
            add_armor: Cell::new(false),
            agility: Cell::new(10.0),
            attack: Cell::new(10.0),
            base_damage: Cell::new(10.0),
            base_guard: Cell::new(10.0),
            block_turn: Cell::new(false),
            control_ball: Cell::new(false),
            reduce_crit_fisrt_gem: Cell::new(0),
            reduce_crit_second_gem: Cell::new(0),
            count_boom: Cell::new(0),
            total_critical: Cell::new(0),
            total_shot_turn: Cell::new(0),
            // C#: float fields not set in the ctor stay 0f
            current_damage_plus: Cell::new(0.0),
            current_is_hit_target: Cell::new(false),
            current_shoot_minus: Cell::new(0.0),
            defence: Cell::new(10.0),
            effects_count: Cell::new(0),
            effect_trigger: Cell::new(false),
            experience: Cell::new(10),
            flying_partical: Cell::new(0),
            grade: Cell::new(1),
            ignore_armor: Cell::new(false),
            last_life_time_shoot: Cell::new(0),
            lucky: Cell::new(10.0),
            action: RefCell::new(String::new()),
            auto_boot: Cell::new(false),
            // C#: m_blood is not set by the ctor (0 until Reset)
            blood: Cell::new(0),
            config: RefCell::new(Rc::new(LivingConfig::default())),
            demage_rect: Cell::new(Rectangle::default()),
            direction: Cell::new(direction),
            added_value_effect: Cell::new(0),
            do_action: Cell::new(-1),
            effect_list: EffectList::new(me.clone(), immunity),
            fall_count: Cell::new(0),
            fight_buffer_info: RefCell::new(Rc::new(FightBufferInfo::default())),
            find_count: Cell::new(0),
            game: Rc::downgrade(game),
            is_attacking: Cell::new(false),
            is_frost: Cell::new(false),
            is_hide: Cell::new(false),
            is_no_hole: Cell::new(false),
            is_seal: Cell::new(false),
            is_seal_pet: Cell::new(false),
            max_blood: Cell::new(max_blood),
            model_id: RefCell::new(model_id.to_string()),
            name: RefCell::new(name.to_string()),
            degree: Cell::new(0),
            pet_effects: RefCell::new(Rc::new(pet_effects)),
            picture_turn: Cell::new(0),
            special_skill_delay: Cell::new(0),
            state: Cell::new(0),
            sync_at_time: Cell::new(true),
            last_shots: RefCell::new(NetDict::new()),
            team: Cell::new(team),
            type_: Cell::new(ELivingType::Living),
            vane_open: Cell::new(false),
            mau: Cell::new(0),
            max_beat_dis: Cell::new(100),
            no_hole_turn: Cell::new(false),
            pet_effect_trigger: Cell::new(false),
            // C#: rand = Det.NewRandom() (no draw)
            score_arr: RefCell::new(Vec::new()),
            shoot_movie_delay: Cell::new(0),
            total_dame_living: Cell::new(0),
            total_hit_target_count: Cell::new(0),
            total_hurt: Cell::new(0),
            total_kill: Cell::new(0),
            total_shoot_count: Cell::new(0),
            turn_num: Cell::new(0),
            total_cure: Cell::new(0),
            pet_effect_list: PetEffectList::new(me.clone(), immunity),
            is_pet: Cell::new(false),
            attack_gem_limit: Cell::new(0),
            defend_gem_limit: Cell::new(0),
            prop1: Cell::new(0),
            prop2: Cell::new(0),
            npc_info: Cell::new(None),
            begin_use_prop: Event::default(),
            before_make_damage: Event::default(),
            after_make_damage: Event::default(),
            before_take_damage: Event::default(),
            begin_attacked: Event::default(),
            begin_attacking: Event::default(),
            begin_next_turn: Event::default(),
            begin_self_turn: Event::default(),
            died: Event::default(),
            end_attacking: Event::default(),
            take_player_damage: Event::default(),
            take_pet_damage: Event::default(),
            isequipturn: Cell::new(false),
            prop_use_item: Event::default(),
            on_make_damage_event: Event::default(),
            after_killed_by_living: Event::default(),
            after_killing_living: Event::default(),
            fire_x: Cell::new(0),
            fire_y: Cell::new(0),
            is_say: Cell::new(false),
            card_effect_list: CardEffectList::new(me, immunity),
            keep_life: Cell::new(false),
            keep_life_count: Cell::new(0),
        }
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
    /// C#: Living.cs:561 property `NpcInfo` (`Living`'s, always None; SimpleNpc/SimpleBoss hide it)
    pub fn npc_info(&self) -> Option<&'static NpcInfo> { self.npc_info.get() }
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
    /// C#: Living.cs:1454 (virtual)
    fn pick_ball(&self, ball: &Rc<Ball>);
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
        self.living().direction.get()
    }
    /// C#: Living.cs:262 property `Direction` (set)
    fn set_direction(&self, value: i32) {
        let l = self.living();
        if l.direction.get() != value {
            l.direction.set(value);
            self.re_set_rect_with_dir();
            if l.sync_at_time.get() {
                l.game().send_living_update_direction(&self.me_living());
            }
        }
    }
    /// C#: Living.cs:282 property `DoAction` (get)
    fn do_action(&self) -> i32 {
        self.living().do_action.get()
    }
    /// C#: Living.cs:282 property `DoAction` (set)
    fn set_do_action(&self, value: i32) {
        let l = self.living();
        if l.do_action.get() != value {
            l.do_action.set(value);
        }
    }
    /// C#: Living.cs:343 property `IsFrost` (get)
    fn is_frost(&self) -> bool {
        self.living().is_frost.get()
    }
    /// C#: Living.cs:343 property `IsFrost` (set)
    fn set_is_frost(&self, value: bool) {
        let l = self.living();
        if l.is_frost.get() != value {
            l.is_frost.set(value);
            if l.sync_at_time.get() {
                l.game().send_game_update_frozen_state(&self.me_living());
            }
        }
    }
    /// C#: Living.cs:362 property `IsHide` (get)
    fn is_hide(&self) -> bool {
        self.living().is_hide.get()
    }
    /// C#: Living.cs:362 property `IsHide` (set)
    fn set_is_hide(&self, value: bool) {
        let l = self.living();
        if l.is_hide.get() != value {
            l.is_hide.set(value);
            if l.sync_at_time.get() {
                l.game().send_game_update_hide_state(&self.me_living());
            }
        }
    }
    /// C#: Living.cs:381 property `IsNoHole` (get)
    fn is_no_hole(&self) -> bool {
        self.living().is_no_hole.get()
    }
    /// C#: Living.cs:381 property `IsNoHole` (set)
    fn set_is_no_hole(&self, value: bool) {
        let l = self.living();
        if l.is_no_hole.get() != value {
            l.is_no_hole.set(value);
            if l.sync_at_time.get() {
                l.game().send_game_update_no_hole_state(&self.me_living());
            }
        }
    }
    /// C#: Living.cs:442 property `SetSeal2` (get)
    fn set_seal2(&self) -> bool {
        self.living().is_seal.get()
    }
    /// C#: Living.cs:442 property `SetSeal2` (set)
    fn set_set_seal2(&self, value: bool) {
        let l = self.living();
        if l.is_seal.get() != value {
            l.is_seal.set(value);
            if l.sync_at_time.get() {
                l.game().send_game_update_seal_state(&self.me_living(), 0);
            }
        }
    }
    /// C#: Living.cs:473 property `State` (get)
    fn state(&self) -> i32 {
        self.living().state.get()
    }
    /// C#: Living.cs:473 property `State` (set)
    fn set_state(&self, value: i32) {
        let l = self.living();
        if l.state.get() != value {
            l.state.set(value);
            if l.sync_at_time.get() {
                l.game().send_living_update_angry_state(&self.me_living());
            }
        }
    }
    /// C#: Living.cs:530 property `STEP_X` (get)
    fn step_x(&self) -> i32 {
        if self.living().game().map().info.id == 1164 {
            return 1;
        }
        3
    }
    /// C#: Living.cs:542 property `STEP_Y` (get)
    fn step_y(&self) -> i32 {
        if self.living().game().map().info.id == 1164 {
            return 3;
        }
        7
    }
    /// C#: Living.cs:554
    fn show_imprisonment(&self, state: bool) {
        self.living().game().send_game_player_property(&self.me_living(), "showImprisonment", bool_str(state));
    }
    /// C#: Living.cs:567 (protected)
    fn on_begin_use_prop(&self) {
        self.living().begin_use_prop.raise(&self.me_living());
    }
    /// C#: Living.cs:599
    fn on_before_make_damage(&self, target: &Rc<dyn LivingObj>) {
        self.living().before_make_damage.raise(&LivingMakeDamageArgs { living: self.me_living(), target: target.clone() });
    }
    /// C#: Living.cs:604
    fn on_after_make_damage(&self, target: &Rc<dyn LivingObj>) {
        self.living().after_make_damage.raise(&LivingMakeDamageArgs { living: self.me_living(), target: target.clone() });
    }
    /// C#: Living.cs:690
    fn add_blood_delay(&self, value: i32, type_: i32, delay: i32) {
        self.living().game().add_action(&act(LivingAddBloodAction::new(&self.me_living(), value, type_, delay)));
    }
    /// C#: Living.cs:694
    fn add_effect(&self, effect: &Rc<dyn Effect>, delay: i32) {
        self.living().game().add_action(&act(LivingDelayEffectAction::new(&self.me_living(), effect, delay)));
    }
    /// C#: Living.cs:699
    fn add_pet_effect(&self, effect: &Rc<dyn PetEffect>, delay: i32) {
        self.living().game().add_action(&act(LivingDelayPetEffectAction::new(&self.me_living(), effect, delay)));
    }
    /// C#: Living.cs:704
    fn send_after_shooted_frozen(&self, delay: i32) {
        self.living().game().add_action(&act(LivingAfterShootedFrozen::new(&self.me_living(), delay)));
    }
    /// C#: Living.cs:709
    fn send_after_shooted_action(&self, delay: i32) {
        let me = self.me_living();
        self.living().game().add_action(&act(LivingAfterShootedAction::new(&me, &me, delay)));
    }
    /// C#: Living.cs:714
    fn add_remove_energy(&self, value: i32) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_game_player_property(&self.me_living(), "energy", &value.to_string());
        }
    }
    /// C#: Living.cs:722
    fn make_critical_damage(&self, target: &Rc<dyn LivingObj>, base_damage: i32) -> i32 {
        let l = self.living();
        let lucky = l.lucky.get();
        let crit_rate = l.pet_effects().crit_rate.get();
        // C#: m_game.Random.Next(100), drawn after the left operand (which has no side effects)
        if lucky * 45.0 / (800.0 + lucky) + crit_rate as f64 >= crate::rnd::next_max(100) as f64 {
            let t = target.living();
            let num = t.reduce_crit_fisrt_gem.get() + t.reduce_crit_second_gem.get() + t.pet_effects().reduce_crit_value.get();
            let mut num2 = crate::cast::to_i32((0.5 + lucky * 0.00015) * base_damage as f64);
            num2 = num2 * (100 - num) / 100;
            let consortion_add_critical = l.fight_buffers().consortion_add_critical.get();
            if consortion_add_critical > 0 {
                num2 += l.fight_buffers().consortion_add_critical.get();
            }
            return num2;
        }
        0
    }
    /// C#: Living.cs:773
    fn bolt_move(&self, x: i32, y: i32, delay: i32) {
        self.living().game().add_action(&act(LivingBoltMoveAction::new(&self.me_living(), x, y, delay)));
    }
    /// C#: Living.cs:778
    fn bound_distance(&self, p: Point) -> f64 {
        let mut list: Vec<f64> = Vec::new();
        for item in self.get_direct_boud_rect() {
            let mut i = item.x;
            while i <= item.x + item.width {
                list.push((((i - p.x) * (i - p.x) + (item.y - p.y) * (item.y - p.y)) as f64).sqrt());
                list.push((((i - p.x) * (i - p.x) + (item.y + item.height - p.y) * (item.y + item.height - p.y)) as f64).sqrt());
                i += 10;
            }
            let mut j = item.y;
            while j <= item.y + item.height {
                list.push((((item.x - p.x) * (item.x - p.x) + (j - p.y) * (j - p.y)) as f64).sqrt());
                list.push((((item.x + item.width - p.x) * (item.x + item.width - p.x) + (j - p.y) * (j - p.y)) as f64).sqrt());
                j += 10;
            }
        }
        net_min(&list)
    }
    /// C#: Living.cs:797
    fn call_fuction(&self, func: LivingCallBack, delay: i32) {
        if let Some(game) = self.living().game.upgrade() {
            game.add_action(&act(LivingCallFunctionAction::new(&self.me_living(), func, delay)));
        }
    }
    /// C#: Living.cs:804
    fn call_fuction_target(&self, func: LivingCallBackHandle, target: &Rc<dyn LivingObj>, delay: i32) {
        if let Some(game) = self.living().game.upgrade() {
            game.add_action(&act(CallFunctionAction::new(func, target, delay)));
        }
    }
    /// C#: Living.cs:835
    fn change_direction(&self, obj: &Rc<dyn LivingObj>, delay: i32) {
        let direction = self.find_direction(obj);
        if delay > 0 {
            self.living().game().add_action(&act(LivingChangeDirectionAction::new(&self.me_living(), direction, delay)));
        } else {
            self.set_direction(direction);
        }
    }
    /// C#: Living.cs:848
    fn change_direction_to(&self, direction: i32, delay: i32) {
        if delay > 0 {
            self.living().game().add_action(&act(LivingChangeDirectionAction::new(&self.me_living(), direction, delay)));
        } else {
            self.set_direction(direction);
        }
    }
    /// C#: Living.cs:921
    fn distance_point(&self, p: Point) -> f64 {
        let mut list: Vec<f64> = Vec::new();
        let r = self.get_direct_demage_rect();
        let mut i = r.x;
        while i <= r.x + r.width {
            list.push((((i - p.x) * (i - p.x) + (r.y - p.y) * (r.y - p.y)) as f64).sqrt());
            list.push((((i - p.x) * (i - p.x) + (r.y + r.height - p.y) * (r.y + r.height - p.y)) as f64).sqrt());
            i += 10;
        }
        let mut j = r.y;
        while j <= r.y + r.height {
            list.push((((r.x - p.x) * (r.x - p.x) + (j - p.y) * (j - p.y)) as f64).sqrt());
            list.push((((r.x + r.width - p.x) * (r.x + r.width - p.x) + (j - p.y) * (j - p.y)) as f64).sqrt());
            j += 10;
        }
        net_min(&list)
    }
    /// C#: Living.cs:938
    fn fall_from(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32) -> bool {
        fall_from_imp(self, x, y, action, delay, type_, speed, None)
    }
    /// C#: Living.cs:943
    fn fall_from_cb(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32, callback: LivingCallBack) -> bool {
        fall_from_imp(self, x, y, action, delay, type_, speed, Some(callback))
    }
    /// C#: Living.cs:958
    fn fall_from_to(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32, callback: LivingCallBack) -> bool {
        self.living().game().add_action(&act(LivingFallingAction::new(&self.me_living(), x, y, speed, action, delay, type_, Some(callback))));
        true
    }
    /// C#: Living.cs:964
    fn find_direction(&self, obj: &Rc<dyn LivingObj>) -> i32 {
        if obj.x() > self.x() {
            return 1;
        }
        -1
    }
    /// C#: Living.cs:985
    fn get_direct_demage_rect(&self) -> Rectangle {
        let dr = self.living().demage_rect.get();
        Rectangle::new(self.x() + dr.x, self.y() + dr.y, dr.width, dr.height)
    }
    /// C#: Living.cs:990
    fn get_direct_boud_rect(&self) -> Vec<Rectangle> {
        let b = self.phys().bound();
        vec![Rectangle::new(self.x() + b.x, self.y() + b.y, b.width, b.height)]
    }
    /// C#: Living.cs:998
    fn get_hert_addition(&self, item: &Rc<ItemInfo>) -> f64 {
        // C#: `if (item == null) return 0.0;` (callers pass a non-null item here)
        let num = item.template.get().expect("null: item.Template").property7 as f64;
        let y = item.strengthen_level.get() as f64;
        (num * 1.1f64.powf(y) - num).round_ties_even() + num
    }
    /// C#: Living.cs:1009
    fn get_seal_state(&self) -> bool {
        self.living().is_seal.get()
    }
    /// C#: Living.cs:1014
    fn get_seal_state_pet(&self) -> bool {
        self.living().is_seal_pet.get()
    }
    /// C#: Living.cs:1019
    fn get_shoot_force_and_angle(&self, x: &mut i32, y: &mut i32, bomb_id: i32, min_time: i32, max_time: i32, _bomb_count: i32, time: f32, force: &mut i32, angle: &mut i32) {
        if min_time >= max_time {
            return;
        }
        let ball_info = BallMgr::find_ball(bomb_id);
        let game = match self.living().game.upgrade() {
            Some(g) => g,
            None => return,
        };
        let ball_info = match ball_info {
            Some(b) => b,
            None => return,
        };
        let map = game.map();
        let shoot_point = self.get_shoot_point();
        let num: f32 = (*x - shoot_point.x) as f32;
        let num2: f32 = (*y - shoot_point.y) as f32;
        let af: f32 = map.air_resistance() * ball_info.drag_index as f32;
        let f: f32 = map.gravity() * ball_info.weight as f32 * ball_info.mass as f32;
        let f2: f32 = map.wind() * ball_info.wind as f32;
        let i: f32 = ball_info.mass as f32;
        let direction = self.living().direction.get();
        let mut num3: f32 = time;
        while num3 <= 4.0f32 {
            let num4 = compute_vx(num as f64, i, af, f2, num3);
            let num5 = compute_vy(num2 as f64, i, af, f, num3);
            if !(num5 >= 0.0 || num4 * direction as f64 <= 0.0) {
                let num6 = (num4 * num4 + num5 * num5).sqrt();
                if num6 < 2000.0 {
                    *force = crate::cast::to_i32(num6);
                    *angle = crate::cast::to_i32((num5 / num4).atan() / std::f64::consts::PI * 180.0);
                    if num4 < 0.0 {
                        *angle += 180;
                    }
                    break;
                }
            }
            num3 += 0.6f32;
        }
        *x = shoot_point.x;
        *y = shoot_point.y;
    }
    /// C#: Living.cs:1062
    fn get_shoot_point(&self) -> Point {
        let rect = self.phys().rect.get();
        if self.as_simple_boss().is_some() || self.as_simple_npc().is_some() {
            let l = self.living();
            return if l.direction.get() <= 0 {
                Point::new(self.x() + l.fire_x.get(), self.y() + l.fire_y.get())
            } else {
                Point::new(self.x() - l.fire_x.get(), self.y() + l.fire_y.get())
            };
        }
        if self.living().direction.get() <= 0 {
            Point::new(self.x() + rect.x - 30, self.y() + rect.y - 20)
        } else {
            Point::new(self.x() - rect.x + 30, self.y() + rect.y - 20)
        }
    }
    /// C#: Living.cs:1067
    fn icon_picture(&self, type_: EMirariType, result: bool) -> bool {
        self.living().game().send_player_picture(&self.me_living(), type_.0, result);
        true
    }
    /// C#: Living.cs:1073
    fn is_friendly(&self, living: &Rc<dyn LivingObj>) -> bool {
        // C#: `living == null ||` (never null here)
        if !living.living().config().is_helper.get() {
            return living.as_player().is_none() && living.living().team() == self.living().team();
        }
        false
    }
    /// C#: Living.cs:1103 (protected)
    fn make_damage(&self, target: &Rc<dyn LivingObj>) -> i32 {
        make_damage_imp(self, target)
    }
    /// C#: Living.cs:1133
    fn make_damage_them(&self, target: &Rc<dyn LivingObj>, _them: bool) -> i32 {
        make_damage_imp(self, target)
    }
    /// C#: Living.cs:1275
    fn no_fly(&self, value: bool) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_game_player_property(&self.me_living(), "nofly", bool_str(value));
        }
    }
    /// C#: Living.cs:1314
    fn on_after_taked_damage(&self, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        self.living().after_killed_by_living.raise(&KillLivingArgs { living: self.me_living(), target: target.clone(), damage_amount, critical_amount });
    }
    /// C#: Living.cs:1330 (protected)
    fn on_before_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        raise_taked_damage(&self.living().before_take_damage, self.me_living(), source.clone(), damage_amount, critical_amount);
    }
    /// C#: Living.cs:1338 (protected)
    fn on_begin_new_turn(&self) {
        self.living().begin_next_turn.raise(&self.me_living());
    }
    /// C#: Living.cs:1346 (protected)
    fn on_begin_self_turn(&self) {
        self.living().begin_self_turn.raise(&self.me_living());
    }
    /// C#: Living.cs:1354 (protected)
    fn on_died(&self) {
        self.living().died.raise(&self.me_living());
        if let Some(p) = self.as_player() {
            if self.living().game().is_pve_game() && p.is_active() {
                self.living().game().do_other();
            }
        }
        if (self.as_simple_boss().is_some() || self.as_simple_npc().is_some()) && self.living().game().is_pve_game() {
            self.living().game().method_67();
        }
    }
    /// C#: Living.cs:1370
    fn on_small_map(&self, state: bool) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_game_player_property(&self.me_living(), "onSmallMap", bool_str(state));
        }
    }
    /// C#: Living.cs:1378 (protected)
    fn on_start_attacked(&self) {
        self.living().begin_attacked.raise(&self.me_living());
    }
    /// C#: Living.cs:1386 (protected)
    fn on_start_attacking(&self) {
        self.living().begin_attacking.raise(&self.me_living());
    }
    /// C#: Living.cs:1394 (protected)
    fn on_stop_attacking(&self) {
        self.living().end_attacking.raise(&self.me_living());
    }
    /// C#: Living.cs:1402
    fn on_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        raise_taked_damage(&self.living().take_player_damage, self.me_living(), source.clone(), damage_amount, critical_amount);
    }
    /// C#: Living.cs:1560
    fn play_movie(&self, action: &str, delay: i32, movie_time: i32) {
        self.living().game().add_action(&act(LivingPlayeMovieAction::new(&self.me_living(), action, delay, movie_time)));
    }
    /// C#: Living.cs:1565
    fn play_movie_cb(&self, action: &str, delay: i32, movie_time: i32, _call: LivingCallBack) {
        // C# quirk: the callback is ignored
        self.living().game().add_action(&act(LivingPlayeMovieAction::new(&self.me_living(), action, delay, movie_time)));
    }
    /// C#: Living.cs:1595
    fn prepare_attack_gem_lilit(&self) {
        let l = self.living();
        if l.attack_gem_limit.get() > 0 {
            l.attack_gem_limit.set(l.attack_gem_limit.get() - 1);
        }
    }
    /// C#: Living.cs:1602
    fn prepare_defend_gem_lilit(&self) {
        let l = self.living();
        if l.defend_gem_limit.get() > 0 {
            l.defend_gem_limit.set(l.defend_gem_limit.get() - 1);
        }
    }
    /// C#: Living.cs:1650
    fn say(&self, msg: &str, type_: i32, delay: i32) {
        self.living().game().add_action(&act(LivingSayAction::new(&self.me_living(), msg, type_, delay, 1000)));
    }
    /// C#: Living.cs:1655
    fn say_finish(&self, msg: &str, type_: i32, delay: i32, finish_time: i32) {
        self.living().game().add_action(&act(LivingSayAction::new(&self.me_living(), msg, type_, delay, finish_time)));
    }
    /// C#: Living.cs:1660
    fn seal_player(&self, player: &Rc<Player>, type_: i32, delay: i32) {
        let target: Rc<dyn LivingObj> = player.clone();
        self.living().game().add_action(&act(LivingSealAction::new(&self.me_living(), &target, type_, delay)));
    }
    /// C#: Living.cs:1665
    fn seal(&self, target: &Rc<dyn LivingObj>, type_: i32, delay: i32) {
        self.living().game().add_action(&act(LivingSealAction::new(&self.me_living(), target, type_, delay)));
    }
    /// C#: Living.cs:1670
    fn set_hidden(&self, state: bool) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_game_player_property(&self.me_living(), "visible", bool_str(state));
        }
    }
    /// C#: Living.cs:1678
    fn set_ice_fronze(&self, _living: &Rc<dyn LivingObj>) {
        IceFronzeEffect::new(2).start(&self.me_living());
        self.living().begin_next_turn.remove(HandlerKey::of(self, "SetIceFronze"));
    }
    /// C#: Living.cs:1684
    fn set_indian(&self, state: bool) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_player_picture(&self.me_living(), 34, state);
        }
    }
    /// C#: Living.cs:1692
    fn set_niutou(&self, state: bool) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_player_picture(&self.me_living(), 33, state);
        }
    }
    /// C#: Living.cs:1700
    fn set_offset_y(&self, p: i32) {
        self.living().game().send_game_player_property(&self.me_living(), "offsetY", &p.to_string());
    }
    /// C#: Living.cs:1705
    fn re_set_rect_with_dir(&self) {
        let ph = self.phys();
        let r = ph.rect.get();
        ph.set_rect(-r.x - r.width, r.y, r.width, r.height);
        let rb = ph.rect_bomb.get();
        ph.set_rect_bomb(-rb.x - rb.width, rb.y, rb.width, rb.height);
        let dr = self.living().demage_rect.get();
        self.set_relate_demagem_rect(-dr.x - dr.width, dr.y, dr.width, dr.height);
    }
    /// C#: Living.cs:1712
    fn set_relate_demagem_rect(&self, x: i32, y: i32, width: i32, height: i32) {
        let mut dr = self.living().demage_rect.get();
        dr.x = x;
        dr.y = y;
        dr.width = width;
        dr.height = height;
        self.living().demage_rect.set(dr);
    }
    /// C#: Living.cs:1720
    fn set_seal(&self, state: bool) {
        let l = self.living();
        if l.is_seal.get() != state {
            l.is_seal.set(state);
            if l.sync_at_time.get() {
                l.game().send_game_player_property(&self.me_living(), "silenceMany", bool_str(state));
            }
        }
    }
    /// C#: Living.cs:1732
    fn setup_pet_effect(&self) {
        let pe = Rc::new(PetEffectInfo::default());
        self.living().set_pet_effects(pe.clone());
        pe.pet_delay.set(0);
        pe.pet_base_att.set(0);
        pe.crit_active.set(false);
        pe.active_pet_hit.set(false);
        pe.current_use_skill.set(0);
        pe.active_guard.set(false);
    }
    /// C#: Living.cs:1743
    fn set_visible(&self, state: bool) {
        self.living().game().send_game_player_property(&self.me_living(), "visible", bool_str(state));
    }
    /// C#: Living.cs:1748
    fn set_system_state(&self, state: bool) {
        let l = self.living();
        if l.is_seal.get() != state {
            l.is_seal.set(state);
        }
        if l.is_seal_pet.get() != state {
            l.is_seal_pet.set(state);
        }
        l.game().send_game_player_property(&self.me_living(), "system", bool_str(state));
    }
    /// C#: Living.cs:1761
    fn shoot_imp(&self, bomb_id: i32, x: i32, y: i32, force: i32, angle: i32, bomb_count: i32, shoot_count: i32) -> bool {
        let l = self.living();
        let ball_info = BallMgr::find_ball(bomb_id);
        let shape = BallMgr::find_tile(bomb_id);
        let ball_type = BallMgr::get_ball_type(bomb_id);
        let map = l.map().expect("null: m_map");
        let num = crate::cast::to_i32(map.wind() as f64 * 10.0);
        let ball_info = match ball_info {
            Some(b) => b,
            None => return false,
        };
        let game = l.game();
        let id = l.id;
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(2);
        pkg.write_int(num);
        pkg.write_bool(num > 0);
        pkg.write_byte(game.get_vane(num, 1));
        pkg.write_byte(game.get_vane(num, 2));
        pkg.write_byte(game.get_vane(num, 3));
        pkg.write_int(bomb_count);
        let mut num2: f32 = 0.0;
        let mut simple_bomb: Option<Rc<SimpleBomb>> = None;
        let me = self.me_living();
        for i in 0..bomb_count {
            let mut num3: f64 = 1.0;
            let mut num4: i32 = 0;
            match i {
                2 => {
                    num3 = 1.1;
                    num4 = 5;
                }
                1 => {
                    num3 = 0.9;
                    num4 = -5;
                }
                _ => {}
            }
            let num5 = crate::cast::to_i32(force as f64 * num3 * ((angle + num4) as f64 / 180.0 * std::f64::consts::PI).cos());
            let num6 = crate::cast::to_i32(force as f64 * num3 * ((angle + num4) as f64 / 180.0 * std::f64::consts::PI).sin());
            // C#: game.PhysicalId++
            let pid = game.physical_id.get();
            game.physical_id.set(pid + 1);
            let simple_bomb2 = SimpleBomb::new(pid, ball_type, &me, &game, ball_info, shape, l.control_ball.get(), angle);
            simple_bomb2.set_xy(x, y);
            simple_bomb2.bo.set_speed_xy(num5, num6);
            l.total_shot_turn.set(if l.total_shot_turn.get() == 0 { bomb_count * shoot_count } else { l.total_shot_turn.get() });
            let phy: Rc<dyn PhysObj> = simple_bomb2.clone();
            map.add_physical(&phy);
            simple_bomb2.start_moving();
            if i == 0 {
                simple_bomb = Some(simple_bomb2.clone());
            }
            pkg.write_int(bomb_count);
            pkg.write_int(shoot_count);
            pkg.write_bool(simple_bomb2.dig_map());
            pkg.write_int(simple_bomb2.phys().id);
            pkg.write_int(x);
            pkg.write_int(y);
            pkg.write_int(num5);
            pkg.write_int(num6);
            pkg.write_int(simple_bomb2.ball_info().id);
            if l.flying_partical.get() != 0 {
                pkg.write_string(&l.flying_partical.get().to_string());
            } else {
                pkg.write_string(&ball_info.flying_partical);
            }
            pkg.write_int(simple_bomb2.ball_info().radii * 1000 / 4);
            pkg.write_int(crate::cast::to_i32(simple_bomb2.ball_info().power) * 1000);
            {
                let actions = simple_bomb2.actions();
                pkg.write_int(actions.len() as i32);
                for action in actions.iter() {
                    pkg.write_int(action.time_int());
                    pkg.write_int(action.type_);
                    pkg.write_int(action.param1);
                    pkg.write_int(action.param2);
                    pkg.write_int(action.param3);
                    pkg.write_int(action.param4);
                }
            }
            num2 = net_max_f32(num2, simple_bomb2.life_time());
        }
        let simple_bomb = simple_bomb.expect("null: simpleBomb (bombCount == 0)");
        {
            let pet_actions = simple_bomb.pet_actions();
            let count = pet_actions.len() as i32;
            if count > 0 && l.pet_effects().pet_base_att.get() > 0 {
                if pet_actions[0].type_ == -1 {
                    pkg.write_int(0);
                } else {
                    pkg.write_int(count);
                    for pet_action in pet_actions.iter() {
                        pkg.write_int(pet_action.param1);
                        pkg.write_int(pet_action.param2);
                        pkg.write_int(pet_action.param4);
                        pkg.write_int(pet_action.param3);
                    }
                }
                pkg.write_int(1);
            } else {
                pkg.write_int(0);
                pkg.write_int(0);
            }
        }
        game.send_to_all(&mut pkg);
        l.last_life_time_shoot.set(
            crate::cast::f32_to_i32((num2 + 2.0f32 + (bomb_count / 3) as f32) * 1000.0f32) + l.pet_effects().delay.get() + l.special_skill_delay.get(),
        );
        game.wait_time(l.last_life_time_shoot.get());
        true
    }
    /// C#: Living.cs:1910
    fn shoot_point(&self, x: i32, y: i32, bomb_id: i32, min_time: i32, max_time: i32, bomb_count: i32, time: f32, delay: i32) -> bool {
        // C#: ShootPoint(..., null) -> the 12-arg ctor with a null callback == the 11-arg ctor
        self.living().game().add_action(&act(LivingShootAction::new(&self.me_living(), bomb_id, x, y, 0, 0, bomb_count, min_time, max_time, time, delay)));
        true
    }
    /// C#: Living.cs:1915
    fn shoot_point_cb(&self, x: i32, y: i32, bomb_id: i32, min_time: i32, max_time: i32, bomb_count: i32, time: f32, delay: i32, call_back: LivingCallBack) -> bool {
        self.living().game().add_action(&act(LivingShootAction::new_call_back(&self.me_living(), bomb_id, x, y, 0, 0, bomb_count, min_time, max_time, time, delay, Some(call_back))));
        true
    }
    /// C#: Living.cs:1929
    fn speed_mult_x_type(&self, value: i32, _tpye: &str) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_game_player_property(&self.me_living(), _tpye, &value.to_string());
        }
    }
    /// C#: Living.cs:1937
    fn speed_mult_y(&self, value: i32) {
        let l = self.living();
        if l.sync_at_time.get() {
            l.game().send_game_player_property(&self.me_living(), "speedY", &value.to_string());
        }
    }
    /// C#: Living.cs:1945
    fn off_seal(&self, target: &Rc<dyn LivingObj>, delay: i32) {
        self.living().game().add_action(&act(LivingOffSealAction::new(&self.me_living(), target, delay)));
    }
    /// C#: Living.cs:1950
    fn start_attacked(&self) {
        self.on_start_attacked();
    }
    /// C#: Living.cs:2020 (private)
    fn load_kill_suit(&self, userid: i32) -> i32 {
        let mut list: Vec<i32> = Vec::new();
        // C#: using (PlayerBussiness) { try { ... } catch { } }
        crate::try_catch(|| {
            let suit_manager = crate::mgr::bussiness::get_suit_manager(userid);
            if suit_manager.user_id > 0 {
                let mut text: String = suit_manager.kill_list.clone();
                // C#: string.Length counts UTF-16 units
                if text.encode_utf16().count() > 2 {
                    while text.contains(',') {
                        let idx = text.find(',').unwrap();
                        let result = net_try_parse_i32(&text[..idx]);
                        if result == 0 {
                            break;
                        }
                        list.push(result);
                        text = text[idx + 1..].to_string();
                    }
                    if !text.contains(',') {
                        let result2 = net_try_parse_i32(&text);
                        if result2 > 0 {
                            list.push(result2);
                        }
                    }
                }
            }
        });
        if !list.is_empty() {
            let mut num = 0;
            for &item in list.iter() {
                let num3 = item;
                match num3 {
                    1010807 | 1010808 | 1010809 => {
                        num += 5;
                        continue;
                    }
                    1010812 | 1010814 => {
                        num += 1;
                        continue;
                    }
                    1010813 | 1010815 | 1010816 | 1010822 => {
                        num += 2;
                        continue;
                    }
                    1010810 | 1010811 | 1010817 | 1010818 | 1010819 | 1010820 | 1010821 => {
                        continue;
                    }
                    _ => {}
                }
                if num3 == 2000002 {
                    num += 2;
                }
            }
            return num;
        }
        0
    }
    /// C#: Living.cs:2212
    fn on_make_damage(&self, living: &Rc<dyn LivingObj>) {
        // C#: raises BeginAttacked with the argument, not `this`
        self.living().begin_attacked.raise(living);
    }
    /// C#: Living.cs:2220
    fn on_make_damage_ref(&self, source: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        // C#: invoked as (target, source)
        raise_taked_damage(&self.living().on_make_damage_event, target.clone(), source.clone(), damage_amount, critical_amount);
    }
    /// C#: Living.cs:2226
    fn change_damage(&self, value: f64) {
        let l = self.living();
        l.base_damage.set(l.base_damage.get() + value);
        if l.base_damage.get() < 0.0 {
            l.base_damage.set(0.0);
        }
    }
    /// C#: Living.cs:2260
    fn on_taked_pet_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        raise_taked_damage(&self.living().take_pet_damage, self.me_living(), source.clone(), damage_amount, critical_amount);
    }
    /// C#: Living.cs:2275
    fn on_prop_use_item(&self) {
        self.living().prop_use_item.raise(&self.me_living());
    }
    /// C#: Living.cs:2280
    fn make_damage1(&self, living0: &Rc<dyn LivingObj>) -> i32 {
        self.make_damage(living0)
    }

    // ---- PVE (NPC / boss movement and melee, phase 6b-3)

    /// C#: Living.cs:739 `Beat(target, action, demageAmount, criticalAmount, delay)`
    fn beat(&self, target: Option<&Rc<dyn LivingObj>>, action: &str, demage_amount: i32, critical_amount: i32, delay: i32) -> bool {
        self.beat_full(target, action, demage_amount, critical_amount, delay, 1, 1)
    }
    /// C#: Living.cs:744 `Beat(target, action, demageAmount, criticalAmount, delay, livingCount, attackEffect)`
    /// (`target` None = C# null)
    #[allow(unused_assignments)] // C# overwrites the `demageAmount` parameter
    fn beat_full(&self, target: Option<&Rc<dyn LivingObj>>, action: &str, mut demage_amount: i32, mut critical_amount: i32, delay: i32, living_count: i32, attack_effect: i32) -> bool {
        if let Some(target) = target.filter(|t| t.phys().is_living()) {
            demage_amount = self.make_damage(target);
            self.on_before_taked_damage(target, &mut demage_amount, &mut critical_amount);
            self.start_attacked();
            if cast::to_i32(target.phys().distance(self.x(), self.y())) <= self.living().max_beat_dis.get() {
                if self.x() - target.x() > 0 {
                    self.set_direction(-1);
                } else {
                    self.set_direction(1);
                }
                self.living().game().add_action(&act(LivingBeatAction::new(&self.me_living(), target, demage_amount, critical_amount, action, delay, living_count, attack_effect)));
                return true;
            }
        }
        false
    }
    /// C#: Living.cs:768
    fn beat_direct(&self, target: &Rc<dyn LivingObj>, action: &str, delay: i32, living_count: i32, attack_effect: i32) {
        self.living().game().add_action(&act(LivingBeatDirectAction::new(&self.me_living(), target, action, delay, living_count, attack_effect)));
    }
    /// C#: Living.cs:973 `FlyTo(X, Y, x, y, action, delay, speed)`
    fn fly_to(&self, from_x: i32, from_y: i32, x: i32, y: i32, action: &str, delay: i32, speed: i32) -> bool {
        self.fly_to_cb(from_x, from_y, x, y, action, delay, speed, None)
    }
    /// C#: Living.cs:978 `FlyTo(X, Y, x, y, action, delay, speed, callback)` (`callback` None = null)
    fn fly_to_cb(&self, from_x: i32, from_y: i32, x: i32, y: i32, action: &str, delay: i32, speed: i32, callback: Option<LivingCallBack>) -> bool {
        let game = self.living().game();
        game.add_action(&act(LivingFlyToAction::new(&self.me_living(), from_x, from_y, x, y, action, delay, speed, callback.clone())));
        game.add_action(&act(LivingFallingAction::new(&self.me_living(), x, y, 0, action, delay, 0, callback)));
        true
    }
    /// C#: Living.cs:1082 `JumpTo(x, y, action, delay, type)`
    fn jump_to(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32) -> bool {
        self.jump_to_full(x, y, action, delay, type_, 20, None, 0)
    }
    /// C#: Living.cs:1087 `JumpTo(x, y, action, delay, type, speed, callback)`
    fn jump_to_cb(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32, callback: Option<LivingCallBack>) -> bool {
        self.jump_to_full(x, y, action, delay, type_, speed, callback, 0)
    }
    /// C#: Living.cs:1092 `JumpTo(x, y, action, delay, type, speed, callback, value)`
    fn jump_to_full(&self, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32, callback: Option<LivingCallBack>, value: i32) -> bool {
        let point = self.living().map().expect("null: m_map").find_y_line_not_empty_point_down(x, y);
        if point.y >= self.y() && value != 1 {
            return false;
        }
        self.living().game().add_action(&act(LivingJumpAction::new(&self.me_living(), point.x, point.y, speed, action, delay, type_, callback)));
        true
    }
    /// C#: Living.cs:1173 `MoveTo(x, y, action, sAction, speed, delay, callback)`
    fn move_to_s_cb(&self, x: i32, y: i32, action: &str, s_action: &str, speed: i32, delay: i32, callback: Option<LivingCallBack>) -> bool {
        self.move_to_full(x, y, action, s_action, speed, delay, callback, 0)
    }
    /// C#: Living.cs:1178 `MoveTo(x, y, action, delay, sAction, speed)`
    fn move_to_delay_s(&self, x: i32, y: i32, action: &str, delay: i32, s_action: &str, speed: i32) -> bool {
        self.move_to_full(x, y, action, s_action, speed, delay, None, 0)
    }
    /// C#: Living.cs:1183 `MoveTo(x, y, action, delay, callback)`
    fn move_to_cb(&self, x: i32, y: i32, action: &str, delay: i32, callback: Option<LivingCallBack>) -> bool {
        self.move_to_full(x, y, action, "", 3, delay, callback, 0)
    }
    /// C#: Living.cs:1188 `MoveTo(x, y, action, delay, callback, speed)`
    fn move_to_cb_speed(&self, x: i32, y: i32, action: &str, delay: i32, callback: Option<LivingCallBack>, speed: i32) -> bool {
        self.move_to_full(x, y, action, "", speed, delay, callback, 0)
    }
    /// C#: Living.cs:1193 `MoveTo(x, y, action, delay, speed)`
    fn move_to_speed(&self, x: i32, y: i32, action: &str, delay: i32, speed: i32) -> bool {
        self.move_to_full(x, y, action, "", speed, delay, None, 0)
    }
    /// C#: Living.cs:1198 `MoveTo(x, y, action, delay)`
    fn move_to(&self, x: i32, y: i32, action: &str, delay: i32) -> bool {
        self.move_to_full(x, y, action, "", 3, delay, None, 0)
    }
    /// C#: Living.cs:1203 `MoveTo(x, y, action, delay, sAction, speed, callback)`
    fn move_to_delay_s_cb(&self, x: i32, y: i32, action: &str, delay: i32, s_action: &str, speed: i32, callback: Option<LivingCallBack>) -> bool {
        self.move_to_full(x, y, action, s_action, speed, delay, callback, 0)
    }
    /// C#: Living.cs:1208 `MoveTo(x, y, action, speed, sAction, delay, callback, delayCallback)`
    fn move_to_speed_s_delay_cb(&self, x: i32, y: i32, action: &str, speed: i32, s_action: &str, delay: i32, callback: Option<LivingCallBack>, delay_callback: i32) -> bool {
        self.move_to_full(x, y, action, s_action, speed, delay, callback, delay_callback)
    }
    /// C#: Living.cs:1213 `MoveTo(x, y, action, sAction, speed, delay, callback, delayCallback)`
    fn move_to_full(&self, x: i32, y: i32, action: &str, s_action: &str, speed: i32, delay: i32, callback: Option<LivingCallBack>, delay_callback: i32) -> bool {
        let p = self.phys();
        if p.x.get() == x && p.y.get() == y {
            return false;
        }
        let map = self.living().map();
        if x < 0 || map.is_none() || x > map.as_ref().unwrap().bound().width {
            return false;
        }
        let map = map.unwrap();
        let mut path: Vec<Point> = Vec::new();
        let mut tx = p.x.get();
        let mut ty = p.y.get();
        let direction = if x > tx { 1 } else { -1 };
        let mut current_point = Point::new(tx, ty);
        if self.living().config().is_fly.get() {
            let mut offset = Point::new(x - current_point.x, y - current_point.y);
            while offset.length() > speed as f64 {
                offset = offset.normalize(speed);
                current_point = Point::new(current_point.x + offset.x, current_point.y + offset.y);
                offset = Point::new(x - current_point.x, y - current_point.y);
                if !current_point.is_empty() {
                    path.push(current_point);
                    continue;
                }
                path.push(Point::new(x, y));
                break;
            }
        } else {
            while (x - tx) * direction > 0 {
                current_point = map.find_next_walk_point_down(tx, ty, direction, speed * self.step_x(), speed * self.step_y());
                if !current_point.is_empty() {
                    path.push(current_point);
                    tx = current_point.x;
                    ty = current_point.y;
                    continue;
                }
                break;
            }
        }
        if !path.is_empty() {
            self.living().game().add_action(&act(LivingMoveToAction::new(&self.me_living(), path, action, delay, speed, s_action, callback, delay_callback)));
            true
        } else {
            false
        }
    }
    /// C#: Living.cs:1547
    #[allow(unused_assignments)] // C# overwrites the `demageAmount` parameter
    fn player_beat(&self, target: Option<&Rc<dyn LivingObj>>, action: &str, mut demage_amount: i32, mut critical_amount: i32, delay: i32) -> bool {
        let target = match target {
            Some(t) if t.phys().is_living() => t,
            _ => return false,
        };
        demage_amount = self.make_damage(target);
        self.on_before_taked_damage(target, &mut demage_amount, &mut critical_amount);
        self.start_attacked();
        self.living().game().add_action(&act(LivingBeatAction::new(&self.me_living(), target, demage_amount, critical_amount, action, delay, 1, 0)));
        true
    }
    /// C#: Living.cs:2235 `RangeAttacking(fx, tx, action, delay, players)` (`players` None = null)
    fn range_attacking_players(&self, fx: i32, tx: i32, action: &str, delay: i32, players: Option<&[Rc<Player>]>) -> bool {
        self.range_attacking_full(fx, tx, action, delay, true, false, players)
    }
    /// C#: Living.cs:2240 `RangeAttacking(fx, tx, action, delay, directDamage)`
    fn range_attacking_direct(&self, fx: i32, tx: i32, action: &str, delay: i32, direct_damage: bool) -> bool {
        self.range_attacking_full(fx, tx, action, delay, true, direct_damage, None)
    }
    /// C#: Living.cs:2245 `RangeAttacking(fx, tx, action, delay, removeFrost, players)`
    fn range_attacking_frost(&self, fx: i32, tx: i32, action: &str, delay: i32, remove_frost: bool, players: Option<&[Rc<Player>]>) -> bool {
        self.range_attacking_full(fx, tx, action, delay, remove_frost, false, players)
    }
    /// C#: Living.cs:2250 `RangeAttacking(fx, tx, action, delay, removeFrost, directDamage, players)`
    fn range_attacking_full(&self, fx: i32, tx: i32, action: &str, delay: i32, remove_frost: bool, direct_damage: bool, players: Option<&[Rc<Player>]>) -> bool {
        if self.phys().is_living() {
            self.living().game().add_action(&act(LivingRangeAttackingAction::new(&self.me_living(), fx, tx, action, delay, remove_frost, direct_damage, players, 0, 0, 0.0)));
            return true;
        }
        false
    }
}

/// `Rc<X>` -> `Rc<dyn IAction>` for `m_game.AddAction(new X(..))`.
fn act<A: IAction + 'static>(a: Rc<A>) -> Rc<dyn IAction> {
    a
}

/// C# `bool.ToString()`.
fn bool_str(b: bool) -> &'static str {
    if b {
        "True"
    } else {
        "False"
    }
}

/// LINQ `Enumerable.Min(IEnumerable<double>)`: throws on an empty sequence, returns NaN as soon as
/// it meets one, otherwise the smallest value.
fn net_min(list: &[f64]) -> f64 {
    if list.is_empty() {
        panic!("InvalidOperationException: Sequence contains no elements");
    }
    let mut value = list[0];
    if value.is_nan() {
        return value;
    }
    for &x in &list[1..] {
        if x < value {
            value = x;
        } else if x.is_nan() {
            return x;
        }
    }
    value
}

/// `Math.Max(float, float)`: NaN if either is NaN.
fn net_max_f32(a: f32, b: f32) -> f32 {
    if a > b {
        return a;
    }
    if a.is_nan() {
        return a;
    }
    b
}

/// `int.TryParse(s, out r)` (NumberStyles.Integer): surrounding white space and a leading sign are
/// allowed; anything else gives 0.
fn net_try_parse_i32(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap_or(0)
}

/// Raises a `LivingTakedDamageEventHandle` event with `ref` damage/critical values and writes the
/// values the handlers left back.
fn raise_taked_damage(ev: &Event<LivingTakedDamageArgs>, living: Rc<dyn LivingObj>, source: Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
    let args = LivingTakedDamageArgs { living, source, damage_amount: Cell::new(*damage_amount), critical_amount: Cell::new(*critical_amount) };
    ev.raise(&args);
    *damage_amount = args.damage_amount.get();
    *critical_amount = args.critical_amount.get();
}

/// C#: Living.cs:943 body of `FallFrom(x, y, action, delay, type, speed, callback)` (callback may be null).
fn fall_from_imp<T: LivingObj + ?Sized>(this: &T, x: i32, y: i32, action: &str, delay: i32, type_: i32, speed: i32, callback: Option<LivingCallBack>) -> bool {
    let l = this.living();
    let mut left = l.map().expect("null: m_map").find_y_line_not_empty_point_down(x, y);
    let game = l.game();
    if left == Point::default() {
        left = Point::new(x, game.map().bound().height + 1);
    }
    if this.y() < left.y {
        game.add_action(&act(LivingFallingAction::new(&this.me_living(), left.x, left.y, speed, action, delay, type_, callback)));
        return true;
    }
    false
}

/// C#: Living.cs:1103 / 1133 (both `MakeDamage` overloads have the same body).
fn make_damage_imp<T: LivingObj + ?Sized>(this: &T, target: &Rc<dyn LivingObj>) -> i32 {
    let l = this.living();
    let t = target.living();
    let base_damage = l.base_damage.get();
    let mut num = t.base_guard.get();
    let mut num2 = t.defence.get();
    let attack = l.attack.get();
    if t.add_armor.get() && target.as_player().expect("null: target as Player").deputy_weapon().is_some() {
        let dw = target.as_player().expect("null: target as Player").deputy_weapon().unwrap();
        let num3 = crate::cast::to_i32(this.get_hert_addition(&dw));
        num += num3 as f64;
        num2 += num3 as f64;
    }
    if l.ignore_armor.get() {
        num = 0.0;
        num2 = 0.0;
    }
    let current_damage_plus: f32 = l.current_damage_plus.get();
    let current_shoot_minus: f32 = l.current_shoot_minus.get();
    let grade3 = 3 * l.grade.get();
    let num4 = 0.95 * (num - grade3 as f64) / (500.0 + num - grade3 as f64);
    let lucky = l.lucky.get();
    let num5 = if !(num2 - lucky < 0.0) { 0.95 * (num2 - lucky) / (600.0 + num2 - lucky) } else { 0.0 };
    let num6 = base_damage * (1.0 + attack * 0.001) * (1.0 - (num4 + num5 - num4 * num5)) * current_damage_plus as f64 * current_shoot_minus as f64;
    // C#: `Point point = new Point(X, Y);` unused
    let _ = (this.x(), this.y());
    if num6 < 0.0 {
        return 1;
    }
    crate::cast::to_i32(num6)
}

/// C#: Living.cs:667 (virtual) -- base body
pub fn base_add_blood<T: LivingObj + ?Sized>(this: &T, value: i32) -> i32 {
    this.add_blood_type(value, 0)
}
/// C#: Living.cs:672 (virtual) -- base body
pub fn base_add_blood_type<T: LivingObj + ?Sized>(this: &T, value: i32, type_: i32) -> i32 {
    let l = this.living();
    l.blood.set(l.blood.get() + value);
    if l.blood.get() > l.max_blood.get() {
        l.blood.set(l.max_blood.get());
    }
    if l.sync_at_time.get() {
        l.game().send_game_update_health(&this.me_living(), type_, value);
    }
    if l.blood.get() <= 0 {
        this.die();
    }
    value
}
/// C#: Living.cs:812 (override) -- base body
pub fn base_collided_by_object<T: LivingObj + ?Sized>(_this: &T, phy: &Rc<dyn PhysObj>) {
    if let Some(bomb) = phy.as_simple_bomb() {
        bomb.bomb();
    }
}
/// C#: Living.cs:820
pub fn comput_dx(v: f64, m: f32, af: f32, f: f32, dt: f32) -> f64 {
    v * dt as f64 + (f as f64 - af as f64 * v) / m as f64 * dt as f64 * dt as f64
}
/// C#: Living.cs:825
pub fn compute_vx(dx: f64, m: f32, af: f32, f: f32, t: f32) -> f64 {
    (dx - (f / m * t * t / 2f32) as f64) / t as f64 + (af / m) as f64 * dx * 0.7
}
/// C#: Living.cs:830
pub fn compute_vy(dx: f64, m: f32, af: f32, f: f32, t: f32) -> f64 {
    (dx - (f / m * t * t / 2f32) as f64) / t as f64 + (af / m) as f64 * dx * 1.3
}
/// C#: Living.cs:860 (virtual) -- base body
pub fn base_die_delay<T: LivingObj + ?Sized>(this: &T, delay: i32) {
    this.die_delay_send(delay, false);
}
/// C#: Living.cs:865 (virtual) -- base body
pub fn base_die_delay_send<T: LivingObj + ?Sized>(this: &T, delay: i32, send_to_client: bool) {
    if this.phys().is_living() {
        if let Some(game) = this.living().game.upgrade() {
            game.add_action(&act(LivingDieAction::new(&this.me_living(), delay, send_to_client)));
        }
    }
}
/// C#: Living.cs:873 (virtual) -- base body
pub fn base_die_send<T: LivingObj + ?Sized>(this: &T, send_client: bool) {
    let l = this.living();
    if l.blood.get() > 0 {
        l.blood.set(0);
        l.do_action.set(-1);
        if l.sync_at_time.get() || send_client {
            l.game().send_game_update_health(&this.me_living(), 6, 0);
        }
    }
    if this.phys().is_living() {
        if l.is_attacking.get() {
            this.stop_attacking();
        }
        physics::base_die(this);
        this.on_died();
        this.on_die();
        l.game().check_state(0);
    }
}
/// C#: Living.cs:897 (override) -- base body
pub fn base_die<T: LivingObj + ?Sized>(this: &T) {
    let l = this.living();
    if l.blood.get() > 0 {
        l.blood.set(0);
        l.do_action.set(-1);
        if l.sync_at_time.get() {
            l.game().send_game_update_health(&this.me_living(), 6, 0);
        }
    }
    if this.phys().is_living() {
        if l.is_attacking.get() {
            this.stop_attacking();
        }
        physics::base_die(this);
        this.on_died();
        this.on_die();
        l.game().check_state(0);
    }
}
/// C#: Living.cs:1163 (virtual) -- base body
pub fn base_on_heal<T: LivingObj + ?Sized>(_this: &T, _blood: i32) {}
/// C#: Living.cs:1169 (virtual) -- base body
pub fn base_on_die<T: LivingObj + ?Sized>(_this: &T) {}
/// C#: Living.cs:1283 (virtual) -- base body
pub fn base_on_after_killing_living<T: LivingObj + ?Sized>(this: &T, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
    let l = this.living();
    if target.living().team() != l.team() {
        l.current_is_hit_target.set(true);
        l.total_hurt.set(l.total_hurt.get() + (damage_amount + critical_amount));
        if !target.phys().is_living() {
            l.total_kill.set(l.total_kill.get() + 1);
        }
        let game = l.game();
        game.current_turn_total_damage.set(damage_amount + critical_amount);
        game.total_hurt.set(game.total_hurt.get() + (damage_amount + critical_amount));
    }
    l.after_killing_living.raise(&KillLivingArgs { living: this.me_living(), target: target.clone(), damage_amount, critical_amount });
}
/// C#: Living.cs:1307 (virtual) -- base body
pub fn base_on_after_taked_bomb<T: LivingObj + ?Sized>(_this: &T) {}
/// C#: Living.cs:1310 (virtual) -- base body
pub fn base_on_before_taked_bomb<T: LivingObj + ?Sized>(_this: &T) {}
/// C#: Living.cs:1322 (virtual) -- base body
pub fn base_on_after_taked_frozen<T: LivingObj + ?Sized>(_this: &T) {}
/// C#: Living.cs:1326 (virtual) -- base body
pub fn base_on_after_take_damage<T: LivingObj + ?Sized>(_this: &T, _source: &Rc<dyn LivingObj>) {}
/// C#: Living.cs:1470 (virtual) -- base body
pub fn base_pick_phy<T: LivingObj + ?Sized>(this: &T, phy: &Rc<dyn PhysicalObject>) {
    if this.living().sync_at_time.get() {
        phy.die();
        let name = phy.pobj().name();
        // C#: `(Game as PVEGame).TotalKillCount`: null (NullReferenceException) when the game is not a PVEGame
        let game = this.living().game();
        let kills = || {
            if !game.is_pve_game() {
                panic!("NullReferenceException: Game as PVEGame");
            }
            &game.pve.total_kill_count
        };
        match name.as_str() {
            "shield-4" => kills().set(kills().get() - 4),
            "shield-5" => kills().set(kills().get() - 5),
            "shield-6" => kills().set(kills().get() - 5),
            "shield-1" => kills().set(kills().get() - 1),
            "shield-2" => kills().set(kills().get() - 2),
            "shield-3" => kills().set(kills().get() - 3),
            "shield3" => kills().set(kills().get() + 3),
            "shield2" => kills().set(kills().get() + 2),
            "shield1" => kills().set(kills().get() + 1),
            "shield6" => kills().set(kills().get() + 6),
            "shield5" => kills().set(kills().get() + 5),
            "shield4" => kills().set(kills().get() + 4),
            "double" => kills().set(kills().get().wrapping_mul(2)),
            _ => {}
        }
        if kills().get() <= 0 {
            kills().set(0);
        }
    }
}
/// C#: Living.cs:1410 (private) `GetPointOfBall`
fn get_point_of_ball(act: &str) -> i32 {
    match act {
        "s1" => 1,
        "s2" => 2,
        "s3" => 3,
        "s4" => 4,
        "s5" => 5,
        "s6" => 6,
        "s-1" => -1,
        "s-2" => -2,
        "s-3" => -3,
        "s-4" => -4,
        "s-5" => -5,
        "s-6" => -6,
        _ => 0,
    }
}
/// C#: Living.cs:1454 (virtual) -- base body. `(PVEGame)m_game` throws InvalidCastException for a
/// non-PVE game.
pub fn base_pick_ball<T: LivingObj + ?Sized>(this: &T, ball: &Rc<Ball>) {
    ball.die();
    let act = ball.current_action();
    let game = this.living().game();
    let pve = || {
        if !game.is_pve_game() {
            panic!("InvalidCastException: (PVEGame)m_game");
        }
        &game
    };
    let mapped = || ball.action_mapping.borrow().get(&act).cloned().unwrap_or_else(|| panic!("KeyNotFoundException: ActionMapping[{}]", act));
    if this.living().sync_at_time.get() {
        let b: Rc<dyn PhysicalObject> = ball.clone();
        pve().send_living_action_mapping_obj(Some(&b), "pick", &mapped());
        pve().send_living_action_mapping_obj(Some(&b), "nothing", &mapped());
    }
    if act != "double" {
        pve().on_calculate_point(get_point_of_ball(&act), false);
    } else {
        pve().on_calculate_point(0, true);
    }
}
/// C#: Living.cs:1524 (virtual) -- base body
pub fn base_pick_box<T: LivingObj + ?Sized>(this: &T, box_: &Rc<GameBox>) {
    if box_.type_.get() > 1 {
        box_.die();
        let p = this.as_player().expect("null: this as Player");
        if p.psychic.get() < p.max_psychic.get() {
            let p2 = this.as_player().expect("null: this as Player");
            p2.psychic.set(p2.psychic.get() + if box_.type_.get() == 2 { 10 } else { 20 });
        }
        return;
    }
    let l = this.living();
    box_.set_user_id(l.id);
    box_.die();
    if l.sync_at_time.get() {
        l.game().send_game_pick_box(&this.me_living(), box_.phys().id, 0, "");
    }
    if this.phys().is_living() {
        if let Some(p) = this.as_player() {
            p.open_box(box_.phys().id);
        }
    }
}
/// C#: Living.cs:1570 (override) -- base body
pub fn base_prepare_new_turn<T: LivingObj + ?Sized>(this: &T) {
    let l = this.living();
    l.shoot_movie_delay.set(0);
    l.current_damage_plus.set(1.0);
    l.current_shoot_minus.set(1.0);
    l.ignore_armor.set(false);
    l.control_ball.set(false);
    l.no_hole_turn.set(false);
    l.current_is_hit_target.set(false);
    l.added_value_effect.set(1);
    l.prop1.set(0);
    l.prop2.set(0);
    l.total_critical.set(0);
    l.total_shot_turn.set(0);
    l.last_shots.borrow_mut().clear();
    this.on_begin_new_turn();
}
/// C#: Living.cs:1588 (virtual) -- base body
pub fn base_prepare_self_turn<T: LivingObj + ?Sized>(this: &T) {
    this.prepare_attack_gem_lilit();
    this.prepare_defend_gem_lilit();
    this.on_begin_self_turn();
}
/// C#: Living.cs:1610 (virtual) -- base body
pub fn base_reduced_blood<T: LivingObj + ?Sized>(this: &T, value: i32) -> i32 {
    let l = this.living();
    l.blood.set(l.blood.get() + value);
    if l.blood.get() > l.max_blood.get() {
        l.blood.set(l.max_blood.get());
    }
    if l.sync_at_time.get() {
        l.game().send_game_update_health(&this.me_living(), 1, value);
    }
    if l.blood.get() <= 0 {
        this.die();
    }
    l.effect_list.stop_effect(TypeId::of::<IceFronzeEffect>());
    l.effect_list.stop_effect(TypeId::of::<HideEffect>());
    l.effect_list.stop_effect(TypeId::of::<NoHoleEffect>());
    value
}
/// C#: Living.cs:1633 (virtual) -- base body
pub fn base_reset<T: LivingObj + ?Sized>(this: &T) {
    let l = this.living();
    l.blood.set(l.max_blood.get());
    l.is_frost.set(false);
    l.is_hide.set(false);
    l.is_no_hole.set(false);
    this.phys().is_living.set(true);
    l.block_turn.set(false);
    l.turn_num.set(0);
    l.total_hurt.set(0);
    l.total_kill.set(0);
    l.total_shoot_count.set(0);
    l.total_hit_target_count.set(0);
    l.total_cure.set(0);
    l.keep_life_count.set(0);
}
/// C#: Living.cs:1872 (virtual) -- base body
pub fn base_pet_take_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, _msg: &str) -> bool {
    let l = this.living();
    let mut result = false;
    if l.blood.get() > 0 {
        l.blood.set(l.blood.get() - (*damage_amount + *critical_amount));
        if l.blood.get() <= 0 {
            if l.config().keep_life.get() || source.living().team() == l.team() {
                l.blood.set(1);
            } else {
                l.game().add_action(&act(LivingDieByBombAction::new(&this.me_living(), 0, false)));
                this.die();
                this.on_die();
            }
        }
        result = true;
    }
    result
}
/// C#: Living.cs:1895 (virtual) -- base body
pub fn base_pet_share_damage<T: LivingObj + ?Sized>(this: &T, _source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, _msg: &str) -> bool {
    let l = this.living();
    let mut result = false;
    if l.blood.get() > 0 {
        l.blood.set(l.blood.get() - (*damage_amount + *critical_amount));
        if l.blood.get() <= 0 {
            l.blood.set(1);
        }
        result = true;
    }
    result
}
/// C#: Living.cs:1921 (virtual) -- base body
pub fn base_speed_mult_x<T: LivingObj + ?Sized>(this: &T, value: i32) {
    let l = this.living();
    if l.sync_at_time.get() {
        l.game().send_game_player_property(&this.me_living(), "speedX", &value.to_string());
    }
}
/// C#: Living.cs:1954 (virtual) -- base body
pub fn base_on_die_by_bomb<T: LivingObj + ?Sized>(_this: &T) {}
/// C#: Living.cs:1959 (virtual) -- base body
pub fn base_start_attacking<T: LivingObj + ?Sized>(this: &T) {
    let l = this.living();
    if !l.is_attacking.get() {
        l.is_attacking.set(true);
        this.on_start_attacking();
    }
}
/// C#: Living.cs:1968 (override) -- base body
pub fn base_start_moving<T: LivingObj + ?Sized>(this: &T) {
    this.start_moving_delay(0, 30);
}
/// C#: Living.cs:1973 (virtual) -- base body
pub fn base_start_moving_delay<T: LivingObj + ?Sized>(this: &T, delay: i32, speed: i32) {
    let l = this.living();
    if l.config().is_fly.get() {
        return;
    }
    // (commented-out C# block at Living.cs:1979-1998 not ported)
    if l.map().expect("null: m_map").is_empty(this.x(), this.y()) {
        // C#: FallFrom(X, Y, null, delay, 0, speed): a null action is sent as ""
        this.fall_from(this.x(), this.y(), "", delay, 0, speed);
    }
    // C#: base.StartMoving() = Physics.StartMoving
    physics::base_start_moving(this);
}
/// C#: Living.cs:2006 (virtual) -- base body
pub fn base_stop_attacking<T: LivingObj + ?Sized>(this: &T) {
    let l = this.living();
    if l.is_attacking.get() {
        l.is_attacking.set(false);
        this.on_stop_attacking();
    }
}
/// C#: Living.cs:2015 (virtual) -- base body
pub fn base_before_taked_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
    this.on_before_taked_damage(source, damage_amount, critical_amount);
}
/// C#: Living.cs:2117 (virtual) -- base body
pub fn base_take_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, _msg: &str) -> bool {
    if this.living().config().is_helper.get() && (this.as_simple_npc().is_some() || this.as_simple_boss().is_some()) && source.as_player().is_some() {
        return false;
    }
    let l = this.living();
    let mut result = false;
    if !this.is_frost() && l.blood.get() > 0 {
        let source_is_this = std::ptr::addr_eq(Rc::as_ptr(source), this as *const T);
        // C# quirk: always true unless a living damages itself while on another team than itself
        if !source_is_this || source.living().team() == l.team() {
            this.on_before_taked_damage(source, damage_amount, critical_amount);
            this.start_attacked();
        }
        let mut total_dame = if *damage_amount + *critical_amount >= 0 { *damage_amount + *critical_amount } else { 0 };
        if let Some(p) = this.as_player() {
            if total_dame != 0 {
                let player_character = p.player_detail().player_character();
                let reduce_dame_plus = player_character.reduce_dame_plus.get();
                let reduce_dame = total_dame * reduce_dame_plus / 100;
                total_dame -= reduce_dame;
            }
        }
        l.blood.set(l.blood.get() - if total_dame >= 0 { total_dame } else { 0 });
        let game = l.game();
        if *critical_amount > 0 && this.as_player().is_some() && source.as_player().is_some() && !source_is_this {
            game.add_action(&act(FightAchievementAction::new(source, EFightAchievementType::CharacterExplosion, source.direction(), 1200)));
        }
        if l.sync_at_time.get() {
            if this.as_simple_boss().map_or(false, |b| b.npc_info().id == 0) {
                game.send_game_update_health(&this.me_living(), 6, total_dame);
            } else {
                game.send_game_update_health(&this.me_living(), 1, total_dame);
            }
        }
        this.on_after_taked_damage(source, *damage_amount, *critical_amount);
        if l.blood.get() <= 0 && l.config().keep_life.get() {
            l.blood.set(1);
        }
        if l.blood.get() <= 0 && game.room_type() != ERoomType::FightFootballTime {
            let simple_boss = this.as_simple_boss();
            if simple_boss.is_some() && simple_boss.as_ref().unwrap().npc_info().id == 71009 {
                this.play_movie("dieA", 0, 0);
                this.die_delay(1500);
            } else {
                if *critical_amount > 0 && this.as_player().is_some() && source.as_player().is_some() && !source_is_this {
                    game.add_action(&act(FightAchievementAction::new(source, EFightAchievementType::ExpertInStrokes, source.direction(), 1200)));
                }
                game.add_action(&act(LivingDieByBombAction::new(&this.me_living(), 0, false)));
                this.die();
            }
            this.on_die();
        }
        source.on_after_killing_living(&this.me_living(), *damage_amount, *critical_amount);
        result = true;
    }
    l.effect_list.stop_effect(TypeId::of::<IceFronzeEffect>());
    l.effect_list.stop_effect(TypeId::of::<HideEffect>());
    l.effect_list.stop_effect(TypeId::of::<NoHoleEffect>());
    result
}
/// C#: Living.cs:2189 (virtual) -- base body
pub fn base_share_damage<T: LivingObj + ?Sized>(this: &T, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, _msg: &str) -> bool {
    if this.living().config().is_helper.get() && (this.as_simple_npc().is_some() || this.as_simple_boss().is_some()) && source.as_player().is_some() {
        return false;
    }
    let l = this.living();
    let mut result = false;
    if l.blood.get() > 0 {
        let num = if *damage_amount + *critical_amount >= 0 { *damage_amount + *critical_amount } else { 0 };
        l.blood.set(l.blood.get() - if num >= 0 { num } else { 0 });
        this.on_after_taked_damage(source, *damage_amount, *critical_amount);
        if l.blood.get() <= 0 {
            l.blood.set(1);
        }
        source.on_after_killing_living(&this.me_living(), *damage_amount, *critical_amount);
        result = true;
    }
    result
}
/// C#: Living.cs:2268 (virtual) -- base body
pub fn base_remove_blood<T: LivingObj + ?Sized>(this: &T, value: i32) -> i32 {
    this.add_blood_type(-value, 1)
}
/// C#: Living.cs:2293 (virtual) -- base body
pub fn base_on_die_new_method<T: LivingObj + ?Sized>(_this: &T) {}
