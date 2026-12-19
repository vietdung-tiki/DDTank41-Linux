//! C#: Game.Logic/Phy/Object/Player.cs (class Player : TurnedLiving) -- skeleton (phase 2); see DESIGN.md.

use crate::prelude::*;

use crate::actions::fight_achievement_action::FightAchievementAction;
use crate::actions::ghost_move_action::GhostMoveAction;
use crate::actions::living_falling_action::LivingFallingAction;
use crate::actions::player_speed_mult_action::PlayerSpeedMultAction;
use crate::card_effect::effects::{
    ant_cave_effect::AntCaveEffect, divine_effect::DivineEffect, evil_tribe3_effect::EvilTribe3Effect,
    evil_tribe5_effect::EvilTribe5Effect, five_god_soldier2_effect::FiveGodSoldier2Effect,
    five_god_soldier5_effect::FiveGodSoldier5Effect, four_artifacts2_effect::FourArtifacts2Effect,
    four_artifacts4_effect::FourArtifacts4Effect, goblin2_effect::Goblin2Effect, goblin4_effect::Goblin4Effect,
    goblin5_effect::Goblin5Effect, gulu_kingdom2_effect::GuluKingdom2Effect, gulu_kingdom4_effect::GuluKingdom4Effect,
    gulu_sports_meeting2_effect::GuluSportsMeeting2Effect, gulu_sports_meeting4_effect::GuluSportsMeeting4Effect,
    gulu_sports_meeting5_effect::GuluSportsMeeting5Effect, lucky_effect::LuckyEffect, pioneer_effect::PioneerEffect,
    run_run_chicken2_effect::RunRunChicken2Effect, run_run_chicken4_effect::RunRunChicken4Effect,
    shadow_devil2_effect::ShadowDevil2Effect, shadow_devil4_effect::ShadowDevil4Effect,
    time_vortex3_effect::TimeVortex3Effect, time_vortex5_effect::TimeVortex5Effect,
    warriors_arena3_effect::WarriorsArena3Effect, warriors_arena5_effect::WarriorsArena5Effect,
    weapon_master_effect::WeaponMasterEffect,
};
use crate::effects::{
    add_agility_effect::AddAgilityEffect, add_attack_effect::AddAttackEffect, add_blood_effect::AddBloodEffect,
    add_bomb_equip_effect::AddBombEquipEffect, add_damage_effect::AddDamageEffect,
    add_dander_equip_effect::AddDanderEquipEffect, add_defence_effect::AddDefenceEffect,
    add_guard_equip_effect::AddGuardEquipEffect, add_lucky_effect::AddLuckyEffect,
    add_turn_equip_effect::AddTurnEquipEffect, armor_piercer_equip_effect::ArmorPiercerEquipEffect,
    assimilate_blood_effect::AssimilateBloodEffect, assimilate_damage_effect::AssimilateDamageEffect,
    atom_bomb_equip_effect::AtomBombEquipEffect, avoid_damage_effect::AvoidDamageEffect,
    continue_reduce_blood_equip_effect::ContinueReduceBloodEquipEffect,
    continue_reduce_damage_equip_effect::ContinueReduceDamageEquipEffect, fatal_effect::FatalEffect,
    ice_fronze_equip_effect::IceFronzeEquipEffect, lock_direction_equip_effect::LockDirectionEquipEffect,
    make_critical_effect::MakeCriticalEffect, no_hole_equip_effect::NoHoleEquipEffect,
    recover_blood_effect::RecoverBloodEffect, reduce_damage_effect::ReduceDamageEffect,
    reduce_strength_equip_effect::ReduceStrengthEquipEffect, reflex_damage_equip_effect::ReflexDamageEquipEffect,
    seal_equip_effect::SealEquipEffect,
};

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

/// C# `int.Parse(s)` / `Convert.ToInt32(s)`: leading/trailing white space allowed, otherwise a
/// FormatException/OverflowException (panic).
fn parse_int(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap_or_else(|_| panic!("FormatException: '{}'", s))
}

/// C#: Player.cs:116 AllowedItems
fn allowed_items_init() -> Vec<i32> {
    vec![10009, 10010, 10011, 10012, 10018, 10021]
}

impl Player {
    /// `this` (strong).
    pub fn me(&self) -> Rc<Player> {
        self.me.upgrade().expect("Player dropped")
    }

    /// C#: Player.cs:414 `Player(IGamePlayer player, int id, BaseGame game, int team, int maxBlood)`.
    /// Build with Rc::new_cyclic (fields), then run the ctor body on the Rc (it starts effects with `this`).
    pub fn new(player: &Rc<dyn GamePlayer>, id: i32, game: &Rc<BaseGame>, team: i32, max_blood: i32) -> Rc<Player> {
        // `: base(id, game, team, "", "", maxBlood, 0, 1)` + field initialisers.
        let this = Rc::new_cyclic(|w: &Weak<Player>| {
            let me_l: Weak<dyn LivingObj> = w.clone();
            Player {
                me: w.clone(),
                tl: TurnedLivingData::new(me_l, id, game, team, "", "", max_blood, 0, 1),
                boss_card_count: Cell::new(0),
                can_take_out: Cell::new(0),
                deputy_weapon_res_count: Cell::new(0),
                finish_take_card: Cell::new(false),
                gain_gp: Cell::new(0),
                gain_offer: Cell::new(0),
                has_payment_take_card: Cell::new(false),
                item_fight_bag: RefCell::new(NetDict::new()),
                lock_direction: Cell::new(false),
                add_wound_ball_id: Cell::new(0),
                ball_count: Cell::new(0),
                can_get_prop: Cell::new(false),
                current_ball: Cell::new(None),
                change_specialball: Cell::new(0),
                deputy_weapon: RefCell::new(None),
                energy: Cell::new(0),
                fly_cool_down: Cell::new(0),
                healstone: RefCell::new(None),
                is_active: Cell::new(false),
                loading_process: Cell::new(0),
                main_ball_id: Cell::new(0),
                multi_ball_id: Cell::new(0),
                oldx: Cell::new(0),
                attack_information: Cell::new(false),
                defence_information: Cell::new(false),
                killed_punishment_offer: Cell::new(0),
                power_ratio: Cell::new(0),
                max_psychic: Cell::new(999),
                oldy: Cell::new(0),
                player: player.clone(),
                prop: Cell::new(0),
                shoot_count: Cell::new(0),
                sp_ball_id: Cell::new(0),
                temp_boxes: RefCell::new(Vec::new()),
                weapon: RefCell::new(None),
                ready: Cell::new(false),
                target_point: Cell::new(Point::EMPTY),
                total_all_cure: Cell::new(0),
                total_all_experience: Cell::new(0),
                total_all_hit_target_count: Cell::new(0),
                total_all_hurt: Cell::new(0),
                total_all_kill: Cell::new(0),
                total_all_score: Cell::new(0),
                total_all_shoot_count: Cell::new(0),
                limit_energy: Cell::new(false),
                can_fly: Cell::new(true),
                allowed_items: allowed_items_init(),
                pet: RefCell::new(None),
                pet_skill_cd: RefCell::new(NetDict::new()),
                pet_fight_property_info: RefCell::new(None),
                buffer_point: RefCell::new(None),
                move_speed: Cell::new(0),
                speed_multiplier: Cell::new(0.0),
                player_skip: Event::default(),
                useitem_count: Cell::new(0),
                isaddturnequip: Cell::new(false),
                player_config: RefCell::new(None),
                is_bomb_or_ignore_armor: Cell::new(0),
                after_player_shooted: Event::default(),
                before_bomb: Event::default(),
                before_player_shoot: Event::default(),
                collid_by_object: Event::default(),
                loading_completed: Event::default(),
                player_shoot_cure: Event::default(),
                player_begin_moving: Event::default(),
                player_buff_skill_pet: Event::default(),
                player_clear_buff_skill_pet: Event::default(),
                player_cure: Event::default(),
                player_guard: Event::default(),
                player_shoot: Event::default(),
                player_complete_shoot: Event::default(),
                player_any_shell_throw: Event::default(),
                player_use_second_weapon: Event::default(),
                mission_event_handle: Event::default(),
                player_before_reset: Event::default(),
                player_after_reset: Event::default(),
                player_after_buff_skill_pet: Event::default(),
                props_bloqueados: RefCell::new(Vec::new()),
            }
        });
        this.ctor_body(id, game);
        this
    }

    /// The statements of the C# constructor body (Player.cs:417-508).
    fn ctor_body(&self, id: i32, _game: &Rc<BaseGame>) {
        self.rect.set(Rectangle::new(-15, -20, 30, 30));
        *self.pet_skill_cd.borrow_mut() = NetDict::new();
        // m_player = player: set in the struct literal.
        self.player.set_game_player_id(id);
        self.can_get_prop.set(true);
        self.grade.set(self.player.player_character().grade.get());
        self.total_all_hurt.set(0);
        self.total_all_hit_target_count.set(0);
        self.total_all_shoot_count.set(0);
        self.total_all_kill.set(0);
        self.total_all_experience.set(0);
        self.total_all_score.set(0);
        self.total_all_cure.set(0);
        self.loading_process.set(0);
        self.set_change_special_ball(0);
        self.prop.set(0);
        if self.auto_boot() {
            self.set_vane_open(true);
        } else {
            self.set_vane_open(self.player.player_character().grade.get() >= 9);
        }

        *self.weapon.borrow_mut() = self.player.main_weapon();
        *self.deputy_weapon.borrow_mut() = self.player.second_weapon();
        *self.healstone.borrow_mut() = self.player.healstone();

        *self.pet.borrow_mut() = self.player.pet();

        // `if (game != null)`: `game` is a non-null reference here.
        {
            self.init_fight_buffer(&self.player.fight_buffs());
            if self.pet().is_some() {
                // C# fails here in Fighting (PetMgr never initialised: no game is created); Rust's
                // PetMgr finds nothing, so the pet has no skills and no fight-property bonus.
                //PetMP = 10;
                self.set_is_pet(true);
                let att = self.get_pet_base_att();
                self.pet_effects().pet_base_att.set(att);
                self.init_pet_skill_effect();
                *self.pet_fight_property_info.borrow_mut() = PetMgr::find_fight_property(self.player.player_character().evolution_grade.get());
            }
            self.temp_boxes.borrow_mut().clear();
            self.fly_cool_down.set(2);
            self.speed_multiplier.set(1.0);
            self.move_speed.set(2);
            *self.item_fight_bag.borrow_mut() = NetDict::new();

            self.player.set_game_id(id);
            self.is_active.set(true);

            self.set_block_turn(false);
            let dw = self.deputy_weapon();
            self.deputy_weapon_res_count.set(match &dw {
                None => 1,
                Some(d) => d.strengthen_level.get() + 1,
            });
            if let Some(weapon) = self.weapon() {
                let mut ball = BallConfigMgr::find_ball(weapon.template_id());
                if weapon.is_valid_gold_item() {
                    ball = BallConfigMgr::find_ball(weapon.gold_equip().expect("null: GoldEquip").template_id);
                }
                let ball = ball.expect("null: BallConfigInfo");
                self.main_ball_id.set(ball.common);
                self.sp_ball_id.set(ball.special);
                self.add_wound_ball_id.set(ball.common_add_wound);
                self.multi_ball_id.set(ball.common_multi_ball);
            }
            self.init_buffer(&self.player.equip_effect());
            let pc = self.player.player_character();
            self.energy.set((pc.agi_add_plus.get() + pc.agility.get()) / 30 + 240);
            self.useitem_count.set(0);
            self.max_blood.set(pc.hp.get());
            let fb = self.fight_buffers();
            if fb.consortion_add_max_blood.get() > 0 {
                self.max_blood.set(self.max_blood.get() + self.max_blood.get() * fb.consortion_add_max_blood.get() / 100);
            }
            self.max_blood.set(
                self.max_blood.get() + (pc.hp_add_plus.get() + fb.world_boss_hp.get() + fb.world_boss_hp_money_buff.get() + self.pet_effects().max_blood.get()),
            );
            self.can_fly.set(true);
            self.power_ratio.set(100);
            if !self.game().is_special_pve() {
                let fight_buff_by_type = self.get_fight_buff_by_type(BuffType::Agility);
                if fight_buff_by_type.is_some() && self.player.use_pay_buff(BuffType::Agility) {
                    *self.buffer_point.borrow_mut() = fight_buff_by_type;
                }
            }
            *self.props_bloqueados.borrow_mut() = Vec::new();
            self.is_bomb_or_ignore_armor.set(0);
            *self.player_config.borrow_mut() = Some(Rc::new(PlayerConfig::new()));
            self.isaddturnequip.set(false);
        }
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
    /// C#: Player.cs:339 property `IsAutoBot`: a bot, not a person (a matchmaking AutoBot or a dungeon ally bot).
    /// (`m_player?.PlayerCharacter != null` always holds in the port.)
    pub fn is_auto_bot(&self) -> bool { self.player_detail().player_character().is_auto_bot.get() }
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

    /// `m_currentBall` dereferenced (NullReferenceException when null).
    fn cur_ball(&self) -> &'static BallInfo {
        self.current_ball.get().expect("null: m_currentBall")
    }
    /// `m_map` dereferenced.
    fn map_rc(&self) -> Rc<Map> {
        self.phys().map().expect("null: m_map")
    }

    /// C#: Phy/Object/Player.cs:189 property `SpeedMult` (get)
    pub fn speed_mult(&self) -> f64 {
        self.speed_multiplier.get()
    }
    /// C#: Phy/Object/Player.cs:189 property `SpeedMult` (set)
    pub fn set_speed_mult(&self, value: f64) {
        self.speed_multiplier.set(value / LivingObj::step_x(self) as f64);
    }
    /// C#: Phy/Object/Player.cs:201 property `StepX` (get)
    pub fn step_x(&self) -> i32 {
        cast::to_i32(LivingObj::step_x(self) as f64 * self.speed_multiplier.get())
    }
    /// C#: Phy/Object/Player.cs:203 property `StepY` (get)
    pub fn step_y(&self) -> i32 {
        cast::to_i32(LivingObj::step_y(self) as f64 * self.speed_multiplier.get())
    }
    /// C#: Phy/Object/Player.cs:205 property `BallCount` (get)
    pub fn ball_count(&self) -> i32 {
        self.ball_count.get()
    }
    /// C#: Phy/Object/Player.cs:205 property `BallCount` (set)
    pub fn set_ball_count(&self, value: i32) {
        if self.ball_count.get() != value {
            self.ball_count.set(value);
        }
    }
    /// C#: Phy/Object/Player.cs:220 property `CanGetProp` (get)
    pub fn can_get_prop(&self) -> bool {
        self.can_get_prop.get()
    }
    /// C#: Phy/Object/Player.cs:220 property `CanGetProp` (set)
    pub fn set_can_get_prop(&self, value: bool) {
        if self.can_get_prop.get() != value {
            self.can_get_prop.set(value);
        }
    }
    /// C#: Phy/Object/Player.cs:279 property `IsSpecialSkill` (get)
    pub fn is_special_skill(&self) -> bool {
        self.cur_ball().id == self.sp_ball_id.get()
    }
    /// C#: Phy/Object/Player.cs:281 property `LoadingProcess` (get)
    pub fn loading_process(&self) -> i32 {
        self.loading_process.get()
    }
    /// C#: Phy/Object/Player.cs:281 property `LoadingProcess` (set)
    pub fn set_loading_process(&self, value: i32) {
        if self.loading_process.get() != value {
            self.loading_process.set(value);
            if self.loading_process.get() >= 100 {
                self.on_loading_completed();
            }
        }
    }
    /// C#: Phy/Object/Player.cs:350 property `ShootCount` (get)
    pub fn shoot_count(&self) -> i32 {
        self.shoot_count.get()
    }
    /// C#: Phy/Object/Player.cs:350 property `ShootCount` (set)
    pub fn set_shoot_count(&self, value: i32) {
        if self.shoot_count.get() != value {
            self.shoot_count.set(value);
            self.game().send_game_update_shoot_count(&self.me());
        }
    }
    /// C#: Phy/Object/Player.cs:167
    pub fn on_player_skip(&self) {
        self.player_skip.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:511
    pub fn get_pet_base_att(&self) -> i32 {
        let r = try_catch(|| -> i32 {
            let skill_equip = self.pet().expect("null: m_pet").skill_equip.borrow().clone();
            let skill_array: Vec<&str> = skill_equip.split('|').collect();
            for s in skill_array.iter() {
                let skill_id = parse_int(s.split(',').next().unwrap());
                let new_ball = PetMgr::find_pet_skill(skill_id);
                if let Some(nb) = new_ball {
                    if nb.damage > 0 {
                        return nb.damage;
                    }
                }
            }
            0
        });
        match r {
            Some(v) => v,
            None => {
                println!("______________GetPetBaseAtt ERROR______________");
                println!("_______________________________________________");
                0
            }
        }
    }
    /// C#: Phy/Object/Player.cs:537
    pub fn can_use_item(&self, item: &'static ItemTemplateInfo) -> bool {
        if self.cur_ball().is_special() && !self.allowed_items.contains(&item.template_id) {
            return false;
        }
        if self.energy.get() < item.property4 {
            return false;
        }
        if !self.is_attacking() {
            if !self.is_living() && self.team() == self.game().current_living().expect("null: CurrentLiving").living().team() {
                return self.is_active();
            }
            return false;
        }
        if self.props_bloqueados.borrow().contains(&item.template_id) {
            return false;
        }
        true
    }
    /// C#: Phy/Object/Player.cs:562
    pub fn can_use_item_place(&self, item: &'static ItemTemplateInfo, place: i32) -> bool {
        if self.cur_ball().is_special() && !self.allowed_items.contains(&item.template_id) {
            return false;
        }
        if !self.is_living() && place == -1 {
            return self.psychic() >= item.property7;
        }
        if !self.is_living() && place != -1 && self.team() == self.game().current_living().expect("null: CurrentLiving").living().team() {
            return true;
        }
        if self.energy.get() < item.property4 {
            return false;
        }
        if !self.is_attacking() {
            if !self.is_living() && self.team() == self.game().current_living().expect("null: CurrentLiving").living().team() {
                return self.is_active();
            }
            return false;
        }
        true
    }
    /// C#: Phy/Object/Player.cs:591
    pub fn capnhatstate(&self, loai1: &str, loai2: &str) {
        self.game().capnhattrangthai(&self.me_living(), loai1, loai2);
    }
    /// C#: Phy/Object/Player.cs:605
    pub fn check_can_use_item(&self, item: &'static ItemTemplateInfo) -> bool {
        {
            let bag = self.item_fight_bag.borrow();
            match item.template_id {
                10001 => {
                    if !bag.contains_key(&10003) || !bag.contains_key(&10002) {
                        if bag.contains_key(&10001) && *bag.get(&10001).unwrap() >= 2 {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                10002 => {
                    if !bag.contains_key(&10003) || !bag.contains_key(&10001) {
                        if bag.contains_key(&10002) && *bag.get(&10002).unwrap() >= 2 {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                10003 => {
                    if !bag.contains_key(&10024) && !bag.contains_key(&10025) {
                        if bag.contains_key(&10001) && bag.contains_key(&10002) {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                10025 => {
                    if bag.contains_key(&10003) || bag.contains_key(&10024) {
                        return false;
                    }
                }
                _ => {}
            }
        }
        let mut bag = self.item_fight_bag.borrow_mut();
        if !bag.contains_key(&item.template_id) {
            bag.insert(item.template_id, 1);
        } else {
            *bag.get_mut(&item.template_id).unwrap() += 1;
        }
        true
    }
    /// C#: Phy/Object/Player.cs:657
    pub fn check_shoot_point(&self, x: i32, y: i32) -> bool {
        let _ = (x, y);
        true
    }
    /// C#: Phy/Object/Player.cs:662
    pub fn dead_link(&self) {
        self.is_active.set(false);
        if self.is_living() {
            self.die();
        }
    }
    /// C#: Phy/Object/Player.cs:680
    pub fn init_buffer(&self, equped_effect: &[i32]) {
        let me = self.me_living();
        for index in 0..equped_effect.len() {
            let t = ItemMgr::find_item_template(equped_effect[index]).expect("null: ItemTemplateInfo");
            let (p4, p5) = (t.property4, t.property5);
            match t.property3 {
                1 => { AddAttackEffect::new(p4, p5).start(&me); }
                2 => { AddDefenceEffect::new(p4, p5).start(&me); }
                3 => { AddAgilityEffect::new(p4, p5).start(&me); }
                4 => { AddLuckyEffect::new(p4, p5).start(&me); }
                5 => { AddDamageEffect::new(p4, p5).start(&me); }
                6 => { ReduceDamageEffect::new(p4, p5).start(&me); }
                7 => { AddBloodEffect::new(p4, p5).start(&me); }
                8 => { FatalEffect::new(p4, p5).start(&me); }
                9 => { IceFronzeEquipEffect::new(p4, p5).start(&me); }
                10 => { NoHoleEquipEffect::new(p4, p5).start(&me); }
                11 => { AtomBombEquipEffect::new(p4, p5).start(&me); }
                12 => { ArmorPiercerEquipEffect::new(p4, p5).start(&me); }
                13 => { AvoidDamageEffect::new(p4, p5).start(&me); }
                14 => { MakeCriticalEffect::new(p4, p5).start(&me); }
                15 => { AssimilateDamageEffect::new(p4, p5).start(&me); }
                16 => { AssimilateBloodEffect::new(p4, p5).start(&me); }
                17 => { SealEquipEffect::new(p4, p5).start(&me); }
                18 => { AddTurnEquipEffect::new(p4, p5, t.template_id).start(&me); }
                19 => { AddDanderEquipEffect::new(p4, p5).start(&me); }
                20 => { ReflexDamageEquipEffect::new(p4, p5).start(&me); }
                21 => { ReduceStrengthEquipEffect::new(p4, p5).start(&me); }
                22 => { ContinueReduceBloodEquipEffect::new(p4, p5).start(&me); }
                23 => { LockDirectionEquipEffect::new(p4, p5).start(&me); }
                24 => { AddBombEquipEffect::new(p4, p5).start(&me); }
                25 => { ContinueReduceDamageEquipEffect::new(p4, p5).start(&me); }
                26 => { RecoverBloodEffect::new(p4, p5).start(&me); }
                _ => {}
            }
        }
    }
    /// C#: Phy/Object/Player.cs:769
    /// Pet effect classes are not ported (Road port): every case that constructs one is a `todo!`.
    /// In Fighting `FindPetSkill` finds nothing (see `ctor_body`), so no effect is built.
    pub fn init_pet_skill_effect(&self) {
        let pet = self.pet().expect("null: m_pet");
        let skill_equip = pet.skill_equip.borrow().clone();
        let list_skills: Vec<&str> = skill_equip.split('|').collect();
        for skill in list_skills {
            let skill_id = parse_int(skill.split(',').next().unwrap());
            let skill_info = match PetMgr::find_pet_skill(skill_id) {
                None => continue,
                Some(s) => s,
            };
            let element_ids: Vec<String> = skill_info.element_i_ds.split(',').map(|s| s.to_string()).collect();
            let _cold_down = skill_info.cold_down;
            let _probability = skill_info.probability;
            let _delay = skill_info.delay;
            let _game_type = skill_info.game_type;
            if !self.pet_skill_cd.borrow().contains_key(&skill_id) {
                self.pet_skill_cd.borrow_mut().insert(skill_id, skill_info.clone());
            }
            for element in element_ids.iter() {
                if element.is_empty() {
                    continue;
                }
                // Every effect is built as `new XXX(coldDown, probability, gameType, skillId, delay, element)` (a
                // few pass a fixed element id) and `.Start(this)`.
                match element.as_str() {
                    "1017" => todo!("pet effect AE1017 (Road port)"),
                    "1021" => todo!("pet effect AE1021 (Road port)"),
                    "1038" => todo!("pet effect AE1038 (Road port)"),
                    "1082" => todo!("pet effect AE1082 (Road port)"),
                    "1138" => todo!("pet effect AE1138 (Road port)"),
                    "1325" => todo!("pet effect PE1325 (Road port)"),
                    "1326" => todo!("pet effect PE1326 (Road port)"),
                    "1327" => todo!("pet effect PE1327 (Road port)"),
                    "1328" => todo!("pet effect AE1328 (Road port)"),
                    "1329" => todo!("pet effect AE1329 (Road port)"),
                    "1330" => todo!("pet effect AE1330 (Road port)"),
                    "1331" => todo!("pet effect AE1331 (Road port)"),
                    "1332" => todo!("pet effect AE1332 (Road port)"),
                    "1333" => todo!("pet effect AE1333 (Road port)"),
                    "1334" => todo!("pet effect AE1334 (Road port)"),
                    "1336" => todo!("pet effect AE1336 (Road port)"),
                    "1337" => todo!("pet effect AE1337 (Road port)"),
                    "1338" => todo!("pet effect AE1339 (Road port)"),
                    "1340" => todo!("pet effect PE1340 (Road port)"),
                    "1341" => todo!("pet effect PE1341 (Road port)"),
                    "1342" => todo!("pet effect AE1342 (Road port)"),
                    "1343" => todo!("pet effect AE1343 (Road port)"),
                    "1344" => todo!("pet effect AE1344 (Road port)"),
                    "1346" => todo!("pet effect AE1346 (Road port)"),
                    "1347" => todo!("pet effect AE1347 (Road port)"),
                    "1345" => todo!("pet effect AE1345 (Road port)"),
                    "1348" => todo!("pet effect AE1349, AE1350 (Road port)"),
                    "1355" => todo!("pet effect PE1355 (Road port)"),
                    "1357" => todo!("pet effect PE1357 (Road port)"),
                    "1032" => todo!("pet effect AE1445 (Road port)"),
                    "1033" => todo!("pet effect AE1445 (Road port)"),
                    "1034" => todo!("pet effect AE1446 (Road port)"),
                    "1039" => todo!("pet effect AE1039 (Road port)"),
                    "1067" => todo!("pet effect AE1067 (Road port)"),
                    "1068" => todo!("pet effect AE1068 (Road port)"),
                    "1117" => todo!("pet effect AE1117 (Road port)"),
                    "1133" => todo!("pet effect AE1133 (Road port)"),
                    "1134" => todo!("pet effect AE1134 (Road port)"),
                    "1136" => todo!("pet effect AE1136 (Road port)"),
                    "1137" => todo!("pet effect PE1137 (Road port)"),
                    "1439" => todo!("pet effect AE1439 (Road port)"),
                    "1440" => todo!("pet effect AE1440 (Road port)"),
                    "1441" => todo!("pet effect AE1441 (Road port)"),
                    "1442" => todo!("pet effect AE1442 (Road port)"),
                    "1443" => todo!("pet effect AE1443 (Road port)"),
                    "1444" => todo!("pet effect AE1444 (Road port)"),
                    "1457" => todo!("pet effect PE1457 (Road port)"),
                    "1449" => todo!("pet effect PE1449 (Road port)"),
                    "1450" => todo!("pet effect PE1450 (Road port)"),
                    "1451" => todo!("pet effect PE1451 (Road port)"),
                    "1452" => todo!("pet effect PE1452 (Road port)"),
                    "1455" => todo!("pet effect AE1455 (Road port)"),
                    "1456" => todo!("pet effect AE1456 (Road port)"),
                    "1459" => todo!("pet effect PE1459 (Road port)"),
                    "1460" => todo!("pet effect PE1460 (Road port)"),
                    "1022" => todo!("pet effect AE1022 (Road port)"),
                    "1023" => todo!("pet effect AE1023 (Road port)"),
                    "1024" => todo!("pet effect AE1024 (Road port)"),
                    "1025" => todo!("pet effect AE1025 (Road port)"),
                    "1040" => todo!("pet effect AE1040 (Road port)"),
                    "1041" => todo!("pet effect AE1041 (Road port)"),
                    "1042" => todo!("pet effect AE1042 (Road port)"),
                    "1056" => todo!("pet effect AE1056 (Road port)"),
                    "1057" => todo!("pet effect AE1057 (Road port)"),
                    "1074" => todo!("pet effect PE1074 (Road port)"),
                    "1075" => todo!("pet effect PE1075 (Road port)"),
                    "1078" => todo!("pet effect PE1078 (Road port)"),
                    "1079" => todo!("pet effect PE1079 (Road port)"),
                    "1092" => todo!("pet effect AE1092 (Road port)"),
                    "1093" => todo!("pet effect AE1093 (Road port)"),
                    "1094" => todo!("pet effect AE1094 (Road port)"),
                    "1095" => todo!("pet effect AE1095 (Road port)"),
                    "1096" => todo!("pet effect AE1096 (Road port)"),
                    "1097" => todo!("pet effect AE1097 (Road port)"),
                    "1098" => todo!("pet effect AE1098 (Road port)"),
                    "1099" => todo!("pet effect AE1099 (Road port)"),
                    "1100" => todo!("pet effect AE1100 (Road port)"),
                    "1101" => todo!("pet effect AE1101 (Road port)"),
                    "1107" => todo!("pet effect PE1107 (Road port)"),
                    "1109" => todo!("pet effect PE1110 (Road port)"),
                    "1122" => todo!("pet effect PE1122 (Road port)"),
                    "1123" => todo!("pet effect PE1123 (Road port)"),
                    "1124" => todo!("pet effect PE1124 (Road port)"),
                    "1139" => todo!("pet effect PE1139 (Road port)"),
                    "1149" => todo!("pet effect PE1149 (Road port)"),
                    "1150" => todo!("pet effect AE1150 (Road port)"),
                    "1151" => todo!("pet effect AE1151 (Road port)"),
                    "1152" => todo!("pet effect AE1152 (Road port)"),
                    "1153" => todo!("pet effect AE1153 (Road port)"),
                    "1154" => todo!("pet effect AE1154 (Road port)"),
                    "1155" => todo!("pet effect AE1155 (Road port)"),
                    "1156" => todo!("pet effect AE1156 (Road port)"),
                    "1161" => todo!("pet effect AE1161 (Road port)"),
                    "1162" => todo!("pet effect AE1162 (Road port)"),
                    "1163" => todo!("pet effect PE1163 (Road port)"),
                    "1164" => todo!("pet effect PE1164 (Road port)"),
                    "1165" => todo!("pet effect PE1165 (Road port)"),
                    "1166" => todo!("pet effect PE1166 (Road port)"),
                    "1170" => todo!("pet effect AE1170 (Road port)"),
                    "1171" => todo!("pet effect AE1171 (Road port)"),
                    "1172" => todo!("pet effect AE1172 (Road port)"),
                    "1173" => todo!("pet effect AE1173 (Road port)"),
                    "1174" => todo!("pet effect AE1174 (Road port)"),
                    "1175" => todo!("pet effect AE1175 (Road port)"),
                    "1176" => todo!("pet effect AE1176 (Road port)"),
                    "1177" => todo!("pet effect AE1177 (Road port)"),
                    "1322" => todo!("pet effect PE1322 (Road port)"),
                    "1323" => todo!("pet effect AE1323 (Road port)"),
                    "1324" => todo!("pet effect AE1324 (Road port)"),
                    "1358" => todo!("pet effect AE1358 (Road port)"),
                    "1359" => todo!("pet effect AE1359 (Road port)"),
                    "1360" => todo!("pet effect AE1360 (Road port)"),
                    "1361" => todo!("pet effect AE1361 (Road port)"),
                    "1362" => todo!("pet effect AE1362 (Road port)"),
                    "1363" => todo!("pet effect AE1363 (Road port)"),
                    "1364" => todo!("pet effect AE1364 (Road port)"),
                    "1365" => todo!("pet effect AE1365 (Road port)"),
                    "1366" => todo!("pet effect AE1366 (Road port)"),
                    "1367" => todo!("pet effect AE1367 (Road port)"),
                    "1368" => todo!("pet effect PE1368 (Road port)"),
                    "1369" => todo!("pet effect PE1369 (Road port)"),
                    "1372" => todo!("pet effect PE1372 (Road port)"),
                    "1373" => todo!("pet effect PE1373 (Road port)"),
                    "1374" => todo!("pet effect AE1374 (Road port)"),
                    "1375" => todo!("pet effect AE1375 (Road port)"),
                    "1376" => todo!("pet effect PE1376 (Road port)"),
                    "1178" => todo!("pet effect AE1178 (Road port)"),
                    "1179" => todo!("pet effect AE1179 (Road port)"),
                    "1180" => todo!("pet effect AE1180 (Road port)"),
                    "1181" => todo!("pet effect AE1181 (Road port)"),
                    "1182" => todo!("pet effect AE1182 (Road port)"),
                    "1183" => todo!("pet effect AE1183 (Road port)"),
                    "1184" => todo!("pet effect AE1184 (Road port)"),
                    "1185" => todo!("pet effect AE1185 (Road port)"),
                    "1186" => todo!("pet effect AE1186 (Road port)"),
                    "1187" => todo!("pet effect AE1187 (Road port)"),
                    "1188" => todo!("pet effect AE1189 (Road port)"),
                    "1190" => todo!("pet effect PE1190 (Road port)"),
                    "1191" => todo!("pet effect PE1191 (Road port)"),
                    "1192" => todo!("pet effect PE1192 (Road port)"),
                    "1193" => todo!("pet effect PE1193 (Road port)"),
                    "1194" => todo!("pet effect AE1194 (Road port)"),
                    "1195" => todo!("pet effect AE1195 (Road port)"),
                    "1196" => todo!("pet effect AE1196 (Road port)"),
                    "1197" => todo!("pet effect AE1197 (Road port)"),
                    "1198" => todo!("pet effect AE1198 (Road port)"),
                    "1199" => todo!("pet effect AE1199 (Road port)"),
                    "1200" => todo!("pet effect PE1200 (Road port)"),
                    "1224" => todo!("pet effect AE1224 (Road port)"),
                    "1225" => todo!("pet effect AE1225 (Road port)"),
                    "1201" => todo!("pet effect AE1201 (Road port)"),
                    "1202" => todo!("pet effect AE1202 (Road port)"),
                    "1203" => todo!("pet effect AE1203 (Road port)"),
                    "1204" => todo!("pet effect AE1204 (Road port)"),
                    "1205" => todo!("pet effect AE1205 (Road port)"),
                    "1206" => todo!("pet effect AE1206 (Road port)"),
                    "1207" => todo!("pet effect AE1207 (Road port)"),
                    "1208" => todo!("pet effect AE1208 (Road port)"),
                    "1209" => todo!("pet effect AE1209 (Road port)"),
                    "1210" => todo!("pet effect AE1210 (Road port)"),
                    "1211" => todo!("pet effect AE1211 (Road port)"),
                    "1212" => todo!("pet effect AE1212 (Road port)"),
                    "1213" => todo!("pet effect AE1213 (Road port)"),
                    "1214" => todo!("pet effect PE1214 (Road port)"),
                    "1215" => todo!("pet effect PE1215 (Road port)"),
                    "1216" => todo!("pet effect PE1216 (Road port)"),
                    "1217" => todo!("pet effect PE1217 (Road port)"),
                    "1218" | "1219" => {} // C#: empty case
                    "1220" => todo!("pet effect AE1220 (Road port)"),
                    "1221" => todo!("pet effect AE1221 (Road port)"),
                    "1222" => todo!("pet effect AE1222 (Road port)"),
                    "1223" => todo!("pet effect PE1223 (Road port)"),
                    "1226" => todo!("pet effect AE1226 (Road port)"),
                    "1227" => todo!("pet effect AE1227 (Road port)"),
                    "1036" => todo!("pet effect AE1036 (Road port)"),
                    "1418" => todo!("pet effect AE1418 (Road port)"),
                    "1419" => todo!("pet effect AE1419 (Road port)"),
                    "1421" => todo!("pet effect AE1421 (Road port)"),
                    "1422" => todo!("pet effect PE1422 (Road port)"),
                    "1423" => todo!("pet effect PE1423 (Road port)"),
                    "1424" => todo!("pet effect PE1424 (Road port)"),
                    "1425" => todo!("pet effect PE1425 (Road port)"),
                    "1426" => todo!("pet effect AE1426 (Road port)"),
                    "1427" => todo!("pet effect AE1427 (Road port)"),
                    "1428" => todo!("pet effect PE1428 (Road port)"),
                    "1429" => todo!("pet effect PE1429 (Road port)"),
                    "1430" => todo!("pet effect PE1430 (Road port)"),
                    "1431" => todo!("pet effect PE1431 (Road port)"),
                    "1432" => todo!("pet effect AE1432 (Road port)"),
                    "1433" => todo!("pet effect AE1433 (Road port)"),
                    "1435" => todo!("pet effect PE1435 (Road port)"),
                    "1436" => todo!("pet effect AE1436 (Road port)"),
                    "2436" => todo!("pet effect AE1436 (Road port)"),
                    "2438" => todo!("pet effect PE2438 (Road port)"),
                    "1542" => {} // C#: empty case
                    "1543" => {} // C#: empty case
                    "1544" => {} // C#: empty case
                    _ => {
                        println!("Not Found element: {}, Pet name: {}", element, pet.name.borrow());
                    }
                }
            }
        }
    }
    /// C#: Phy/Object/Player.cs:1422
    pub fn init_fight_buffer(&self, buffers: &[Rc<BufferInfo>]) {
        for info in buffers {
            let fb = self.fight_buffers();
            let v = info.value.get();
            match info.type_.get() {
                101 => fb.consortion_add_blood_gun_count.set(v),
                102 => fb.consortion_add_damage.set(v),
                103 => fb.consortion_add_critical.set(v),
                104 => fb.consortion_add_max_blood.set(v),
                105 => fb.consortion_add_property.set(v),
                106 => fb.consortion_reduce_energy_use.set(v),
                107 => fb.consortion_add_energy.set(v),
                108 => fb.consortion_add_effect_turn.set(v),
                109 => fb.consortion_add_offer_rate.set(v),
                110 => fb.consortion_add_percent_gold_or_gp.set(v),
                111 => fb.consortion_add_spell_count.set(v),
                112 => fb.consortion_reduce_dander.set(v),
                400 => fb.world_boss_hp.set(v),
                401 => fb.world_boss_attrack.set(v),
                402 => fb.world_boss_hp_money_buff.set(v),
                403 => fb.world_boss_attrack_money_buff.set(v),
                404 => fb.world_boss_metal_slug.set(v),
                405 => fb.world_boss_ancient_blessings.set(v),
                406 => fb.world_boss_add_damage.set(v),
                _ => {}
            }
        }
    }
    /// C#: Phy/Object/Player.cs:1489 (private)
    pub fn check_condition(&self, condition: i32) -> bool {
        let game = self.game();
        if game.is_pve_game() {
            // C#: `pve.Info.ID` (null Info throws)
            let id = game.info().unwrap_or_else(|| panic!("NullReferenceException: PVEGame.Info")).id;
            if id == 1 && (condition == 2 || condition == 3) {
                return true;
            }
            if id == 2 && condition == 8 {
                return true;
            }
            if id == 3 && (condition == 9 || condition == 10) {
                return true;
            }
            if id == 4 && (condition == 4 || condition == 5) {
                return true;
            }
            if id == 5 && (condition == 11 || condition == 12 || condition == 13) {
                return true;
            }
            if id == 6 && (condition == 5 || condition == 16 || condition == 17) {
                return true;
            }
            if id == 7 && (condition == 14 || condition == 15) {
                return true;
            }
            if id == 11 && (condition == 7 || condition == 20) {
                return true;
            }
            if id == 13 && (condition == 8 || condition == 21) {
                return true;
            }
        }
        game.is_pvp_game()
    }
    /// C#: Phy/Object/Player.cs:1534
    pub fn init_card_buffer(&self, cards: &[i32]) {
        let mut min_lv = 30;
        for &card in cards {
            if card < 1100 {
                min_lv = card - 1000;
            }
        }
        let mut index_val = 0;
        if min_lv >= 10 {
            index_val = 1;
        }
        if min_lv >= 20 {
            index_val = 2;
        }
        if min_lv >= 30 {
            index_val = 3;
        }
        let groups = CardBuffMgr::get_all_card();
        // C# quirk kept: `buffs` keeps the list of the last group after the loop and the switch below
        // reads it. C# `FindCardBuffs` returns null for an unknown id (then `continue`); the Rust
        // signature returns a Vec, so "null" and "empty" cannot be told apart (an empty Vec makes the
        // loops below no-ops where C# would throw for case 5).
        let mut buffs: Vec<&'static CardBuffInfo> = Vec::new();
        let mut counter;
        let mut final_buff: Option<&'static CardBuffInfo> = None;
        let mut msg = String::new();
        let keys: Vec<i32> = groups.keys().cloned().collect();
        for key in keys {
            counter = 0;
            for card2 in groups.get(&key).expect("KeyNotFound").iter() {
                for &id in cards {
                    if id == card2.template_id {
                        counter += 1;
                    }
                }
            }
            buffs = CardBuffMgr::find_card_buffs(key);
            for buff5 in buffs.iter() {
                if counter >= buff5.condition {
                    let card_notice = CardBuffMgr::find_card(key);
                    if let Some(cn) = card_notice {
                        if self.check_condition(buff5.properties_dscrip_id) {
                            msg = format!("Kích hoạt <{}> hiệu ứng {} thẻ!", cn.name, buff5.condition);
                            final_buff = Some(buff5);
                        }
                    }
                }
            }
        }
        let final_buff = match final_buff {
            None => return,
            Some(f) => f,
        };
        let me = self.me_living();
        match final_buff.card_id {
            1 => {
                AntCaveEffect::new(index_val, final_buff).start(&me);
            }
            2 => {
                if final_buff.condition >= 4 {
                    for &buff in buffs.iter() {
                        if buff.condition >= 4 {
                            GuluKingdom4Effect::new(index_val, buff).start(&me);
                        }
                        if buff.condition >= 2 {
                            GuluKingdom2Effect::new(index_val, buff).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 2 {
                    GuluKingdom2Effect::new(index_val, final_buff).start(&me);
                }
            }
            3 => {
                if final_buff.condition >= 5 {
                    for &buff2 in buffs.iter() {
                        if buff2.condition >= 5 {
                            EvilTribe5Effect::new(index_val, buff2).start(&me);
                        }
                        if buff2.condition >= 3 {
                            EvilTribe3Effect::new(index_val, buff2).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 3 {
                    EvilTribe3Effect::new(index_val, final_buff).start(&me);
                }
            }
            4 => {
                if final_buff.condition >= 4 {
                    for &buff3 in buffs.iter() {
                        if buff3.condition >= 4 {
                            ShadowDevil4Effect::new(index_val, buff3).start(&me);
                        }
                        if buff3.condition >= 2 {
                            ShadowDevil2Effect::new(index_val, buff3).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 2 {
                    ShadowDevil2Effect::new(index_val, final_buff).start(&me);
                }
            }
            5 => {
                if final_buff.condition >= 4 {
                    for &buff4 in buffs.iter() {
                        if buff4.condition >= 4 {
                            FourArtifacts4Effect::new(index_val, buff4).start(&me);
                        }
                        if buff4.condition >= 2 {
                            FourArtifacts2Effect::new(index_val, buff4).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 2 {
                    FourArtifacts2Effect::new(index_val, final_buff).start(&me);
                }
            }
            6 => {
                if final_buff.condition >= 5 {
                    for &buff7 in buffs.iter() {
                        if buff7.condition >= 5 {
                            Goblin5Effect::new(index_val, buff7).start(&me);
                        }
                        if buff7.condition >= 4 {
                            Goblin4Effect::new(index_val, buff7).start(&me);
                        }
                        if buff7.condition >= 2 {
                            Goblin2Effect::new(index_val, buff7).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 4 {
                    for &buff6 in buffs.iter() {
                        if buff6.condition >= 4 {
                            Goblin4Effect::new(index_val, buff6).start(&me);
                        }
                        if buff6.condition >= 2 {
                            Goblin2Effect::new(index_val, buff6).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 2 {
                    Goblin2Effect::new(index_val, final_buff).start(&me);
                }
            }
            7 => {
                if final_buff.condition >= 4 {
                    for &buff8 in buffs.iter() {
                        if buff8.condition >= 4 {
                            RunRunChicken4Effect::new(index_val, buff8).start(&me);
                        }
                        if buff8.condition >= 2 {
                            RunRunChicken2Effect::new(index_val, buff8).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 2 {
                    RunRunChicken2Effect::new(index_val, final_buff).start(&me);
                }
            }
            8 => {
                if final_buff.condition >= 5 {
                    for &buff10 in buffs.iter() {
                        if buff10.condition >= 5 {
                            GuluSportsMeeting5Effect::new(index_val, buff10).start(&me);
                        }
                        if buff10.condition >= 4 {
                            GuluSportsMeeting4Effect::new(index_val, buff10).start(&me);
                        }
                        if buff10.condition >= 2 {
                            GuluSportsMeeting2Effect::new(index_val, buff10).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 4 {
                    for &buff9 in buffs.iter() {
                        if buff9.condition >= 4 {
                            GuluSportsMeeting4Effect::new(index_val, buff9).start(&me);
                        }
                        if buff9.condition >= 2 {
                            GuluSportsMeeting2Effect::new(index_val, buff9).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 2 {
                    GuluSportsMeeting2Effect::new(index_val, final_buff).start(&me);
                }
            }
            9 => {
                if final_buff.condition >= 5 {
                    for &buff11 in buffs.iter() {
                        if buff11.condition >= 5 {
                            FiveGodSoldier5Effect::new(index_val, buff11).start(&me);
                        }
                        if buff11.condition >= 2 {
                            FiveGodSoldier2Effect::new(index_val, buff11).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 2 {
                    FiveGodSoldier2Effect::new(index_val, final_buff).start(&me);
                }
            }
            10 => {
                if final_buff.condition >= 5 {
                    for &buff12 in buffs.iter() {
                        if buff12.condition >= 5 {
                            TimeVortex5Effect::new(index_val, buff12).start(&me);
                        }
                        if buff12.condition >= 3 {
                            TimeVortex3Effect::new(index_val, buff12).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 3 {
                    TimeVortex3Effect::new(index_val, final_buff).start(&me);
                }
            }
            11 => {
                if final_buff.condition >= 5 {
                    for &buff13 in buffs.iter() {
                        if buff13.condition >= 5 {
                            WarriorsArena5Effect::new(index_val, buff13).start(&me);
                        }
                        if buff13.condition >= 3 {
                            WarriorsArena3Effect::new(index_val, buff13).start(&me);
                        }
                    }
                }
                if final_buff.condition >= 3 {
                    WarriorsArena3Effect::new(index_val, final_buff).start(&me);
                }
            }
            12 => {
                PioneerEffect::new(index_val, final_buff).start(&me);
            }
            13 => {
                WeaponMasterEffect::new(index_val, final_buff).start(&me);
            }
            14 => {
                DivineEffect::new(index_val, final_buff).start(&me);
            }
            15 => {
                LuckyEffect::new(index_val, final_buff).start(&me);
            }
            _ => {}
        }
        if !msg.is_empty() {
            // C#: PVEGame -> m_player.SendMessage, else PlayerDetail.SendMessage: the same object.
            self.player_detail().send_message(&msg);
        }
    }
    /// C#: Phy/Object/Player.cs:1865
    pub fn is_cure(&self) -> bool {
        matches!(
            self.weapon().expect("null: Weapon").template_id(),
            17000 | 17001 | 17002 | 17005 | 17007 | 17010 | 17100 | 17102
        )
    }
    /// C#: Phy/Object/Player.cs:1883
    pub fn calculate_player_offer(&self, player: &Rc<Player>) {
        let game = self.game();
        if game.room_type() == ERoomType::Match && (game.game_type() == EGameType::Guild || game.game_type() == EGameType::Free) && !player.is_living() {
            let mut rob_offer = if game.game_type() == EGameType::Guild {
                10
            } else if self.player_detail().player_character().consortia_id.get() == 0 || player.player_detail().player_character().consortia_id.get() == 0 {
                1
            } else {
                3
            };
            if rob_offer > player.player_detail().player_character().offer.get() {
                rob_offer = player.player_detail().player_character().offer.get();
            }
            rob_offer += self.total_hurt.get() / 2000;
            if rob_offer > 0 {
                self.gain_offer.set(self.gain_offer.get() + rob_offer);
                player.set_killed_punishment_offer(rob_offer);
            }
        }
    }
    /// C#: Phy/Object/Player.cs:1922 (protected)
    pub fn on_after_player_shoot(&self) {
        self.useitem_count.set(9999);
        self.after_player_shooted.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1931 (protected)
    pub fn on_before_player_shoot(&self) {
        self.before_player_shoot.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1939 (protected)
    pub fn on_collided_by_object(&self) {
        self.collid_by_object.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1947 (protected)
    pub fn on_loading_completed(&self) {
        self.loading_completed.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1955
    pub fn on_player_buff_skill_pet(&self) {
        self.player_buff_skill_pet.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1963
    pub fn on_player_clear_buff_skill_pet(&self) {
        self.player_clear_buff_skill_pet.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1971
    pub fn on_player_cure(&self) {
        self.player_cure.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1979
    pub fn on_player_guard(&self) {
        self.player_guard.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1987
    pub fn on_player_shoot_cure(&self) {
        self.player_shoot_cure.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:1995 (protected)
    pub fn on_player_moving(&self) {
        self.player_begin_moving.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2003
    pub fn on_player_shoot(&self) {
        self.player_shoot.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2011 (protected)
    pub fn on_player_complete_shoot(&self) {
        self.player_complete_shoot.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2019
    pub fn on_player_any_shell_throw(&self) {
        self.player_any_shell_throw.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2029
    pub fn on_player_after_buff_skill_pet(&self) {
        self.player_after_buff_skill_pet.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2034
    pub fn on_player_use_second_weapon(&self, type_: i32) {
        self.player_use_second_weapon.raise(&PlayerSecondWeaponArgs { player: self.me(), value: type_ });
    }
    /// C#: Phy/Object/Player.cs:2042
    pub fn on_player_before_reset(&self) {
        self.player_before_reset.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2047
    pub fn on_player_after_reset(&self) {
        self.player_after_reset.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2052
    pub fn open_box(&self, box_id: i32) {
        let mut found: Option<Rc<GameBox>> = None;
        let boxes = self.temp_boxes.borrow().clone();
        for box2 in boxes.iter() {
            if box2.phys().id == box_id {
                found = Some(box2.clone());
                break;
            }
        }
        let bx = match found {
            None => return,
            Some(b) => b,
        };
        let item = match bx.item() {
            None => return,
            Some(i) => i,
        };
        let p = self.player.clone();
        match item.template_id() {
            -1100 => {
                p.add_gift_token(item.count.get());
            }
            -800 => {
                p.add_honor(item.count.get());
            }
            -200 => {
                p.add_money_igrone_all(item.count.get(), false);
                p.log_add_money(AddMoneyType::Box, AddMoneyType::Box_Open, p.player_character().id.get(), item.count.get(), p.player_character().money.get());
            }
            -100 => {
                p.add_gold(item.count.get());
            }
            _ => {
                if item.template.get().expect("null: Template").category_id == 10 {
                    if !p.add_template(&item, EBageType::FightBag, item.count.get(), EGameView::RouletteTypeGet) {}
                } else {
                    p.add_template(&item, EBageType::TempBag, item.count.get(), EGameView::dungeonTypeGet);
                }
            }
        }
        // ArrayList.Remove: first element equal (by reference).
        let mut tb = self.temp_boxes.borrow_mut();
        if let Some(pos) = tb.iter().position(|b| Rc::ptr_eq(b, &bx)) {
            tb.remove(pos);
        }
    }
    /// C#: Phy/Object/Player.cs:2169
    pub fn prepare_shoot(&self, speed_time: u8) {
        let game = self.game();
        if !(GameProperties::get().bot_match_ignore_aim_time && game.is_pvp_game() && game.has_auto_bot()) {
            let turn_wait_time = game.get_turn_wait_time();
            let num2 = if (speed_time as i32) > turn_wait_time { turn_wait_time } else { speed_time as i32 };
            self.add_delay(num2 * 20);
        }
        self.total_shoot_count.set(self.total_shoot_count.get() + 1);
    }
    /// C#: Phy/Object/Player.cs:2180
    pub fn reduce_energy(&self, value: i32) -> bool {
        let mut value = value;
        if value > self.energy.get() {
            value = self.energy.get();
        }
        self.energy.set(self.energy.get() - value);
        true
    }
    /// C#: Phy/Object/Player.cs:2190
    pub fn reset_skill_cd(&self) {
        let pet = match self.pet() {
            None => return,
            Some(p) => p,
        };
        let skill_equip = pet.skill_equip.borrow().clone();
        for skill in skill_equip.split('|') {
            let skill_id = parse_int(skill.split(',').next().unwrap());
            let info = self.pet_skill_cd.borrow().get(&skill_id).cloned();
            if let Some(info) = info {
                info.turn.set(info.cold_down);
            }
        }
    }
    /// C#: Phy/Object/Player.cs:2338 (virtual)
    pub fn add_max_blood(&self, value: i32) -> i32 {
        if value != 0 {
            self.set_max_blood(self.max_blood() + value);
        }
        value
    }
    /// C#: Phy/Object/Player.cs:2347
    pub fn set_ball(&self, ball_id: i32) {
        self.set_ball_special(ball_id, false);
    }
    /// C#: Phy/Object/Player.cs:2352
    pub fn set_ball_special(&self, ball_id: i32, special: bool) {
        if ball_id != self.cur_ball().id {
            if BallMgr::find_ball(ball_id).is_some() {
                self.current_ball.set(BallMgr::find_ball(ball_id));
            }
            self.game().send_game_update_ball(&self.me(), special);
        }
    }
    /// C#: Phy/Object/Player.cs:2364
    pub fn set_current_weapon(&self, item: &Rc<ItemInfo>) {
        *self.weapon.borrow_mut() = Some(item.clone());
        let weapon = item.clone();
        let mut info = BallConfigMgr::find_ball(weapon.template_id());
        if weapon.is_gold() {
            info = BallConfigMgr::find_ball(weapon.gold_equip().expect("null: GoldEquip").template_id);
        }
        if self.change_special_ball() > 0 {
            info = BallConfigMgr::find_ball(70396);
        }
        let info = info.expect("null: BallConfigInfo");
        self.main_ball_id.set(info.common);
        self.sp_ball_id.set(info.special);
        self.add_wound_ball_id.set(info.common_add_wound);
        self.multi_ball_id.set(info.common_multi_ball);
        self.set_ball(self.main_ball_id.get());
    }
    /// C#: Phy/Object/Player.cs:2417
    pub fn shoot(&self, x: i32, y: i32, force: i32, angle: i32) -> bool {
        let game = self.game();
        if game.free_fatal.get() && self.player_detail().player_character().grade.get() <= 15 {
            FatalEffect::new(0, 15112004).start(&self.me_living());
        }
        if self.shoot_count.get() == 1 {
            self.pet_effects().active_pet_hit.set(true);
        }
        if self.shoot_count.get() > 0 {
            self.effect_trigger.set(false);
            self.on_player_shoot();
            let mut i_d = self.cur_ball().id;
            if self.ball_count.get() == 1 && !self.is_special_skill() && self.is_bomb_or_ignore_armor.get() == 0 {
                if self.prop() == 20002 {
                    i_d = self.multi_ball_id.get();
                }
                if self.prop() == 20008 {
                    i_d = self.add_wound_ball_id.get();
                }
            }
            self.on_player_any_shell_throw();
            self.on_before_player_shoot();
            if self.is_special_skill() {
                self.control_ball.set(false);
                self.set_special_skill_delay(2000);
            }
            //quydeptrai
            let tmp_id = i_d;
            if self.is_bomb_or_ignore_armor.get() > 0 {
                if self.is_bomb_or_ignore_armor.get() == 1 {
                    self.ignore_armor.set(true);
                } else if self.is_bomb_or_ignore_armor.get() == 2 {
                    i_d = 4;
                }
            }
            if BallMgr::get_ball_type(i_d) == BombType::CURE {
                self.ball_count.set(1);
                self.set_shoot_count(1);
            }
            if self.shoot_imp(i_d, x, y, force, angle, self.ball_count.get(), self.shoot_count()) {
                if i_d == 4 {
                    let a: Rc<dyn IAction> = FightAchievementAction::new(&self.me_living(), EFightAchievementType::SuperMansNuclearExplosion, self.direction(), 1200);
                    game.add_action(&a);
                }
                if self.is_bomb_or_ignore_armor.get() > 0 {
                    if self.is_bomb_or_ignore_armor.get() == 1 {
                        self.ignore_armor.set(false);
                    } else if self.is_bomb_or_ignore_armor.get() == 2 {
                        i_d = tmp_id;
                    }
                    self.is_bomb_or_ignore_armor.set(0);
                }
                let _ = i_d;
                self.shoot_count.set(self.shoot_count.get() - 1);
                if self.shoot_count.get() <= 0 || !self.is_living() {
                    self.stop_attacking();
                    let weapon = self.weapon().expect("null: m_weapon");
                    let p8 = if weapon.is_gold() {
                        weapon.gold_equip().expect("null: GoldEquip").property8
                    } else {
                        weapon.template.get().expect("null: Template").property8
                    };
                    self.add_delay(self.cur_ball().delay + p8);
                    self.add_dander(20);
                    self.add_pet_mp(10);
                    self.prop.set(0);
                    if self.can_get_prop() {
                        let mut gold = 0;
                        let mut money = 0;
                        let mut gift_token = 0;
                        let mut medal = 0;
                        let mut honor = 0;
                        let mut hard_currency = 0;
                        let mut token = 0;
                        let mut dragon_token = 0;
                        let mut magic_stone_point = 0;
                        // C# `List<ItemInfo> list = null; FireDrop(..., ref list) && list != null`: the
                        // Rust signature fills a Vec, so a C# null list is an empty Vec here (then C#
                        // skips the Add* calls below while this port makes them with 0).
                        let mut list: Vec<Rc<ItemInfo>> = Vec::new();
                        if DropInventory::fire_drop(game.room_type(), &mut list) {
                            let pd = self.player_detail();
                            for info in list.iter() {
                                ShopMgr::find_special_item_info(info, &mut gold, &mut money, &mut gift_token, &mut medal, &mut honor, &mut hard_currency, &mut token, &mut dragon_token, &mut magic_stone_point);
                                if !self.vane_open() || info.template_id() <= 0 {
                                    continue;
                                }
                                if info.template.get().expect("null: Template").category_id == 10 {
                                    if !pd.add_template(info, EBageType::FightBag, info.count.get(), EGameView::RouletteTypeGet) {}
                                } else {
                                    pd.add_template(info, EBageType::TempBag, info.count.get(), EGameView::dungeonTypeGet);
                                }
                            }
                            pd.add_gold(gold);
                            pd.add_money_igrone_all(money, false);
                            pd.log_add_money(AddMoneyType::Game, AddMoneyType::Game_Shoot, pd.player_character().id.get(), money, pd.player_character().money.get());
                            pd.add_gift_token(gift_token);
                            pd.add_honor(honor);
                        }
                    }
                    self.on_player_complete_shoot();
                }
                //SendAttackInformation();
                self.on_after_player_shoot();
                return true;
            }
        }
        false
    }
    /// C#: Phy/Object/Player.cs:2563
    pub fn pet_use_kill(&self, skill_id: i32, type_: i32) {
        if self.can_use_skill(skill_id) && self.pet_skill_cd().contains_key(&skill_id) && !self.pet_effects().disible_active_skill.get() {
            let skill_info = self.pet_skill_cd.borrow().get(&skill_id).cloned().expect("KeyNotFound");
            if skill_info.new_ball_id != -1 && self.useitem_count.get() > 0 {
                self.player.send_message("Không thể sử dụng kỹ năng pet.");
                return;
            }
            if self.pet_mp() > 0 && self.pet_mp() >= skill_info.cost_mp {
                if skill_info.turn.get() > 0 {
                    self.player.send_message(&LanguageMgr::get_translation("Player.Msg1a", &[]));
                } else {
                    self.useitem_count.set(9999);
                    if skill_info.new_ball_id != -1 {
                        let pe = self.pet_effects();
                        pe.delay.set(pe.delay.get() + skill_info.delay);
                        self.set_ball(skill_info.new_ball_id);
                    }
                    self.set_pet_mp(self.pet_mp() - skill_info.cost_mp);

                    self.pet_effects().current_use_skill.set(skill_id);
                    self.pet_effects().ball_type.set(skill_info.ball_type);
                    self.game().send_pet_use_kill(&self.me(), type_);

                    self.on_player_buff_skill_pet();

                    skill_info.turn.set(skill_info.cold_down + 1);
                    self.on_player_after_buff_skill_pet();
                }
            } else {
                self.player.send_message(&LanguageMgr::get_translation("Player.Msg1", &[]));
            }
        }
    }
    /// C#: Phy/Object/Player.cs:2607
    pub fn can_use_skill(&self, id: i32) -> bool {
        if self.useitem_count.get() >= 999 {
            return false;
        }
        if let Some(pet) = self.pet() {
            let skill_equip = pet.skill_equip.borrow().clone();
            for s in skill_equip.split('|') {
                if parse_int(s.split(',').next().unwrap()) == id {
                    return true;
                }
            }
        }
        false
    }
    /// C#: Phy/Object/Player.cs:2647
    pub fn get_fight_buff_by_type(&self, buff: BuffType) -> Option<Rc<BufferInfo>> {
        for fight_buff in self.player.fight_buffs() {
            if fight_buff.type_.get() == buff.0 {
                return Some(fight_buff);
            }
        }
        None
    }
    /// C#: Phy/Object/Player.cs:2659
    pub fn send_attack_information(&self) {
        if self.effect_trigger.get() && self.attack_information.get() {
            self.effect_trigger.set(false);
            self.attack_information.set(false);
        }
    }
    /// C#: Phy/Object/Player.cs:2668
    pub fn start_ghost_moving(&self) {
        let tp = self.target_point.get();
        if !tp.is_empty() {
            let point = Point::new(tp.x - self.x(), tp.y - self.y());
            if point.length() > 160.0 {
                // C# quirk: `point.Normalize(160);` discards the returned Point (extension method on a struct).
                let _ = point.normalize(160);
            }
            let a: Rc<dyn IAction> = GhostMoveAction::new(&self.me(), Point::new(self.x() + point.x, self.y() + point.y));
            self.game().add_action(&a);
        }
    }
    /// C#: Phy/Object/Player.cs:2730
    pub fn start_speed_mult(&self, x: i32, y: i32, delay: i32) {
        let point = Point::new(x - self.x(), y - self.y());
        let a: Rc<dyn IAction> = PlayerSpeedMultAction::new(&self.me(), Point::new(self.x() + point.x, self.y() + point.y), delay);
        self.game().add_action(&a);
    }
    /// C#: Phy/Object/Player.cs:2761
    pub fn use_fly_skill(&self) {
        if self.can_fly.get() {
            self.useitem_count.set(self.useitem_count.get() + 1);
            self.game().send_player_use_prop(&self.me(), -2, -2, Player::CARRY_TEMPLATE_ID);
            self.set_ball(3);
        }
    }
    /// `SpellMgr.ExecuteSpell(m_game, m_game.CurrentLiving as Player, item)`.
    fn execute_spell_current(&self, item: &'static ItemTemplateInfo) {
        let game = self.game();
        match game.current_living().and_then(|c| c.as_player()) {
            Some(p) => SpellMgr::execute_spell(&game, &p, item),
            // C# passes a null Player; the handler's NullReferenceException is caught (and logged)
            // by ExecuteSpell. Not reachable in PVP (every living is a Player).
            None => {}
        }
    }
    /// C#: Phy/Object/Player.cs:2773
    pub fn use_item(&self, item: &'static ItemTemplateInfo) -> bool {
        self.useitem_count.set(self.useitem_count.get() + 1);
        if self.can_use_item(item) {
            self.energy.set(self.energy.get() - item.property4);
            self.delay.set(self.delay.get() + item.property5);
            self.game().send_player_use_prop_p(&self.me_living(), -2, -2, item.template_id, &self.me());
            self.execute_spell_current(item);
            return true;
        }
        false
    }
    /// C#: Phy/Object/Player.cs:2787
    pub fn use_item_place(&self, item: &'static ItemTemplateInfo, place: i32) -> bool {
        if !self.can_use_item_place(item, place) {
            return false;
        }
        if self.is_living() {
            self.reduce_energy(item.property4);
            self.add_delay(item.property5);
        } else if place == -1 {
            self.set_psychic(self.psychic() - item.property7);
            self.game().current_living().expect("null: CurrentLiving").add_delay(item.property5);
        }
        self.game().method_39(&self.me(), -2, -2, item.template_id);
        self.execute_spell_current(item);
        if item.property6 == 1 && self.is_attacking() {
            self.stop_attacking();
            self.game().check_state(0);
        }
        self.useitem_count.set(self.useitem_count.get() + 1);
        self.on_begin_use_prop();
        true
    }
    /// C#: Phy/Object/Player.cs:2815
    pub fn use_second_weapon(&self) {
        self.useitem_count.set(self.useitem_count.get() + 1);
        let dw = || self.deputy_weapon().expect("null: m_DeputyWeapon");
        let tpl = || dw().template.get().expect("null: Template");
        if !self.can_use_item(tpl()) {
            return;
        }
        if tpl().property3 == 31 {
            let mut is_arrmor = false;
            if [17006, 17012, 17013].contains(&dw().template_id()) {
                is_arrmor = true;
            }
            AddGuardEquipEffect::new(cast::to_i32(self.get_hert_addition(&dw())), 1, is_arrmor).start(&self.me_living());
            self.on_player_guard();
        } else {
            self.set_current_weapon(&dw());
            self.on_player_cure();
        }
        self.set_shoot_count(1);
        self.energy.set(self.energy.get() - tpl().property4);
        self.delay.set(self.delay.get() + tpl().property5);
        self.game().send_player_use_prop(&self.me(), -2, -2, tpl().template_id);
        if self.deputy_weapon_res_count.get() > 0 {
            self.deputy_weapon_res_count.set(self.deputy_weapon_res_count.get() - 1);
            self.game().send_use_deputy_weapon(&self.me(), self.deputy_weapon_res_count.get());
        }
        self.on_player_use_second_weapon(tpl().property3);
    }
    /// C#: Phy/Object/Player.cs:2854
    pub fn use_special_skill(&self) {
        if self.useitem_count.get() <= 15 {
            self.useitem_count.set(9999);
            if self.dander() >= 200 {
                self.set_ball_special(self.sp_ball_id.get(), true);
                self.ball_count.set(self.cur_ball().amount);
                self.set_dander(0);
            }
        }
    }
    /// C#: Phy/Object/Player.cs:2875
    pub fn can_move_direction(&self, dir: i32) -> bool {
        !self.map_rc().is_out_map(self.x() + (15 + self.move_speed.get()) * dir, self.y())
    }
    /// C#: Phy/Object/Player.cs:2880
    pub fn get_next_walk_point(&self, dir: i32) -> Point {
        if self.can_move_direction(dir) {
            return self.map_rc().find_next_walk_point(self.x(), self.y(), dir, self.step_x(), self.step_y());
        }
        Point::EMPTY
    }
    /// C#: Phy/Object/Player.cs:2889
    pub fn find_y_line_not_empty_point_down(&self, tx: i32, ty: i32) -> Point {
        let map = self.map_rc();
        let _ = map.bound();
        map.find_y_line_not_empty_point_down_h(tx, ty, map.bound().height)
    }
    /// C#: Phy/Object/Player.cs:2895
    pub fn on_before_bomb(&self, delay: i32) {
        let _ = delay;
        self.before_bomb.raise(&self.me());
    }
    /// C#: Phy/Object/Player.cs:2903
    pub fn skip_attack(&self) {
        self.useitem_count.set(9999);
        self.game().send_skip_next(&self.me());
        self.prop.set(0);
        self.add_delay(100);
        turned_living::base_skip(self, 1000);
    }
    /// C#: Phy/Object/Player.cs:2912
    pub fn mark_me_hide(&self, is_mark: bool) {
        self.game().send_mark_me_hide_info(&self.me(), self.phys().id, is_mark);
    }
    /// C#: Phy/Object/Player.cs:2919
    pub fn unlock_prop(&self, templateid: i32) {
        let mut v = self.props_bloqueados.borrow_mut();
        if let Some(pos) = v.iter().position(|&t| t == templateid) {
            v.remove(pos);
        }
    }
    /// C#: Phy/Object/Player.cs:2924
    pub fn lock_prop(&self, templateid: i32) {
        if self.props_bloqueados.borrow().contains(&templateid) {
            return;
        }
        self.props_bloqueados.borrow_mut().push(templateid);
    }
    /// C#: Phy/Object/Player.cs:2934
    pub fn send_picture_player(&self, type_: i32, state: bool, count: i32) {
        if self.sync_at_time.get() {
            self.game().update_player_buff(&self.me_living(), type_, state, count);
        }
    }
    /// C#: Phy/Object/Player.cs:2941
    pub fn start_falling(&self, direct: bool) -> Point {
        self.start_falling_delay(direct, 0, LivingData::MOVE_SPEED * 10)
    }
    /// C#: Phy/Object/Player.cs:2945 (virtual; Player is the only class)
    pub fn start_falling_delay(&self, direct: bool, delay: i32, speed: i32) -> Point {
        let mut p = self.map_rc().find_y_line_not_empty_point_down(self.x(), self.y());
        if p == Point::EMPTY {
            p = Point::new(self.x(), self.game().map().bound().height + 1);
        }
        if p.y == self.y() {
            return Point::EMPTY;
        }
        if direct {
            // `base.SetXY(p)` = Physics.SetXY(Point), which calls the virtual SetXY(int, int).
            self.set_xy_point(p);
            if self.map_rc().is_out_map(p.x, p.y) {
                living::base_die(self);
            }
        } else {
            // C# passes action = null and callback = null.
            let a: Rc<dyn IAction> = LivingFallingAction::new(&self.me_living(), p.x, p.y, speed, "", delay, 0, None);
            self.game().add_action(&a);
        }
        p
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
        living::base_collided_by_object(self, phy);
        if phy.as_simple_bomb().is_some() {
            self.on_collided_by_object();
        }
    }
    /// C#: Phy/Object/Player.cs:671 (override)
    fn die(&self) {
        if self.is_living() {
            self.y.set(self.y.get() - 70);
            living::base_die(self);
        }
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
        self.item_fight_bag.borrow_mut().clear();
        if self.current_is_hit_target.get() {
            self.total_hit_target_count.set(self.total_hit_target_count.get() + 1);
        }
        self.energy.set(cast::to_i32(self.agility.get()) / 30 + 240);
        //m_useitemCount = 0;
        let fb = self.fight_buffers();
        if fb.consortion_add_energy.get() > 0 {
            self.energy.set(self.energy.get() + fb.consortion_add_energy.get());
        }
        self.pet_effects().current_use_skill.set(0);
        self.pet_effects().pet_delay.set(0);
        self.set_special_skill_delay(0);
        self.pet_effect_trigger.set(false);
        self.set_special_skill_delay(0);
        self.shoot_count.set(1);
        self.ball_count.set(1);
        self.attack_information.set(true);
        self.defence_information.set(true);
        self.effect_trigger.set(false);
        self.pet_effect_trigger.set(false);
        self.pet_effects().disible_active_skill.set(false);
        self.fly_cool_down.set(self.fly_cool_down.get() - 1);
        self.set_current_weapon(&self.player_detail().main_weapon().expect("null: MainWeapon"));
        if self.cur_ball().id != self.main_ball_id.get() {
            self.current_ball.set(BallMgr::find_ball(self.main_ball_id.get()));
        }
        if !self.is_living() {
            self.start_ghost_moving();
            self.target_point.set(Point::EMPTY);
        }
        if !self.pet_effects().stop_moving.get() {
            living::base_speed_mult_x(self, 3);
        }
        self.can_fly.set(true);
        living::base_prepare_new_turn(self);
    }
    /// Physics base
    fn set_map(&self, map: Option<&Rc<Map>>) {
        physics::base_set_map(self, map)
    }
    /// C#: Phy/Object/Player.cs:2383 (override)
    fn set_xy(&self, x: i32, y: i32) {
        if self.x.get() == x && self.y.get() == y {
            return;
        }
        let value = (self.x.get() - x).abs();
        self.x.set(x);
        self.y.set(y);
        if self.is_living() && !self.limit_energy.get() {
            // C# quirk: m_x was already set to x, so this subtracts 0.
            self.energy.set(self.energy.get() - (self.x.get() - x).abs());
            if value > 0 {
                self.on_player_moving();
            }
            return;
        }
        let mut rect = self.rect.get();
        rect.offset(self.x.get(), self.y.get());
        let array = self.map_rc().find_physical_objects(rect, Some(&self.me_phys()));
        for physics in array.iter() {
            if let Some(bx) = physics.as_box() {
                self.pick_box(&bx);
                self.game().check_box();
            }
        }
    }
    /// C#: Phy/Object/Player.cs:2681 (override)
    fn start_moving(&self) {
        let map = match self.phys().map() {
            None => return,
            Some(m) => m,
        };
        let point = map.find_y_line_not_empty_point_down(self.x.get(), self.y.get());
        if point.is_empty() {
            let h = map.ground().as_ref().map(|g| g.height());
            if let Some(h) = h {
                self.y.set(h);
            }
        } else {
            self.x.set(point.x);
            self.y.set(point.y);
        }
        if point.is_empty() {
            self.sync_at_time.set(false);
            self.die();
        }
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
        living::base_on_after_killing_living(self, target, damage_amount, critical_amount);
        if let Some(tp) = target.as_player() {
            self.player.on_killing_living(&self.game(), 1, target.phys().id, target.phys().is_living(), damage_amount + critical_amount);
            self.calculate_player_offer(&tp);
            return;
        }
        let mut id = 0;
        if let Some(b) = target.as_simple_boss() {
            id = b.npc_info().id;
        }
        if let Some(n) = target.as_simple_npc() {
            id = n.npc_info().id;
        }
        self.player.on_killing_living(&self.game(), 2, id, target.phys().is_living(), damage_amount + critical_amount);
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
    /// base: living
    fn pick_ball(&self, ball: &Rc<Ball>) {
        living::base_pick_ball(self, ball)
    }
    /// C#: Phy/Object/Player.cs:2099 (override)
    fn pick_box(&self, box_: &Rc<GameBox>) {
        self.temp_boxes.borrow_mut().push(box_.clone());
        living::base_pick_box(self, box_);
    }
    /// C#: Phy/Object/Player.cs:2149 (override)
    fn prepare_self_turn(&self) {
        turned_living::base_prepare_self_turn(self);
        self.useitem_count.set(0);
        self.default_delay.set(self.delay.get());
        self.fly_cool_down.set(self.fly_cool_down.get() - 1);
        self.game().send_round_one_end(&self.me_living());
        if self.pet().is_none() {
            return;
        }
        let infos: Vec<Rc<PetSkillInfo>> = self.pet_skill_cd.borrow().values().cloned().collect();
        for info in infos {
            if info.turn.get() > 0 {
                info.turn.set(info.turn.get() - 1);
            }
        }
    }
    /// base: living
    fn reduced_blood(&self, value: i32) -> i32 {
        living::base_reduced_blood(self, value)
    }
    /// C#: Phy/Object/Player.cs:2208 (override)
    fn reset(&self) {
        let game = self.game();
        if game.room_type() == ERoomType::Dungeon {
            *game.cards.borrow_mut() = vec![0; 21];
        } else {
            *game.cards.borrow_mut() = vec![0; 9];
        }
        self.effect_list.stop_all_effect();
        self.card_effect_list.stop_all_effect();
        self.set_dander_prop(0);
        //base.PetMP = 0;
        self.set_pet_mp(10);
        self.set_psychic(0);
        self.set_is_living(true);
        self.finish_take_card.set(false);
        if self.auto_boot() {
            self.set_vane_open(true);
        } else {
            self.set_vane_open(self.player.player_character().grade.get() >= 9);
        }
        self.init_fight_buffer(&self.player.fight_buffs());
        self.init_card_buffer(&self.player_detail().card_buff());
        *self.healstone.borrow_mut() = self.player.healstone();
        self.change_specialball.set(0);
        *self.deputy_weapon.borrow_mut() = self.player.second_weapon();
        *self.weapon.borrow_mut() = self.player.main_weapon();
        let info = BallConfigMgr::find_ball(self.weapon().expect("null: m_weapon").template_id()).expect("null: BallConfigInfo");
        self.main_ball_id.set(info.common);
        self.sp_ball_id.set(info.special);
        self.add_wound_ball_id.set(info.common_add_wound);
        self.multi_ball_id.set(info.common_multi_ball);
        self.base_damage.set(self.player.get_base_attack());
        self.base_guard.set(self.player.get_base_defence());
        let pc = self.player.player_character();
        self.attack.set(pc.attack.get() as f64);
        self.defence.set(pc.defence.get() as f64);
        self.agility.set(pc.agility.get() as f64);
        self.lucky.set(pc.luck.get() as f64);
        self.max_blood.set(pc.hp.get());
        self.base_damage.set(self.base_damage.get() + pc.dame_add_plus.get() as f64);
        self.on_player_before_reset();
        let fb = self.fight_buffers();
        if fb.consortion_add_damage.get() > 0 {
            self.base_damage.set(self.base_damage.get() + fb.consortion_add_damage.get() as f64);
        }
        let pc = self.player.player_character();
        self.base_guard.set(self.base_guard.get() + pc.guard_add_plus.get() as f64);
        self.attack.set(self.attack.get() + pc.attack_add_plus.get() as f64);
        self.defence.set(self.defence.get() + pc.defend_add_plus.get() as f64);
        self.agility.set(self.agility.get() + pc.agi_add_plus.get() as f64);
        self.lucky.set(self.lucky.get() + pc.luck_add_plus.get() as f64);
        self.attack.set(self.attack.get() + pc.strength_enchance.get() as f64);
        self.defence.set(self.defence.get() + pc.strength_enchance.get() as f64);
        self.agility.set(self.agility.get() + pc.strength_enchance.get() as f64);
        self.lucky.set(self.lucky.get() + pc.strength_enchance.get() as f64);
        let fb = self.fight_buffers();
        if fb.consortion_add_max_blood.get() > 0 {
            self.max_blood.set(self.max_blood.get() + self.max_blood.get() * fb.consortion_add_max_blood.get() / 100);
        }
        self.max_blood.set(self.max_blood.get() + (pc.hp_add_plus.get() + self.pet_effects().max_blood.get() + fb.world_boss_hp.get()));
        let bp = self.buffer_point.borrow().clone();
        if let Some(bp) = bp {
            let v = bp.value.get() as f64;
            self.attack.set(self.attack.get() + self.attack.get() / 100.0 * v);
            self.defence.set(self.defence.get() + self.defence.get() / 100.0 * v);
            self.agility.set(self.agility.get() + self.agility.get() / 100.0 * v);
            self.lucky.set(self.lucky.get() + self.lucky.get() / 100.0 * v);
        }
        if fb.consortion_add_property.get() > 0 {
            let v = fb.consortion_add_property.get() as f64;
            self.attack.set(self.attack.get() + v);
            self.defence.set(self.defence.get() + v);
            self.agility.set(self.agility.get() + v);
            self.lucky.set(self.lucky.get() + v);
        }
        self.energy.set(cast::to_i32(self.agility.get()) / 30 + 240);
        self.useitem_count.set(0);
        if fb.consortion_add_energy.get() > 0 {
            self.energy.set(self.energy.get() + fb.consortion_add_energy.get());
        }
        let pfp = self.pet_fight_property_info.borrow().clone();
        if let Some(pfp) = pfp {
            self.attack.set(self.attack.get() + pfp.attack as f64);
            self.defence.set(self.defence.get() + pfp.defence as f64);
            self.agility.set(self.agility.get() + pfp.agility as f64);
            self.lucky.set(self.lucky.get() + pfp.lucky as f64);
            self.max_blood.set(self.max_blood.get() + pfp.blood);
        }
        // `PetEffects == null ? 0 : ...`: never null here.
        self.max_blood.set(self.max_blood.get() + self.pet_effects().add_max_blood_value.get());
        self.current_ball.set(BallMgr::find_ball(self.main_ball_id.get()));
        self.shoot_count.set(1);
        self.ball_count.set(1);
        self.current_is_hit_target.set(false);
        self.limit_energy.set(false);
        self.total_cure.set(0);
        self.total_hit_target_count.set(0);
        self.total_hurt.set(0);
        self.total_kill.set(0);
        self.total_shoot_count.set(0);
        self.lock_direction.set(false);
        self.gain_gp.set(0);
        self.gain_offer.set(0);
        self.ready.set(false);
        self.player_detail().clear_temp_bag();
        self.set_loading_process(0);
        self.pet_effects().crit_rate.set(0);
        self.killed_punishment_offer.set(0);
        self.prop.set(0);
        self.init_buffer(&self.player.equip_effect());
        self.can_fly.set(true);
        match self.deputy_weapon() {
            Some(dw) => self.deputy_weapon_res_count.set(dw.strengthen_level.get() + 1),
            None => self.deputy_weapon_res_count.set(1),
        }
        self.reset_skill_cd();
        self.on_player_after_reset();
        self.power_ratio.set(100);
        self.is_bomb_or_ignore_armor.set(0);
        *self.player_config.borrow_mut() = Some(Rc::new(PlayerConfig::new()));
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
    /// C#: Phy/Object/Player.cs:2868 (override)
    fn speed_mult_x(&self, value: i32) {
        self.set_speed_mult(value as f64);
        self.move_speed.set(value - 1);
        living::base_speed_mult_x(self, value);
    }
    /// base: living
    fn on_die_by_bomb(&self) {
        living::base_on_die_by_bomb(self)
    }
    /// C#: Phy/Object/Player.cs:2627 (override)
    fn start_attacking(&self) {
        if self.is_attacking() {
            return;
        }
        let hs = self.healstone.borrow().clone();
        if let Some(hs) = hs {
            if self.blood.get() < self.max_blood.get() && !self.game().is_special_pve() && self.player.remove_healstone() {
                let mut property2 = hs.template.get().expect("null: Template").property2;
                let fight_buff_by_type = self.get_fight_buff_by_type(BuffType::ReHealth);
                if let Some(fb) = fight_buff_by_type {
                    if self.player.use_pay_buff(BuffType::ReHealth) {
                        property2 *= fb.value.get();
                    }
                }
                self.add_blood(property2);
            }
        }
        self.add_delay(self.get_turn_delay());
        living::base_start_attacking(self);
    }
    /// C#: Phy/Object/Player.cs:2707 (override)
    fn start_moving_delay(&self, delay: i32, speed: i32) {
        if let Some(map) = self.phys().map() {
            let point = map.find_y_line_not_empty_point_down(self.x.get(), self.y.get());
            if point.is_empty() {
                let h = map.ground().as_ref().expect("null: Ground").height();
                self.y.set(h);
            } else {
                self.x.set(point.x);
                self.y.set(point.y);
            }
            living::base_start_moving_delay(self, delay, speed);
            if point.is_empty() {
                self.sync_at_time.set(false);
                self.die();
            }
        }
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
        let is_self = Rc::as_ptr(source) as *const () == self as *const Player as *const ();
        if (is_self || source.living().team() == self.team()) && *damage_amount + *critical_amount >= self.blood.get() {
            *damage_amount = self.blood.get() - 1;
            *critical_amount = 0;
        }
        let flag = living::base_take_damage(self, source, damage_amount, critical_amount, msg);
        if self.is_living() {
            self.add_dander((*damage_amount * 2 / 5 + 5) / 2);
            if !self.game().is_special_pve() && self.blood() < self.max_blood() / 100 * 30 {
                let fight_buff_by_type = self.get_fight_buff_by_type(BuffType::Save_Life);
                if let Some(fb) = fight_buff_by_type {
                    if self.player.use_pay_buff(BuffType::Save_Life) {
                        let num = self.max_blood() / 100 * fb.value.get();
                        self.add_blood(num);
                        let nick = self.player_detail().player_character().nick_name.borrow().clone();
                        let text = LanguageMgr::get_translation("GameServer.PayBuff.ReLife.UseNotice", &[&nick, &num]);
                        self.game().method_53(&self.me_living(), &text);
                    }
                }
            }
        }
        flag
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
        if self.is_attacking() {
            self.game().send_skip_next(&self.me());
            self.prop.set(0);
            self.add_delay(100);
            self.add_dander(20);
            self.add_pet_mp(10);
            self.on_player_skip();
            turned_living::base_skip(self, spend_time);
        }
    }
}
