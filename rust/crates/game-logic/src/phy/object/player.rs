//! C#: Game.Logic/Phy/Object/Player.cs (class Player : TurnedLiving) -- skeleton (phase 2); see DESIGN.md.

use crate::prelude::*;

/// C#: Player.cs:20. The only Living of a PVP game. `Deref`s to [`TurnedLivingData`] (then
/// LivingData, PhysicsData), so inherited fields read as `player.blood`, `player.x`, ...
pub struct Player {
    pub me: Weak<Player>,
    pub tl: TurnedLivingData,
    /// C#: 22 BossCardCount
    pub boss_card_count: Cell<i32>,
    /// C#: 24 CanTakeOut
    pub can_take_out: Cell<i32>,
    /// C#: 28 deputyWeaponResCount
    pub deputy_weapon_res_count: Cell<i32>,
    /// C#: 30 FinishTakeCard
    pub finish_take_card: Cell<bool>,
    /// C#: 32 GainGP
    pub gain_gp: Cell<i32>,
    /// C#: 34 GainOffer
    pub gain_offer: Cell<i32>,
    /// C#: 36 HasPaymentTakeCard
    pub has_payment_take_card: Cell<bool>,
    /// C#: 38 ItemFightBag
    pub item_fight_bag: RefCell<NetDict<i32, i32>>,
    /// C#: 40 LockDirection
    pub lock_direction: Cell<bool>,
    /// C#: 42 m_AddWoundBallId
    pub add_wound_ball_id: Cell<i32>,
    /// C#: 44 m_ballCount
    pub ball_count: Cell<i32>,
    /// C#: 46 m_canGetProp
    pub can_get_prop: Cell<bool>,
    /// C#: 48 m_currentBall
    pub current_ball: Cell<Option<&'static BallInfo>>,
    /// C#: 50 m_changeSpecialball
    pub change_specialball: Cell<i32>,
    /// C#: 52 m_DeputyWeapon
    pub deputy_weapon: RefCell<Option<Rc<ItemInfo>>>,
    /// C#: 54 m_energy
    pub energy: Cell<i32>,
    /// C#: 56 m_flyCoolDown
    pub fly_cool_down: Cell<i32>,
    /// C#: 58 m_Healstone
    pub healstone: RefCell<Option<Rc<ItemInfo>>>,
    /// C#: 60 m_isActive
    pub is_active: Cell<bool>,
    /// C#: 62 m_loadingProcess
    pub loading_process: Cell<i32>,
    /// C#: 64 m_mainBallId
    pub main_ball_id: Cell<i32>,
    /// C#: 66 m_MultiBallId
    pub multi_ball_id: Cell<i32>,
    /// C#: 68 m_oldx
    pub oldx: Cell<i32>,
    /// C#: 70 AttackInformation
    pub attack_information: Cell<bool>,
    /// C#: 72 DefenceInformation
    pub defence_information: Cell<bool>,
    /// C#: 74 m_killedPunishmentOffer
    pub killed_punishment_offer: Cell<i32>,
    /// C#: 76 m_powerRatio
    pub power_ratio: Cell<i32>,
    /// C#: 78 MaxPsychic (= 999)
    pub max_psychic: Cell<i32>,
    /// C#: 80 m_oldy
    pub oldy: Cell<i32>,
    /// C#: 82 m_player
    pub player: Rc<dyn GamePlayer>,
    /// C#: 84 m_prop
    pub prop: Cell<i32>,
    /// C#: 86 m_shootCount
    pub shoot_count: Cell<i32>,
    /// C#: 88 m_spBallId
    pub sp_ball_id: Cell<i32>,
    /// C#: 90 m_tempBoxes
    pub temp_boxes: RefCell<Vec<Rc<GameBox>>>,
    /// C#: 92 m_weapon
    pub weapon: RefCell<Option<Rc<ItemInfo>>>,
    /// C#: 94 Ready
    pub ready: Cell<bool>,
    /// C#: 96 TargetPoint
    pub target_point: Cell<Point>,
    /// C#: 98 TotalAllCure
    pub total_all_cure: Cell<i32>,
    /// C#: 100 TotalAllExperience
    pub total_all_experience: Cell<i32>,
    /// C#: 102 TotalAllHitTargetCount
    pub total_all_hit_target_count: Cell<i32>,
    /// C#: 104 TotalAllHurt
    pub total_all_hurt: Cell<i32>,
    /// C#: 106 TotalAllKill
    pub total_all_kill: Cell<i32>,
    /// C#: 108 TotalAllScore
    pub total_all_score: Cell<i32>,
    /// C#: 110 TotalAllShootCount
    pub total_all_shoot_count: Cell<i32>,
    /// C#: 112 LimitEnergy
    pub limit_energy: Cell<bool>,
    /// C#: 114 CanFly (= true)
    pub can_fly: Cell<bool>,
    /// C#: 116 AllowedItems (= new List<int>)
    pub allowed_items: Vec<i32>,
    // C#: 126 Random rand: never assigned nor drawn (engine.md 4.1); not ported
    /// C#: 128 m_pet
    pub pet: RefCell<Option<Rc<UsersPetInfo>>>,
    /// C#: 130 _petSkillCd
    pub pet_skill_cd: RefCell<NetDict<i32, Rc<PetSkillInfo>>>,
    /// C#: 132 petFightPropertyInfo
    pub pet_fight_property_info: RefCell<Option<Rc<PetFightPropertyInfo>>>,
    /// C#: 134 m_bufferPoint
    pub buffer_point: RefCell<Option<Rc<BufferInfo>>>,
    /// C#: 136 MOVE_SPEED
    pub move_speed: Cell<i32>,
    /// C#: 138 speedMultiplier
    pub speed_multiplier: Cell<f64>,
    /// C#: 140 event PlayerEventHandle PlayerSkip
    pub player_skip: Event<Rc<Player>>,
    /// C#: 142 m_useitemCount
    pub useitem_count: Cell<i32>,
    /// C#: 144 m_isaddturnequip
    pub isaddturnequip: Cell<bool>,
    /// C#: 158 m_playerConfig
    pub player_config: RefCell<Option<Rc<PlayerConfig>>>,
    /// C#: 365 m_isBombOrIgnoreArmor
    pub is_bomb_or_ignore_armor: Cell<i32>,
    /// C#: 378 event PlayerEventHandle AfterPlayerShooted
    pub after_player_shooted: Event<Rc<Player>>,
    /// C#: 380 event PlayerEventHandle BeforeBomb
    pub before_bomb: Event<Rc<Player>>,
    /// C#: 382 event PlayerEventHandle BeforePlayerShoot
    pub before_player_shoot: Event<Rc<Player>>,
    /// C#: 384 event PlayerEventHandle CollidByObject
    pub collid_by_object: Event<Rc<Player>>,
    /// C#: 386 event PlayerEventHandle LoadingCompleted
    pub loading_completed: Event<Rc<Player>>,
    /// C#: 388 event PlayerEventHandle PlayerShootCure
    pub player_shoot_cure: Event<Rc<Player>>,
    /// C#: 390 event PlayerEventHandle PlayerBeginMoving
    pub player_begin_moving: Event<Rc<Player>>,
    /// C#: 392 event PlayerEventHandle PlayerBuffSkillPet
    pub player_buff_skill_pet: Event<Rc<Player>>,
    /// C#: 394 event PlayerEventHandle PlayerClearBuffSkillPet
    pub player_clear_buff_skill_pet: Event<Rc<Player>>,
    /// C#: 396 event PlayerEventHandle PlayerCure
    pub player_cure: Event<Rc<Player>>,
    /// C#: 398 event PlayerEventHandle PlayerGuard
    pub player_guard: Event<Rc<Player>>,
    /// C#: 400 event PlayerEventHandle PlayerShoot
    pub player_shoot: Event<Rc<Player>>,
    /// C#: 402 event PlayerEventHandle PlayerCompleteShoot
    pub player_complete_shoot: Event<Rc<Player>>,
    /// C#: 404 event PlayerEventHandle PlayerAnyShellThrow
    pub player_any_shell_throw: Event<Rc<Player>>,
    /// C#: 406 event PlayerSecondWeaponEventHandle PlayerUseSecondWeapon
    pub player_use_second_weapon: Event<PlayerSecondWeaponArgs>,
    /// C#: 408 event PlayerMissionEventHandle MissionEventHandle
    pub mission_event_handle: Event<Packet>,
    /// C#: 410 event PlayerEventHandle PlayerBeforeReset
    pub player_before_reset: Event<Rc<Player>>,
    /// C#: 412 event PlayerEventHandle PlayerAfterReset
    pub player_after_reset: Event<Rc<Player>>,
    /// C#: 2027 event PlayerEventHandle PlayerAfterBuffSkillPet
    pub player_after_buff_skill_pet: Event<Rc<Player>>,
    /// C#: 2917 propsBloqueados
    pub props_bloqueados: RefCell<Vec<i32>>,
}

impl std::ops::Deref for Player {
    type Target = TurnedLivingData;
    fn deref(&self) -> &TurnedLivingData {
        &self.tl
    }
}

impl Player {
    /// `this` (strong).
    pub fn me(&self) -> Rc<Player> {
        self.me.upgrade().expect("Player dropped")
    }

    /// C#: Player.cs:414 `Player(IGamePlayer player, int id, BaseGame game, int team, int maxBlood)`.
    /// Build with Rc::new_cyclic (fields), then run the ctor body on the Rc (it starts effects with `this`).
    pub fn new(player: &Rc<dyn GamePlayer>, id: i32, game: &Rc<BaseGame>, team: i32, max_blood: i32) -> Rc<Player> {
        todo!("C#: Phy/Object/Player.cs:414")
    }
    /// C#: Phy/Object/Player.cs:26 static CARRY_TEMPLATE_ID
    pub const CARRY_TEMPLATE_ID: i32 = 10016;
    /// C#: Phy/Object/Player.cs:146 property `IsAddTurnEquip`
    pub fn is_add_turn_equip(&self) -> bool { self.isaddturnequip.get() }
    pub fn set_is_add_turn_equip(&self, value: bool) { self.isaddturnequip.set(value) }
    /// C#: Phy/Object/Player.cs:160 property `Config`
    pub fn config(&self) -> Option<Rc<PlayerConfig>> { self.player_config.borrow().clone() }
    pub fn set_config(&self, value: Option<Rc<PlayerConfig>>) { *self.player_config.borrow_mut() = value }
    /// C#: Phy/Object/Player.cs:172 property `PetSkillCD`
    pub fn pet_skill_cd(&self) -> NetDict<i32, Rc<PetSkillInfo>> { self.pet_skill_cd.borrow().clone() }
    /// C#: Phy/Object/Player.cs:177 property `PowerRatio`
    pub fn power_ratio(&self) -> i32 { self.power_ratio.get() }
    pub fn set_power_ratio(&self, value: i32) { self.power_ratio.set(value) }
    /// C#: Phy/Object/Player.cs:235 property `CurrentBall`
    pub fn current_ball(&self) -> Option<&'static BallInfo> { self.current_ball.get() }
    /// C#: Phy/Object/Player.cs:237 property `ChangeSpecialBall`
    pub fn change_special_ball(&self) -> i32 { self.change_specialball.get() }
    pub fn set_change_special_ball(&self, value: i32) { self.change_specialball.set(value) }
    /// C#: Phy/Object/Player.cs:249 property `DeputyWeapon`
    pub fn deputy_weapon(&self) -> Option<Rc<ItemInfo>> { self.deputy_weapon.borrow().clone() }
    pub fn set_deputy_weapon(&self, value: Option<Rc<ItemInfo>>) { *self.deputy_weapon.borrow_mut() = value }
    /// C#: Phy/Object/Player.cs:261 property `deputyWeaponCount`
    pub fn deputy_weapon_count(&self) -> i32 { self.deputy_weapon_res_count.get() }
    /// C#: Phy/Object/Player.cs:263 property `Energy`
    pub fn energy(&self) -> i32 { self.energy.get() }
    pub fn set_energy(&self, value: i32) { self.energy.set(value) }
    /// C#: Phy/Object/Player.cs:275 property `flyCount`
    pub fn fly_count(&self) -> i32 { self.fly_cool_down.get() }
    /// C#: Phy/Object/Player.cs:277 property `IsActive`
    pub fn is_active(&self) -> bool { self.is_active.get() }
    /// C#: Phy/Object/Player.cs:300 property `KilledPunishmentOffer`
    pub fn killed_punishment_offer(&self) -> i32 { self.killed_punishment_offer.get() }
    pub fn set_killed_punishment_offer(&self, value: i32) { self.killed_punishment_offer.set(value) }
    /// C#: Phy/Object/Player.cs:312 property `OldX`
    pub fn old_x(&self) -> i32 { self.oldx.get() }
    pub fn set_old_x(&self, value: i32) { self.oldx.set(value) }
    /// C#: Phy/Object/Player.cs:324 property `OldY`
    pub fn old_y(&self) -> i32 { self.oldy.get() }
    pub fn set_old_y(&self, value: i32) { self.oldy.set(value) }
    /// C#: Phy/Object/Player.cs:336 property `PlayerDetail`
    pub fn player_detail(&self) -> Rc<dyn GamePlayer> { self.player.clone() }
    /// C#: Phy/Object/Player.cs:338 property `Prop`
    pub fn prop(&self) -> i32 { self.prop.get() }
    pub fn set_prop(&self, value: i32) { self.prop.set(value) }
    /// C#: Phy/Object/Player.cs:367 property `IsBombOrIgnoreAemor`
    pub fn is_bomb_or_ignore_aemor(&self) -> i32 { self.is_bomb_or_ignore_armor.get() }
    pub fn set_is_bomb_or_ignore_aemor(&self, value: i32) { self.is_bomb_or_ignore_armor.set(value) }
    /// C#: Phy/Object/Player.cs:374 property `Weapon`
    pub fn weapon(&self) -> Option<Rc<ItemInfo>> { self.weapon.borrow().clone() }
    /// C#: Phy/Object/Player.cs:376 property `Pet`
    pub fn pet(&self) -> Option<Rc<UsersPetInfo>> { self.pet.borrow().clone() }
    /// C#: Phy/Object/Player.cs:189 property `SpeedMult` (get)
    pub fn speed_mult(&self) -> f64 {
        todo!("C#: Phy/Object/Player.cs:189")
    }
    /// C#: Phy/Object/Player.cs:189 property `SpeedMult` (set)
    pub fn set_speed_mult(&self, value: f64) {
        todo!("C#: Phy/Object/Player.cs:189")
    }
    /// C#: Phy/Object/Player.cs:201 property `StepX` (get)
    pub fn step_x(&self) -> i32 {
        todo!("C#: Phy/Object/Player.cs:201")
    }
    /// C#: Phy/Object/Player.cs:203 property `StepY` (get)
    pub fn step_y(&self) -> i32 {
        todo!("C#: Phy/Object/Player.cs:203")
    }
    /// C#: Phy/Object/Player.cs:205 property `BallCount` (get)
    pub fn ball_count(&self) -> i32 {
        todo!("C#: Phy/Object/Player.cs:205")
    }
    /// C#: Phy/Object/Player.cs:205 property `BallCount` (set)
    pub fn set_ball_count(&self, value: i32) {
        todo!("C#: Phy/Object/Player.cs:205")
    }
    /// C#: Phy/Object/Player.cs:220 property `CanGetProp` (get)
    pub fn can_get_prop(&self) -> bool {
        todo!("C#: Phy/Object/Player.cs:220")
    }
    /// C#: Phy/Object/Player.cs:220 property `CanGetProp` (set)
    pub fn set_can_get_prop(&self, value: bool) {
        todo!("C#: Phy/Object/Player.cs:220")
    }
    /// C#: Phy/Object/Player.cs:279 property `IsSpecialSkill` (get)
    pub fn is_special_skill(&self) -> bool {
        todo!("C#: Phy/Object/Player.cs:279")
    }
    /// C#: Phy/Object/Player.cs:281 property `LoadingProcess` (get)
    pub fn loading_process(&self) -> i32 {
        todo!("C#: Phy/Object/Player.cs:281")
    }
    /// C#: Phy/Object/Player.cs:281 property `LoadingProcess` (set)
    pub fn set_loading_process(&self, value: i32) {
        todo!("C#: Phy/Object/Player.cs:281")
    }
    /// C#: Phy/Object/Player.cs:350 property `ShootCount` (get)
    pub fn shoot_count(&self) -> i32 {
        todo!("C#: Phy/Object/Player.cs:350")
    }
    /// C#: Phy/Object/Player.cs:350 property `ShootCount` (set)
    pub fn set_shoot_count(&self, value: i32) {
        todo!("C#: Phy/Object/Player.cs:350")
    }
    /// C#: Phy/Object/Player.cs:167
    pub fn on_player_skip(&self) {
        todo!("C#: Phy/Object/Player.cs:167")
    }
    /// C#: Phy/Object/Player.cs:511
    pub fn get_pet_base_att(&self) -> i32 {
        todo!("C#: Phy/Object/Player.cs:511")
    }
    /// C#: Phy/Object/Player.cs:537
    pub fn can_use_item(&self, item: &'static ItemTemplateInfo) -> bool {
        todo!("C#: Phy/Object/Player.cs:537")
    }
    /// C#: Phy/Object/Player.cs:562
    pub fn can_use_item_place(&self, item: &'static ItemTemplateInfo, place: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:562")
    }
    /// C#: Phy/Object/Player.cs:591
    pub fn capnhatstate(&self, loai1: &str, loai2: &str) {
        todo!("C#: Phy/Object/Player.cs:591")
    }
    /// C#: Phy/Object/Player.cs:605
    pub fn check_can_use_item(&self, item: &'static ItemTemplateInfo) -> bool {
        todo!("C#: Phy/Object/Player.cs:605")
    }
    /// C#: Phy/Object/Player.cs:657
    pub fn check_shoot_point(&self, x: i32, y: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:657")
    }
    /// C#: Phy/Object/Player.cs:662
    pub fn dead_link(&self) {
        todo!("C#: Phy/Object/Player.cs:662")
    }
    /// C#: Phy/Object/Player.cs:680
    pub fn init_buffer(&self, equped_effect: &[i32]) {
        todo!("C#: Phy/Object/Player.cs:680")
    }
    /// C#: Phy/Object/Player.cs:769
    pub fn init_pet_skill_effect(&self) {
        todo!("C#: Phy/Object/Player.cs:769")
    }
    /// C#: Phy/Object/Player.cs:1422
    pub fn init_fight_buffer(&self, buffers: &[Rc<BufferInfo>]) {
        todo!("C#: Phy/Object/Player.cs:1422")
    }
    /// C#: Phy/Object/Player.cs:1489 (private)
    pub fn check_condition(&self, condition: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:1489")
    }
    /// C#: Phy/Object/Player.cs:1534
    pub fn init_card_buffer(&self, cards: &[i32]) {
        todo!("C#: Phy/Object/Player.cs:1534")
    }
    /// C#: Phy/Object/Player.cs:1865
    pub fn is_cure(&self) -> bool {
        todo!("C#: Phy/Object/Player.cs:1865")
    }
    /// C#: Phy/Object/Player.cs:1883
    pub fn calculate_player_offer(&self, player: &Rc<Player>) {
        todo!("C#: Phy/Object/Player.cs:1883")
    }
    /// C#: Phy/Object/Player.cs:1922 (protected)
    pub fn on_after_player_shoot(&self) {
        todo!("C#: Phy/Object/Player.cs:1922")
    }
    /// C#: Phy/Object/Player.cs:1931 (protected)
    pub fn on_before_player_shoot(&self) {
        todo!("C#: Phy/Object/Player.cs:1931")
    }
    /// C#: Phy/Object/Player.cs:1939 (protected)
    pub fn on_collided_by_object(&self) {
        todo!("C#: Phy/Object/Player.cs:1939")
    }
    /// C#: Phy/Object/Player.cs:1947 (protected)
    pub fn on_loading_completed(&self) {
        todo!("C#: Phy/Object/Player.cs:1947")
    }
    /// C#: Phy/Object/Player.cs:1955
    pub fn on_player_buff_skill_pet(&self) {
        todo!("C#: Phy/Object/Player.cs:1955")
    }
    /// C#: Phy/Object/Player.cs:1963
    pub fn on_player_clear_buff_skill_pet(&self) {
        todo!("C#: Phy/Object/Player.cs:1963")
    }
    /// C#: Phy/Object/Player.cs:1971
    pub fn on_player_cure(&self) {
        todo!("C#: Phy/Object/Player.cs:1971")
    }
    /// C#: Phy/Object/Player.cs:1979
    pub fn on_player_guard(&self) {
        todo!("C#: Phy/Object/Player.cs:1979")
    }
    /// C#: Phy/Object/Player.cs:1987
    pub fn on_player_shoot_cure(&self) {
        todo!("C#: Phy/Object/Player.cs:1987")
    }
    /// C#: Phy/Object/Player.cs:1995 (protected)
    pub fn on_player_moving(&self) {
        todo!("C#: Phy/Object/Player.cs:1995")
    }
    /// C#: Phy/Object/Player.cs:2003
    pub fn on_player_shoot(&self) {
        todo!("C#: Phy/Object/Player.cs:2003")
    }
    /// C#: Phy/Object/Player.cs:2011 (protected)
    pub fn on_player_complete_shoot(&self) {
        todo!("C#: Phy/Object/Player.cs:2011")
    }
    /// C#: Phy/Object/Player.cs:2019
    pub fn on_player_any_shell_throw(&self) {
        todo!("C#: Phy/Object/Player.cs:2019")
    }
    /// C#: Phy/Object/Player.cs:2029
    pub fn on_player_after_buff_skill_pet(&self) {
        todo!("C#: Phy/Object/Player.cs:2029")
    }
    /// C#: Phy/Object/Player.cs:2034
    pub fn on_player_use_second_weapon(&self, type_: i32) {
        todo!("C#: Phy/Object/Player.cs:2034")
    }
    /// C#: Phy/Object/Player.cs:2042
    pub fn on_player_before_reset(&self) {
        todo!("C#: Phy/Object/Player.cs:2042")
    }
    /// C#: Phy/Object/Player.cs:2047
    pub fn on_player_after_reset(&self) {
        todo!("C#: Phy/Object/Player.cs:2047")
    }
    /// C#: Phy/Object/Player.cs:2052
    pub fn open_box(&self, box_id: i32) {
        todo!("C#: Phy/Object/Player.cs:2052")
    }
    /// C#: Phy/Object/Player.cs:2169
    pub fn prepare_shoot(&self, speed_time: u8) {
        todo!("C#: Phy/Object/Player.cs:2169")
    }
    /// C#: Phy/Object/Player.cs:2180
    pub fn reduce_energy(&self, value: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:2180")
    }
    /// C#: Phy/Object/Player.cs:2190
    pub fn reset_skill_cd(&self) {
        todo!("C#: Phy/Object/Player.cs:2190")
    }
    /// C#: Phy/Object/Player.cs:2338 (virtual)
    pub fn add_max_blood(&self, value: i32) -> i32 {
        todo!("C#: Phy/Object/Player.cs:2338")
    }
    /// C#: Phy/Object/Player.cs:2347
    pub fn set_ball(&self, ball_id: i32) {
        todo!("C#: Phy/Object/Player.cs:2347")
    }
    /// C#: Phy/Object/Player.cs:2352
    pub fn set_ball_special(&self, ball_id: i32, special: bool) {
        todo!("C#: Phy/Object/Player.cs:2352")
    }
    /// C#: Phy/Object/Player.cs:2364
    pub fn set_current_weapon(&self, item: &Rc<ItemInfo>) {
        todo!("C#: Phy/Object/Player.cs:2364")
    }
    /// C#: Phy/Object/Player.cs:2417
    pub fn shoot(&self, x: i32, y: i32, force: i32, angle: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:2417")
    }
    /// C#: Phy/Object/Player.cs:2563
    pub fn pet_use_kill(&self, skill_id: i32, type_: i32) {
        todo!("C#: Phy/Object/Player.cs:2563")
    }
    /// C#: Phy/Object/Player.cs:2607
    pub fn can_use_skill(&self, id: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:2607")
    }
    /// C#: Phy/Object/Player.cs:2647
    pub fn get_fight_buff_by_type(&self, buff: BuffType) -> Option<Rc<BufferInfo>> {
        todo!("C#: Phy/Object/Player.cs:2647")
    }
    /// C#: Phy/Object/Player.cs:2659
    pub fn send_attack_information(&self) {
        todo!("C#: Phy/Object/Player.cs:2659")
    }
    /// C#: Phy/Object/Player.cs:2668
    pub fn start_ghost_moving(&self) {
        todo!("C#: Phy/Object/Player.cs:2668")
    }
    /// C#: Phy/Object/Player.cs:2730
    pub fn start_speed_mult(&self, x: i32, y: i32, delay: i32) {
        todo!("C#: Phy/Object/Player.cs:2730")
    }
    /// C#: Phy/Object/Player.cs:2761
    pub fn use_fly_skill(&self) {
        todo!("C#: Phy/Object/Player.cs:2761")
    }
    /// C#: Phy/Object/Player.cs:2773
    pub fn use_item(&self, item: &'static ItemTemplateInfo) -> bool {
        todo!("C#: Phy/Object/Player.cs:2773")
    }
    /// C#: Phy/Object/Player.cs:2787
    pub fn use_item_place(&self, item: &'static ItemTemplateInfo, place: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:2787")
    }
    /// C#: Phy/Object/Player.cs:2815
    pub fn use_second_weapon(&self) {
        todo!("C#: Phy/Object/Player.cs:2815")
    }
    /// C#: Phy/Object/Player.cs:2854
    pub fn use_special_skill(&self) {
        todo!("C#: Phy/Object/Player.cs:2854")
    }
    /// C#: Phy/Object/Player.cs:2875
    pub fn can_move_direction(&self, dir: i32) -> bool {
        todo!("C#: Phy/Object/Player.cs:2875")
    }
    /// C#: Phy/Object/Player.cs:2880
    pub fn get_next_walk_point(&self, dir: i32) -> Point {
        todo!("C#: Phy/Object/Player.cs:2880")
    }
    /// C#: Phy/Object/Player.cs:2889
    pub fn find_y_line_not_empty_point_down(&self, tx: i32, ty: i32) -> Point {
        todo!("C#: Phy/Object/Player.cs:2889")
    }
    /// C#: Phy/Object/Player.cs:2895
    pub fn on_before_bomb(&self, delay: i32) {
        todo!("C#: Phy/Object/Player.cs:2895")
    }
    /// C#: Phy/Object/Player.cs:2903
    pub fn skip_attack(&self) {
        todo!("C#: Phy/Object/Player.cs:2903")
    }
    /// C#: Phy/Object/Player.cs:2912
    pub fn mark_me_hide(&self, is_mark: bool) {
        todo!("C#: Phy/Object/Player.cs:2912")
    }
    /// C#: Phy/Object/Player.cs:2919
    pub fn unlock_prop(&self, templateid: i32) {
        todo!("C#: Phy/Object/Player.cs:2919")
    }
    /// C#: Phy/Object/Player.cs:2924
    pub fn lock_prop(&self, templateid: i32) {
        todo!("C#: Phy/Object/Player.cs:2924")
    }
    /// C#: Phy/Object/Player.cs:2934
    pub fn send_picture_player(&self, type_: i32, state: bool, count: i32) {
        todo!("C#: Phy/Object/Player.cs:2934")
    }
    /// C#: Phy/Object/Player.cs:2941
    pub fn start_falling(&self, direct: bool) -> Point {
        todo!("C#: Phy/Object/Player.cs:2941")
    }
    /// C#: Phy/Object/Player.cs:2945 (virtual)
    pub fn start_falling_delay(&self, direct: bool, delay: i32, speed: i32) -> Point {
        todo!("C#: Phy/Object/Player.cs:2945")
    }
}

impl PhysObj for Player {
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
    fn as_player(&self) -> Option<Rc<Player>> {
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
    /// C#: Phy/Object/Player.cs:596 (override)
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        todo!("C#: Phy/Object/Player.cs:596")
    }
    /// C#: Phy/Object/Player.cs:671 (override)
    fn die(&self) {
        todo!("C#: Phy/Object/Player.cs:671")
    }
    /// Physics base
    fn dispose(&self) {
        physics::base_dispose(self)
    }
    /// Physics base
    fn get_collide_point(&self) -> Point {
        physics::base_get_collide_point(self)
    }
    /// C#: Phy/Object/Player.cs:2105 (override)
    fn prepare_new_turn(&self) {
        todo!("C#: Phy/Object/Player.cs:2105")
    }
    /// Physics base
    fn set_map(&self, map: Option<&Rc<Map>>) {
        physics::base_set_map(self, map)
    }
    /// C#: Phy/Object/Player.cs:2383 (override)
    fn set_xy(&self, x: i32, y: i32) {
        todo!("C#: Phy/Object/Player.cs:2383")
    }
    /// C#: Phy/Object/Player.cs:2681 (override)
    fn start_moving(&self) {
        todo!("C#: Phy/Object/Player.cs:2681")
    }
    /// Physics base
    fn stop_moving(&self) {
        physics::base_stop_moving(self)
    }
}

impl LivingObj for Player {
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
    /// base: living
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
    /// base: living
    fn on_heal(&self, blood: i32) {
        living::base_on_heal(self, blood)
    }
    /// base: living
    fn on_die(&self) {
        living::base_on_die(self)
    }
    /// C#: Phy/Object/Player.cs:1901 (override)
    fn on_after_killing_living(&self, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: Phy/Object/Player.cs:1901")
    }
    /// base: living
    fn on_after_taked_bomb(&self) {
        living::base_on_after_taked_bomb(self)
    }
    /// base: living
    fn on_before_taked_bomb(&self) {
        living::base_on_before_taked_bomb(self)
    }
    /// base: living
    fn on_after_taked_frozen(&self) {
        living::base_on_after_taked_frozen(self)
    }
    /// base: living
    fn on_after_take_damage(&self, source: &Rc<dyn LivingObj>) {
        living::base_on_after_take_damage(self, source)
    }
    /// base: living
    fn pick_phy(&self, phy: &Rc<dyn PhysicalObject>) {
        living::base_pick_phy(self, phy)
    }
    /// C#: Phy/Object/Player.cs:2099 (override)
    fn pick_box(&self, box_: &Rc<GameBox>) {
        todo!("C#: Phy/Object/Player.cs:2099")
    }
    /// C#: Phy/Object/Player.cs:2149 (override)
    fn prepare_self_turn(&self) {
        todo!("C#: Phy/Object/Player.cs:2149")
    }
    /// base: living
    fn reduced_blood(&self, value: i32) -> i32 {
        living::base_reduced_blood(self, value)
    }
    /// C#: Phy/Object/Player.cs:2208 (override)
    fn reset(&self) {
        todo!("C#: Phy/Object/Player.cs:2208")
    }
    /// base: living
    fn pet_take_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_pet_take_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// base: living
    fn pet_share_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_pet_share_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// C#: Phy/Object/Player.cs:2868 (override)
    fn speed_mult_x(&self, value: i32) {
        todo!("C#: Phy/Object/Player.cs:2868")
    }
    /// base: living
    fn on_die_by_bomb(&self) {
        living::base_on_die_by_bomb(self)
    }
    /// C#: Phy/Object/Player.cs:2627 (override)
    fn start_attacking(&self) {
        todo!("C#: Phy/Object/Player.cs:2627")
    }
    /// C#: Phy/Object/Player.cs:2707 (override)
    fn start_moving_delay(&self, delay: i32, speed: i32) {
        todo!("C#: Phy/Object/Player.cs:2707")
    }
    /// base: living
    fn stop_attacking(&self) {
        living::base_stop_attacking(self)
    }
    /// base: living
    fn before_taked_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        living::base_before_taked_damage(self, source, damage_amount, critical_amount)
    }
    /// C#: Phy/Object/Player.cs:2736 (override)
    fn take_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        todo!("C#: Phy/Object/Player.cs:2736")
    }
    /// base: living
    fn share_damage(&self, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32, msg: &str) -> bool {
        living::base_share_damage(self, source, damage_amount, critical_amount, msg)
    }
    /// base: living
    fn remove_blood(&self, value: i32) -> i32 {
        living::base_remove_blood(self, value)
    }
    /// base: living
    fn on_die_new_method(&self) {
        living::base_on_die_new_method(self)
    }
}

impl TurnedLivingObj for Player {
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
    /// C#: Phy/Object/Player.cs:2549 (override)
    fn skip(&self, spend_time: i32) {
        todo!("C#: Phy/Object/Player.cs:2549")
    }
}


