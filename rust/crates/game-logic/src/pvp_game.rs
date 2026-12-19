//! C#: Game.Logic/PVPGame.cs (class PVPGame : BaseGame) -- skeleton (phase 2); see DESIGN.md.

use crate::prelude::*;

/// C#: PVPGame.cs:18 instance fields (embedded in BaseGame as `pvp`).
#[derive(Default)]
pub struct PvpGameData {
    /// C#: PVPGame.cs:20 BeginPlayerCount
    pub begin_player_count: Cell<i32>,
    /// C#: PVPGame.cs:22 beginTime
    pub begin_time: Cell<NaiveDateTime>,
    // C#: PVPGame.cs:54 log: log4net, not ported
    /// C#: PVPGame.cs:56 m_blueAvgLevel
    pub blue_avg_level: Cell<f32>,
    /// C#: PVPGame.cs:58 m_blueTeam
    pub blue_team: RefCell<Vec<Rc<Player>>>,
    /// C#: PVPGame.cs:60 m_redAvgLevel
    pub red_avg_level: Cell<f32>,
    /// C#: PVPGame.cs:62 m_redTeam
    pub red_team: RefCell<Vec<Rc<Player>>>,
    /// C#: PVPGame.cs:64 teamAStr
    pub team_a_str: RefCell<String>,
    /// C#: PVPGame.cs:66 teamBStr
    pub team_b_str: RefCell<String>,
    /// C#: PVPGame.cs:68 m_continuousNick
    pub continuous_nick: RefCell<String>,
}

/// C#: PVPGame.cs:24-52 static readonly fields: App.config values (and two Random draws at type init,
/// rewards only). Loaded once by the server/harness.
#[derive(Clone, Debug, Default)]
pub struct PvpStatics {
    /// C#: PVPGame.cs:24 = int.Parse(ConfigurationManager.AppSettings["MONEY_MIN_RATE_LOSE"])
    pub MONEY_MIN_RATE_LOSE: i32,
    /// C#: PVPGame.cs:26 = int.Parse(ConfigurationManager.AppSettings["MONEY_MAX_RATE_LOSE"])
    pub MONEY_MAX_RATE_LOSE: i32,
    /// C#: PVPGame.cs:28 = int.Parse(ConfigurationManager.AppSettings["MONEY_MIN_RATE_WIN"])
    pub MONEY_MIN_RATE_WIN: i32,
    /// C#: PVPGame.cs:30 = int.Parse(ConfigurationManager.AppSettings["MONEY_MAX_RATE_WIN"])
    pub MONEY_MAX_RATE_WIN: i32,
    /// C#: PVPGame.cs:32 = int.Parse(ConfigurationManager.AppSettings["EXP_MIN_RATE_LOSE"])
    pub EXP_MIN_RATE_LOSE: i32,
    /// C#: PVPGame.cs:34 = int.Parse(ConfigurationManager.AppSettings["EXP_MAX_RATE_LOSE"])
    pub EXP_MAX_RATE_LOSE: i32,
    /// C#: PVPGame.cs:36 = int.Parse(ConfigurationManager.AppSettings["EXP_MIN_RATE_WIN"])
    pub EXP_MIN_RATE_WIN: i32,
    /// C#: PVPGame.cs:38 = int.Parse(ConfigurationManager.AppSettings["EXP_MAX_RATE_WIN"])
    pub EXP_MAX_RATE_WIN: i32,
    /// C#: PVPGame.cs:40 = int.Parse(ConfigurationManager.AppSettings["GIFT_MIN_RATE_LOSE"])
    pub GIFT_MIN_RATE_LOSE: i32,
    /// C#: PVPGame.cs:42 = int.Parse(ConfigurationManager.AppSettings["GIFT_MAX_RATE_LOSE"])
    pub GIFT_MAX_RATE_LOSE: i32,
    /// C#: PVPGame.cs:44 = int.Parse(ConfigurationManager.AppSettings["GIFT_MIN_RATE_WIN"])
    pub GIFT_MIN_RATE_WIN: i32,
    /// C#: PVPGame.cs:46 = int.Parse(ConfigurationManager.AppSettings["GIFT_MAX_RATE_WIN"])
    pub GIFT_MAX_RATE_WIN: i32,
    /// C#: PVPGame.cs:48 = int.Parse(ConfigurationManager.AppSettings["GP_RATE"])
    pub GP_RATE: f64,
    /// C#: PVPGame.cs:50 = SqlDataProvider.Determinism.Det.NewRandom().Next(1, int.Parse(ConfigurationManager.AppSettings["LeagueMoney_Lose"]))
    pub LeagueMoney_Lose: i32,
    /// C#: PVPGame.cs:52 = SqlDataProvider.Determinism.Det.NewRandom().Next(3, int.Parse(ConfigurationManager.AppSettings["LeagueMoney_Win"]))
    pub LeagueMoney_Win: i32,
}

pub static PVP_STATICS: std::sync::OnceLock<PvpStatics> = std::sync::OnceLock::new();


/// `Convert.ToBoolean(ConfigurationManager.AppSettings[key])`: null -> false, else `bool.Parse`.
fn app_setting_bool(key: &str) -> bool {
    match bussiness::app_setting(key) {
        None => false,
        Some(s) => {
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\0');
            if t.eq_ignore_ascii_case("true") {
                true
            } else if t.eq_ignore_ascii_case("false") {
                false
            } else {
                panic!("FormatException: String '{}' was not recognized as a valid Boolean.", s)
            }
        }
    }
}

/// `Det.TodayAt(timeOfDay)`: `Convert.ToDateTime("hh:mm[:ss]")` put on today (the virtual today under the harness).
fn today_at(time_of_day: &str) -> NaiveDateTime {
    let s = time_of_day.trim();
    let t = chrono::NaiveTime::parse_from_str(s, "%H:%M:%S")
        .or_else(|_| chrono::NaiveTime::parse_from_str(s, "%H:%M"))
        .unwrap_or_else(|_| panic!("FormatException: String '{}' was not recognized as a valid DateTime.", time_of_day));
    clock::now().date().and_time(t)
}

/// `int.TryParse(s, out v)` (v = 0 on failure).
fn try_parse_int(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap_or(0)
}

impl BaseGame {
    /// C#: PVPGame.cs:84 constructor: `new_base` then the PVPGame ctor body.
    pub fn new_pvp(id: i32, room_id: i32, red: &[Rc<dyn GamePlayer>], blue: &[Rc<dyn GamePlayer>], map: Rc<Map>, room_type: ERoomType, game_type: EGameType, time_type: i32) -> Rc<BaseGame> {
        let game = BaseGame::new_base(id, room_id, map, room_type, game_type, time_type);
        GameProperties::refresh();
        let mut sb_teamp_a = String::new();
        game.pvp.red_avg_level.set(0.0);
        for player in red.iter() {
            let config = Rc::new(PlayerConfig::new());
            let pid = game.physical_id.get();
            game.physical_id.set(pid + 1);
            let fp = Player::new(player, pid, &game, 1, player.player_character().hp.get());
            sb_teamp_a.push_str(&format!("{},", player.player_character().id.get()));
            fp.reset();
            fp.set_direction(if rnd::next_range(0, 1) == 0 { 1 } else { -1 });
            fp.set_config(Some(config));
            game.add_player_fp(player, &fp);
            game.pvp.red_team.borrow_mut().push(fp);
            let grade = player.player_character().grade.get();
            game.pvp.red_avg_level.set(game.pvp.red_avg_level.get() + grade as f32);
            if !game.frozen_wind.get() && grade <= 9 {
                game.frozen_wind.set(true);
            }
            // tân thủ
            if !game.free_fatal.get() && grade <= 15 {
                game.free_fatal.set(true);
            }
        }
        let red_count = game.pvp.red_team.borrow().len() as i32;
        game.pvp.red_avg_level.set(game.pvp.red_avg_level.get() / red_count as f32);
        *game.pvp.team_a_str.borrow_mut() = sb_teamp_a;
        let mut sb_teamp_b = String::new();
        game.pvp.blue_avg_level.set(0.0);
        for player2 in blue.iter() {
            let config = Rc::new(PlayerConfig::new());
            let pid = game.physical_id.get();
            game.physical_id.set(pid + 1);
            let fp = Player::new(player2, pid, &game, 2, player2.player_character().hp.get());
            sb_teamp_b.push_str(&format!("{},", player2.player_character().id.get()));
            fp.reset();
            fp.set_direction(if rnd::next_range(0, 1) == 0 { 1 } else { -1 });
            fp.set_config(Some(config));
            game.add_player_fp(player2, &fp);
            game.pvp.blue_team.borrow_mut().push(fp);
            let grade = player2.player_character().grade.get();
            game.pvp.blue_avg_level.set(game.pvp.blue_avg_level.get() + grade as f32);
            if !game.frozen_wind.get() && grade <= 9 {
                game.frozen_wind.set(true);
            }
            // tân thủ
            if !game.free_fatal.get() && grade <= 15 {
                game.free_fatal.set(true);
            }
        }
        game.pvp.blue_avg_level.set(game.pvp.blue_avg_level.get() / blue.len() as i32 as f32);
        *game.pvp.team_b_str.borrow_mut() = sb_teamp_b;
        let begin = game.pvp.red_team.borrow().len() as i32 + game.pvp.blue_team.borrow().len() as i32;
        game.pvp.begin_player_count.set(begin);
        game.pvp.begin_time.set(clock::now());
        game
    }

    /// C#: PVPGame.cs:70 property `ContinuousRunningPlayer`
    /// (PVEGame.cs:208 has its own `m_continuousNick`, null until set: "" here.)
    pub fn continuous_running_player(&self) -> String {
        if self.is_pve {
            return self.pve.continuous_nick.borrow().clone().unwrap_or_default();
        }
        self.pvp.continuous_nick.borrow().clone()
    }
    pub fn set_continuous_running_player(&self, value: &str) {
        if self.is_pve {
            *self.pve.continuous_nick.borrow_mut() = Some(value.to_string());
            return;
        }
        *self.pvp.continuous_nick.borrow_mut() = value.to_string()
    }
    /// C#: PVPGame.cs:82 property `CurrentPlayer` (get)
    pub fn current_player(&self) -> Option<Rc<Player>> {
        self.current_living.borrow().as_ref().and_then(|c| c.as_player())
    }
    /// C#: PVPGame.cs:596 property `HasAutoBot` (get)
    pub fn has_auto_bot(&self) -> bool {
        self.turn_queue().iter().any(|l| match l.as_player() {
            Some(p) => p.player_detail().player_character().is_auto_bot.get(),
            None => false,
        })
    }
    /// C#: PVPGame.cs:144 (override). Virtual: a PVEGame runs PVEGame.cs:2200.
    pub fn take_card(&self, player: &Rc<Player>) -> bool {
        if self.is_pve {
            return self.pve_take_card(player);
        }
        let mut index = 0;
        let cards = self.cards.borrow().clone();
        for i in 0..cards.len() {
            if cards[i] == 0 {
                index = i as i32;
                break;
            }
        }
        self.take_card_index(player, index, true)
    }
    /// C#: PVPGame.cs:158 (override). Virtual: a PVEGame runs PVEGame.cs:2214.
    pub fn take_card_index(&self, player: &Rc<Player>, index: i32, is_auto: bool) -> bool {
        if self.is_pve {
            return self.pve_take_card_index(player, index, is_auto);
        }
        let len = self.cards.borrow().len() as i32;
        // C# quirk: `index > Cards.Length` lets index == Length through, and Cards[index] then throws.
        if player.can_take_out.get() == 0 || index < 0 || index > len || player.finish_take_card.get() || self.cards.borrow()[index as usize] > 0 {
            return false;
        }
        player.can_take_out.set(player.can_take_out.get() - 1);
        let mut template_id = 0;
        let mut count = 0;
        let mut infos: Vec<Rc<ItemInfo>> = Vec::new();
        if DropInventory::card_drop(self.room_type(), &mut infos) {
            for info in infos.iter() {
                if info.template_id() > 0 {
                    template_id = info.template_id();
                    count = info.count.get();
                    player.player_detail().add_template(info, EBageType::TempBag, info.count.get(), EGameView::BatleTypeGet);
                }
                if !info.is_tips.get() {}
            }
            if infos.is_empty() {
                // log.ErrorFormat("Have not DropItem for RoomType.{0}", RoomType)
            }
        } else {
            // log.ErrorFormat("Have not DropCondition for RoomType.{0}", RoomType)
        }
        if player.can_take_out.get() == 0 {
            player.finish_take_card.set(true);
        }
        self.cards.borrow_mut()[index as usize] = 1;
        self.send_game_player_take_card(player, is_auto, index, template_id, count);
        true
    }
    /// C#: PVPGame.cs:203 (private)
    pub fn calculate_experience(&self, player: &Rc<Player>, win_team: i32, reward: &mut i32, reward_server: &mut i32) -> i32 {
        if self.room_type.get() == ERoomType::Match {
            let blue_avg = self.pvp.blue_avg_level.get();
            let red_avg = self.pvp.red_avg_level.get();
            let blue_count = self.pvp.blue_team.borrow().len() as i32;
            let red_count = self.pvp.red_team.borrow().len() as i32;
            let avg_level: f32 = if player.team() == 1 { blue_avg } else { red_avg };
            let team_count: f32 = if player.team() == 1 { blue_count as f32 } else { red_count as f32 };
            let grade = player.player_detail().player_character().grade.get();
            let _ = (avg_level - grade as f32).abs();
            if player.total_hurt.get() == 0 {
                if avg_level - grade as f32 >= 5.0 && self.total_hurt.get() > 0 {
                    let t = LanguageMgr::get_translation("GetGPreward", &[]);
                    self.send_message(&player.player_detail(), Some(&t), None, 2);
                    *reward = 200;
                    return 201;
                }
                return 1;
            }
            let is_win: f32 = if player.team() == win_team { 2.0 } else { 0.0 };
            player.total_shoot_count.set(if player.total_shoot_count.get() == 0 { 1 } else { player.total_shoot_count.get() });
            if player.total_shoot_count.get() < player.total_hit_target_count.get() {
                player.total_shoot_count.set(player.total_hit_target_count.get());
            }
            let max_hurt = cast::f32_to_i32(if player.team() == 1 { blue_count as f32 * blue_avg * 300.0 } else { red_avg * red_count as f32 * 300.0 });
            let total_hurt = if player.total_hurt.get() > max_hurt { max_hurt } else { player.total_hurt.get() };
            let hit_ratio = player.total_hit_target_count.get() / player.total_shoot_count.get() * 2;
            let mut gp = cast::to_i32(
                ((is_win as f64 + total_hurt as f64 * 0.001 + player.total_kill.get() as f64 * 0.5 + hit_ratio as f64) * avg_level as f64 * (0.9 + (team_count - 1.0) as f64 * 0.3)).ceil(),
            );
            if avg_level - grade as f32 >= 5.0 && self.total_hurt.get() > 0 {
                let t = LanguageMgr::get_translation("GetGPreward", &[]);
                self.send_message(&player.player_detail(), Some(&t), None, 2);
                *reward = 200;
                gp += 200;
            }
            gp = self.gain_couple_gp(player, gp);
            if app_setting_bool("DoubleEvent") {
                gp *= 2;
                *reward_server = gp / 2;
            }
            if gp > 12000 {
                // log.Error(...) x2
                gp = 12000;
            }
            return if gp < 1 { 1 } else { gp };
        }
        0
    }
    /// C#: PVPGame.cs:252 (private)
    pub fn calculate_guild_match_result(&self, players: &[Rc<Player>], win_team: i32) -> i32 {
        if self.room_type() == ERoomType::Match {
            let mut win_str = LanguageMgr::get_translation("Game.Server.SceneGames.OnStopping.Msg5", &[]);
            let mut lose_str = LanguageMgr::get_translation("Game.Server.SceneGames.OnStopping.Msg5", &[]);
            let mut win_player: Option<Rc<dyn GamePlayer>> = None;
            let mut lose_player: Option<Rc<dyn GamePlayer>> = None;
            let mut count = 0;
            for p in players.iter() {
                if p.team() == win_team {
                    win_str.push_str(&format!("[{}]", p.player_detail().player_character().nick_name.borrow()));
                    win_player = Some(p.player_detail());
                } else {
                    lose_str.push_str(&format!("{}", p.player_detail().player_character().nick_name.borrow()));
                    lose_player = Some(p.player_detail());
                    count += 1;
                }
            }
            if let Some(lose_player) = lose_player {
                let win_player = win_player.expect("null: winPlayer");
                win_str.push_str(&(LanguageMgr::get_translation("Game.Server.SceneGames.OnStopping.Msg1", &[])
                    + &lose_player.player_character().consortia_name.borrow()
                    + &LanguageMgr::get_translation("Game.Server.SceneGames.OnStopping.Msg2", &[])));
                lose_str.push_str(&(LanguageMgr::get_translation("Game.Server.SceneGames.OnStopping.Msg3", &[])
                    + &win_player.player_character().consortia_name.borrow()
                    + &LanguageMgr::get_translation("Game.Server.SceneGames.OnStopping.Msg4", &[])));
                let mut riches = 0;
                if self.game_type() == EGameType::Guild {
                    riches = count + self.total_hurt.get() / 2000;
                }
                let all = self.players();
                let win_cid = win_player.player_character().consortia_id.get();
                let lose_cid = lose_player.player_character().consortia_id.get();
                win_player.consortia_fight(win_cid, lose_cid, &all, self.room_type(), self.game_type(), self.total_hurt.get(), players.len() as i32);
                if win_player.server_id() != lose_player.server_id() {
                    lose_player.consortia_fight(win_cid, lose_cid, &all, self.room_type(), self.game_type(), self.total_hurt.get(), players.len() as i32);
                }
                if self.game_type() == EGameType::Guild {
                    win_player.send_consortia_fight(win_cid, riches, &win_str);
                    // losePlayer.SendConsortiaFight(...) commented out in C#
                }
                let _ = lose_str;
                return riches;
            }
        }
        0
    }
    /// C#: PVPGame.cs:302 (a PVEGame has its own `CanGameOver`, PVEGame.cs:434: `pve_can_game_over`)
    pub fn can_game_over(&self) -> bool {
        if self.is_pve {
            return self.pve_can_game_over();
        }
        let mut red = true;
        let mut blue = true;
        for item in self.pvp.red_team.borrow().iter() {
            if item.is_living() {
                red = false;
                break;
            }
        }
        for item2 in self.pvp.blue_team.borrow().iter() {
            if item2.is_living() {
                blue = false;
                break;
            }
        }
        red || blue
    }
    /// C#: PVPGame.cs:325 (override). Virtual: a PVEGame runs PVEGame.cs:735.
    pub fn check_state(&self, delay: i32) {
        if self.is_pve {
            return self.pve_check_state(delay);
        }
        let a: Rc<dyn IAction> = crate::actions::check_pvp_game_state_action::CheckPVPGameStateAction::new(delay);
        self.add_action(&a);
    }
    /// C#: PVPGame.cs:330 (a PVEGame has its own `GameOver`, PVEGame.cs:777: `pve_game_over`)
    pub fn game_over(&self) {
        if self.is_pve {
            return self.pve_game_over();
        }
        if self.game_state() != EGameState::Playing {
            return;
        }
        self.game_state.set(EGameState::GameOver);
        self.clear_wait_timer();
        self.current_turn_total_damage.set(0);
        let players = self.get_all_fight_players();
        let mut win_team = -1;
        let mut can_blue_take_out = 0;
        let mut can_red_take_out = 0;
        for p in players.iter() {
            if p.is_living() {
                win_team = p.team();
                break;
            }
        }
        for p in players.iter() {
            if p.total_hurt.get() > 0 {
                if p.team() == 1 {
                    can_red_take_out = 1;
                } else {
                    can_blue_take_out = 1;
                }
            }
        }
        if win_team == -1 {
            if let Some(cp) = self.current_player() {
                win_team = cp.team();
            }
        }
        let mut riches = self.calculate_guild_match_result(&players, win_team);
        if self.room_type() == ERoomType::Match && self.game_type() == EGameType::Guild {
            let losebaseoffer = -10;
            let _ = players.len() as i32 / 2;
            let _ = losebaseoffer + cast::to_i32(((players.len() as i32 / 2) as f64 * 0.5).round_ties_even());
        }
        let statics = PVP_STATICS.get().expect("PVPGame statics not loaded");
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as i16);
        pkg.write_byte(ETankCmdType::GAME_OVER.0 as u8);
        pkg.write_int(self.player_count());
        let _begin_player_count = self.pvp.begin_player_count.get();
        for p in players.iter() {
            let num8: f64 = if p.team() == 1 { self.pvp.blue_avg_level.get() as f64 } else { self.pvp.red_avg_level.get() as f64 };
            let detail = p.player_detail();
            let pc = detail.player_character();
            let grade1 = pc.grade.get() as f64;
            let num9: f32 = ((num8 - grade1) as f32).abs();
            let mut num11 = 0;
            let mut val1 = 0;
            let mut reward = 0;
            let mut reward_server = 0;
            if self.room_type.get() == ERoomType::Match || (num9 as f64) < 5.0 {
                val1 = self.calculate_offer(p, win_team);
                num11 = self.calculate_experience(p, win_team, &mut reward, &mut reward_server);
            }
            let fb = p.fight_buffers();
            if fb.consortion_add_percent_gold_or_gp.get() > 0 {
                num11 += num11 * fb.consortion_add_percent_gold_or_gp.get() / 100;
            }
            if fb.consortion_add_offer_rate.get() > 0 {
                riches *= fb.consortion_add_offer_rate.get();
            }
            let num2 = (num11 as f64 * detail.gp_apprentice_online()).ceil();
            let num3 = (num11 as f64 * detail.gp_apprentice_team()).ceil();
            let gps_team = (num11 as f64 * detail.gp_spouse_team()).ceil();
            let mut num4 = if num11 == 0 { 1 } else { num11 };
            let msg = "";
            let is_win = p.team() == win_team;
            if self.room_type() == ERoomType::Match {
                let mut money_pvp = 0;
                let mut exp_pvp = 0;
                let gift_pvp; // C#: = 0, always reassigned before use
                let mut timex2 = 1;
                // Random random = Det.NewRandom(): the shared stream
                let _ = today_at("19:30:00");
                let _ = today_at("21:30:00");
                let _ = today_at("12:30:00");
                let _ = today_at("14:30:00");
                let _ = today_at("23:30:00");
                let _ = today_at("03:30:00");
                let props = GameProperties::get();
                let gts: Vec<&str> = props.gold_time_start.split('|').collect();
                let gte: Vec<&str> = props.gold_time_end.split('|').collect();
                let idx = |v: &Vec<&str>, i: usize| -> String { v.get(i).map(|s| s.to_string()).expect("IndexOutOfRangeException") };
                let gold_time_start = today_at(&idx(&gts, 0));
                let gold_time_start1 = today_at(&idx(&gts, 1));
                let gold_time_start2 = today_at(&idx(&gts, 2));
                let gold_time_end = today_at(&idx(&gte, 0));
                let gold_time_end1 = today_at(&idx(&gte, 1));
                let gold_time_end2 = today_at(&idx(&gte, 2));
                if p.total_hurt.get() > 0 {
                    detail.add_prestige(is_win, self.room_type());
                    if clock::now() >= gold_time_start && clock::now() <= gold_time_end {
                        timex2 = GameProperties::get().time_x2;
                        detail.send_hide_message(&format!("Bạn đang thi đấu trong khung giờ vàng nên nhận được x{} Xu & Exp!", timex2));
                    }
                    if clock::now() >= gold_time_start1 && clock::now() <= gold_time_end1 {
                        timex2 = GameProperties::get().time_x2;
                        detail.send_hide_message(&format!("Bạn đang thi đấu trong khung giờ vàng nên nhận được x{} Xu & Exp!", timex2));
                    }
                    if clock::now() >= gold_time_start2 && clock::now() <= gold_time_end2 {
                        timex2 = GameProperties::get().time_x2;
                        detail.send_hide_message(&format!("Bạn đang thi đấu trong khung giờ vàng nên nhận được x{} Xu & Exp!", timex2));
                    }
                    let s = statics;
                    if is_win {
                        if self.game_type() == EGameType::Guild {
                            money_pvp = rnd::next_range(s.MONEY_MIN_RATE_WIN, s.MONEY_MAX_RATE_WIN) * timex2 + rnd::next_range(30, 35);
                            exp_pvp = rnd::next_range(s.EXP_MIN_RATE_WIN, s.EXP_MAX_RATE_WIN) * timex2 + rnd::next_range(50, 55);
                            gift_pvp = rnd::next_range(s.GIFT_MIN_RATE_WIN, s.GIFT_MAX_RATE_WIN) * 2;
                        } else {
                            money_pvp = rnd::next_range(s.MONEY_MIN_RATE_WIN, s.MONEY_MAX_RATE_WIN) * timex2;
                            exp_pvp = rnd::next_range(s.EXP_MIN_RATE_WIN, s.EXP_MAX_RATE_WIN) * timex2;
                            gift_pvp = rnd::next_range(s.GIFT_MIN_RATE_WIN, s.GIFT_MAX_RATE_WIN);
                        }
                    } else if self.game_type() == EGameType::Guild {
                        money_pvp = rnd::next_range(s.MONEY_MIN_RATE_LOSE, s.MONEY_MAX_RATE_LOSE) * timex2 + rnd::next_range(30, 35);
                        exp_pvp = rnd::next_range(s.EXP_MIN_RATE_LOSE, s.EXP_MAX_RATE_LOSE) * timex2 + rnd::next_range(50, 55);
                        gift_pvp = rnd::next_range(s.GIFT_MIN_RATE_LOSE, s.GIFT_MAX_RATE_LOSE) * 2;
                    } else {
                        money_pvp = rnd::next_range(s.MONEY_MIN_RATE_LOSE, s.MONEY_MAX_RATE_LOSE) * timex2;
                        exp_pvp = rnd::next_range(s.EXP_MIN_RATE_LOSE, s.EXP_MAX_RATE_LOSE) * timex2;
                        gift_pvp = rnd::next_range(s.GIFT_MIN_RATE_LOSE, s.GIFT_MAX_RATE_LOSE);
                    }
                    detail.add_money_igrone_all(money_pvp, false);
                    detail.add_gift_token(gift_pvp);
                    let notice_pvp = format!("Bạn nhận được {} xu, {} lễ kim & {} exp khi chiến đấu.", money_pvp, gift_pvp, exp_pvp);
                    detail.send_hide_message(&notice_pvp);
                } else {
                    detail.send_message("Không có sát thương, không nhận được thưởng.");
                }
                num4 += exp_pvp;
                let _ = money_pvp;
                if msg != "" {
                    detail.send_hide_message(msg);
                }
                if self.game_type() == EGameType::Guild {
                    bussiness::consortia_rich_add(pc.consortia_id.get(), &mut riches);
                }
                let mi = detail.match_info().expect("null: MatchInfo");
                let _rest_count = mi.rest_count.get();
                let _max_count = mi.max_count.get();
                let _grade2 = pc.grade.get();
            }
            if pc.type_vip.get() > 0 {
                num4 += 10;
                val1 += 1;
            }
            p.gain_gp.set(detail.add_gp(num4));
            p.gain_offer.set(detail.add_offer(val1));
            p.can_take_out.set(if p.team() == 1 { can_red_take_out } else { can_blue_take_out });
            pkg.write_int(p.id());
            pkg.write_bool(is_win);
            pkg.write_int(pc.grade.get());
            pkg.write_int(pc.gp.get());
            pkg.write_int(p.total_kill.get());
            pkg.write_int(num4);
            pkg.write_int(p.total_hit_target_count.get());
            pkg.write_int(p.psychic());
            pkg.write_int(if pc.type_vip.get() > 0 { 10 } else { 0 });
            pkg.write_int(0);
            pkg.write_int(cast::to_i32(gps_team));
            pkg.write_int(reward_server);
            pkg.write_int(cast::to_i32(num2));
            pkg.write_int(cast::to_i32(num3));
            pkg.write_int(0);
            pkg.write_int(reward);
            pkg.write_int(0);
            pkg.write_int(reward_server);
            pkg.write_int(p.gain_gp.get());
            pkg.write_int(val1);
            pkg.write_int(0);
            pkg.write_int(if pc.type_vip.get() > 0 { 1 } else { 0 });
            pkg.write_int(0);
            pkg.write_int(0);
            pkg.write_int(0);
            pkg.write_int(reward_server);
            pkg.write_int(p.gain_offer.get());
            pkg.write_int(p.can_take_out.get());
        }
        pkg.write_int(riches);
        self.send_to_all(&mut pkg);
        let me = self.me();
        for player in players.iter() {
            let detail = player.player_detail();
            detail.on_game_over(&me, player.team() == win_team, player.gain_gp.get(), false, detail.gp_spouse_team() > 0.0, player.blood(), self.pvp.begin_player_count.get());
        }
        let team_a = self.pvp.team_a_str.borrow().clone();
        let team_b = self.pvp.team_b_str.borrow().clone();
        let boss_war = self.boss_war_field.borrow().clone();
        self.on_game_over_log(self.room_id(), self.room_type(), self.game_type(), 0, self.pvp.begin_time.get(), clock::now(), self.pvp.begin_player_count.get(), self.map().info().id, &team_a, &team_b, "", win_team, &boss_war);
        // Rust: 30 s (C# 20 s) before the game stops: the 20 s include the result screen, and on a phone the
        // winners had no time left to turn a card.
        self.wait_time(30000);
        self.on_game_overred();
    }
    /// C#: PVPGame.cs:564 (private)
    pub fn calculate_offer(&self, player: &Rc<Player>, win_team: i32) -> i32 {
        if self.room_type() != ERoomType::Match {
            return 0;
        }
        let mut append_offer = 0;
        if self.game_type() == EGameType::Guild {
            let against_team_count = if player.team() == 1 { self.pvp.blue_team.borrow().len() as i32 } else { self.pvp.red_team.borrow().len() as i32 };
            append_offer = if player.team() != win_team { cast::to_i32(against_team_count as f64 * 0.5) } else { against_team_count };
        }
        let base_offer = player.gain_offer.get();
        let mut offer = cast::to_i32((base_offer as f32 + append_offer as f32) as f64);
        offer -= player.killed_punishment_offer();
        if app_setting_bool("DoubleEvent") {
            offer *= 2;
        }
        if offer > 1000 {
            // log.Error(...) x2
        }
        offer
    }
    /// C#: PVPGame.cs:598 (private)
    pub fn find_first_human_against_bot(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        let livings = self.find_all_turn_living();
        if !self.has_auto_bot() {
            return None;
        }
        let mut cands: Vec<Rc<dyn TurnedLivingObj>> = livings
            .into_iter()
            .filter(|l| match l.as_player() {
                Some(p) => !p.player_detail().player_character().is_auto_bot.get() && !p.player_detail().is_viewer(),
                None => false,
            })
            .collect();
        // LINQ OrderBy (stable)
        cands.sort_by_key(|l| l.tl().delay());
        let first = cands.into_iter().next();
        if let Some(f) = &first {
            let tn = &f.living().turn_num;
            tn.set(tn.get() + 1);
        }
        first
    }
    /// C#: PVPGame.cs:616
    pub fn next_turn(&self) {
        // a PVEGame has its own `NextTurn` (PVEGame.cs:1397)
        if self.is_pve {
            return self.pve_next_turn();
        }
        if self.game_state() != EGameState::Playing {
            return;
        }
        self.clear_wait_timer();
        self.clear_died_physicals();
        self.check_box();
        self.set_m_turn_index(self.m_turn_index() + 1);
        let new_boxes = self.create_box();
        for item in self.map().get_all_physical_safe() {
            item.prepare_new_turn();
        }
        let prev = self.current_living.borrow().clone();
        *self.last_turn_living.borrow_mut() = prev;
        let first = if self.m_turn_index() == 1 { self.find_first_human_against_bot() } else { None };
        let next = match first {
            Some(f) => Some(f),
            None => self.find_next_turned_living(),
        };
        *self.current_living.borrow_mut() = next;
        let current = self.current_living().expect("null: m_currentLiving");
        if current.living().vane_open() {
            self.update_wind(self.get_next_wind(), false);
        }
        if let Some(p) = current.as_player() {
            if *p.player_detail().player_character().nick_name.borrow() == self.continuous_running_player() {
                for all_fight_player in self.get_all_fight_players() {
                    all_fight_player.player_detail().send_message(&format!("Người chơi {} nhận được thêm 1 lần tấn công", self.continuous_running_player()));
                }
            }
        }
        self.minus_delays(current.tl().delay());
        current.prepare_self_turn();
        let cl = self.current_living().expect("null: CurrentLiving");
        if !cl.is_frost() && current.phys().is_living() {
            current.start_attacking();
            let l: Rc<dyn LivingObj> = current.clone();
            self.send_game_next_turn(&l, &self.me(), &new_boxes);
            if current.living().is_attacking() {
                let a: Rc<dyn IAction> = crate::actions::wait_living_attacking_action::WaitLivingAttackingAction::new(&current, self.m_turn_index(), (self.time_type.get() + 20) * 1000);
                self.add_action(&a);
            }
        }
        let nick = current.as_player().expect("null: m_currentLiving as Player").player_detail().player_character().nick_name.borrow().clone();
        self.set_continuous_running_player(&nick);
        self.on_begin_new_turn();
    }
    /// C#: PVPGame.cs:663 (a PVEGame has its own `Prepare`, PVEGame.cs:1556: `pve_prepare`)
    pub fn prepare(&self) {
        if self.is_pve {
            return self.pve_prepare();
        }
        if self.game_state() == EGameState::Inited {
            self.send_create_game();
            self.game_state.set(EGameState::Prepared);
            self.check_state(0);
        }
    }
    /// C#: PVPGame.cs:673 (override)
    pub fn pvp_remove_player(&self, gp: &Rc<dyn GamePlayer>, is_kick: bool) -> Option<Rc<Player>> {
        let player = self.base_remove_player(gp, is_kick);
        if let Some(p) = &player {
            if p.is_living() && self.game_state() != EGameState::Loading {
                let pc = gp.player_character();
                let g12 = pc.grade.get() * 12;
                gp.remove_gp(g12);
                let mut msg: Option<String> = None;
                let mut translation: Option<String> = None;
                if self.room_type() == ERoomType::Match {
                    if self.game_type() == EGameType::Guild {
                        msg = Some(LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg6", &[&g12, &15]));
                        gp.remove_offer(15);
                        let nick = pc.nick_name.borrow().clone();
                        translation = Some(LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg7", &[&nick, &g12, &15]));
                    } else if self.game_type() == EGameType::Free {
                        msg = Some(LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg6", &[&g12, &5]));
                        gp.remove_offer(5);
                        let nick = pc.nick_name.borrow().clone();
                        translation = Some(LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg7", &[&nick, &g12, &5]));
                    }
                } else {
                    msg = Some(LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg4", &[&g12]));
                    let nick = pc.nick_name.borrow().clone();
                    translation = Some(LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg5", &[&nick, &g12]));
                }
                self.send_message(gp, msg.as_deref(), translation.as_deref(), 3);
                if self.get_same_team() {
                    self.current_living().expect("null: CurrentLiving").stop_attacking();
                    self.check_state(0);
                }
            }
        }
        player
    }
    /// C#: PVPGame.cs:711 (private)
    pub fn load_kill_suit(&self, userid: i32) -> i32 {
        let mut allkill: Vec<i32> = Vec::new();
        // try { ... } catch { }
        let _ = try_catch(|| {
            let s = bussiness::get_suit_manager(userid);
            if s.user_id > 0 {
                let mut chuoi = s.kill_list.clone();
                if chuoi.encode_utf16().count() > 2 {
                    while chuoi.contains(',') {
                        let i = chuoi.find(',').unwrap();
                        let kq2 = try_parse_int(&chuoi[..i]);
                        if kq2 == 0 {
                            break;
                        }
                        allkill.push(kq2);
                        chuoi = chuoi[i + 1..].to_string();
                    }
                    if !chuoi.contains(',') {
                        let kq = try_parse_int(&chuoi);
                        if kq > 0 {
                            allkill.push(kq);
                        }
                    }
                }
            }
        });
        if !allkill.is_empty() {
            let mut kill = 0;
            for k in allkill.iter() {
                match *k {
                    1010807 => kill += 5,
                    1010808 => kill += 5,
                    1010812 => kill += 1,
                    1010814 => kill += 1,
                    1010813 => kill += 2,
                    1010815 => kill += 2,
                    1010816 => kill += 2,
                    1010822 => kill += 2,
                    1010809 => kill += 5,
                    _ => {}
                }
            }
            return kill;
        }
        0
    }
    /// C#: PVPGame.cs:797
    pub fn start_game(&self) {
        // a PVEGame has its own `StartGame` (PVEGame.cs:2032)
        if self.is_pve {
            return self.pve_start_game();
        }
        if self.game_state() != EGameState::Loading {
            return;
        }
        self.game_state.set(EGameState::Playing);
        self.clear_wait_timer();
        self.send_sync_life_time();
        let all_fight_players = self.get_all_fighting_players();
        // MapMgr.GetMapRandomPos returns a new MapPoint (copies of the lists)
        let mut map_random_pos: MapPoint = MapMgr::get_map_random_pos(self.map().info().id).expect("null: MapPoint").clone();
        let mut pkg = Packet::new(91);
        pkg.write_byte(99);
        pkg.write_int(all_fight_players.len() as i32);
        for player in all_fight_players.iter() {
            let detail = player.player_detail();
            let kill = self.load_kill_suit(detail.player_character().id.get());
            if kill > 0 {
                let mut pkg3 = Packet::new(3);
                pkg3.write_int(2);
                pkg3.write_string(&format!("Trang bị VIP giúp [{}] giảm thương thêm {}%", detail.player_character().nick_name.borrow(), kill));
                self.send_to_all_except(&mut pkg3, None);
            }
            player.reset();
            let player_point = self.get_player_point_map(&mut map_random_pos, player.team());
            player.set_xy_point(player_point);
            let phy: Rc<dyn PhysObj> = player.clone();
            self.map().add_physical(&phy);
            player.start_moving();
            player.start_game();
            pkg.write_int(player.id());
            pkg.write_int(player.x());
            pkg.write_int(player.y());
            pkg.write_int(player.direction());
            pkg.write_int(player.blood());
            pkg.write_int(player.max_blood());
            pkg.write_int(player.team());
            pkg.write_int(player.weapon().expect("null: Weapon").refinery_level());
            pkg.write_int(50);
            pkg.write_int(player.dander());
            pkg.write_int(detail.fight_buffs().len() as i32);
            for fight_buff in detail.fight_buffs().iter() {
                pkg.write_int(fight_buff.type_.get());
                pkg.write_int(fight_buff.value.get());
            }
            pkg.write_int(0);
            pkg.write_bool(player.is_frost());
            pkg.write_bool(player.is_hide());
            pkg.write_bool(player.is_no_hole());
            pkg.write_bool(false);
            pkg.write_int(0);
        }
        pkg.write_datetime(&clock::now());
        self.send_to_all(&mut pkg);
        for p in all_fight_players.iter() {
            if p.player_detail().is_viewer() {
                p.die();
            }
        }
        self.vane_loading();
        self.wait_time(all_fight_players.len() as i32 * 1000);
        self.on_game_started();
    }
    /// C#: PVPGame.cs:868 (a PVEGame has its own `StartLoading`, PVEGame.cs:2114: `pve_start_loading`)
    pub fn start_loading(&self) {
        if self.is_pve {
            return self.pve_start_loading();
        }
        if self.game_state() == EGameState::Prepared {
            self.clear_wait_timer();
            // 20 s to load (was 60), as in C#
            self.send_start_loading(20);
            self.vane_loading();
            let a: Rc<dyn IAction> = crate::actions::wait_player_loading_action::WaitPlayerLoadingAction::new(&self.me(), 21000);
            self.add_action(&a);
            self.game_state.set(EGameState::Loading);
        }
    }
    /// C#: PVPGame.cs:880 (override). Virtual: a PVEGame runs PVEGame.cs:2138.
    pub fn stop(&self) {
        if self.is_pve {
            return self.pve_stop();
        }
        if self.game_state() != EGameState::GameOver {
            return;
        }
        self.game_state.set(EGameState::Stopped);
        let players = self.get_all_fight_players();
        for p in players.iter() {
            if p.is_active() && !p.finish_take_card.get() && p.can_take_out.get() > 0 {
                self.take_card(p);
            }
        }
        self.players.borrow_mut().clear();
        self.abstract_stop();
    }
}
