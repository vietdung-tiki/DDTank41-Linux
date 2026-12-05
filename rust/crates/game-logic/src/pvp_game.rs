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

impl BaseGame {
    /// C#: PVPGame.cs:84 constructor: `new_base` then the PVPGame ctor body.
    pub fn new_pvp(id: i32, room_id: i32, red: &[Rc<dyn GamePlayer>], blue: &[Rc<dyn GamePlayer>], map: Rc<Map>, room_type: ERoomType, game_type: EGameType, time_type: i32) -> Rc<BaseGame> {
        todo!("C#: PVPGame.cs:84")
    }

    /// C#: PVPGame.cs:70 property `ContinuousRunningPlayer`
    pub fn continuous_running_player(&self) -> String { self.pvp.continuous_nick.borrow().clone() }
    pub fn set_continuous_running_player(&self, value: &str) { *self.pvp.continuous_nick.borrow_mut() = value.to_string() }
    /// C#: PVPGame.cs:82 property `CurrentPlayer` (get)
    pub fn current_player(&self) -> Option<Rc<Player>> {
        todo!("C#: PVPGame.cs:82")
    }
    /// C#: PVPGame.cs:596 property `HasAutoBot` (get)
    pub fn has_auto_bot(&self) -> bool {
        todo!("C#: PVPGame.cs:596")
    }
    /// C#: PVPGame.cs:144 (override)
    pub fn take_card(&self, player: &Rc<Player>) -> bool {
        todo!("C#: PVPGame.cs:144")
    }
    /// C#: PVPGame.cs:158 (override)
    pub fn take_card_index(&self, player: &Rc<Player>, index: i32, is_auto: bool) -> bool {
        todo!("C#: PVPGame.cs:158")
    }
    /// C#: PVPGame.cs:203 (private)
    pub fn calculate_experience(&self, player: &Rc<Player>, win_team: i32, reward: &mut i32, reward_server: &mut i32) -> i32 {
        todo!("C#: PVPGame.cs:203")
    }
    /// C#: PVPGame.cs:252 (private)
    pub fn calculate_guild_match_result(&self, players: &[Rc<Player>], win_team: i32) -> i32 {
        todo!("C#: PVPGame.cs:252")
    }
    /// C#: PVPGame.cs:302
    pub fn can_game_over(&self) -> bool {
        todo!("C#: PVPGame.cs:302")
    }
    /// C#: PVPGame.cs:325 (override)
    pub fn check_state(&self, delay: i32) {
        todo!("C#: PVPGame.cs:325")
    }
    /// C#: PVPGame.cs:330
    pub fn game_over(&self) {
        todo!("C#: PVPGame.cs:330")
    }
    /// C#: PVPGame.cs:564 (private)
    pub fn calculate_offer(&self, player: &Rc<Player>, win_team: i32) -> i32 {
        todo!("C#: PVPGame.cs:564")
    }
    /// C#: PVPGame.cs:598 (private)
    pub fn find_first_human_against_bot(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        todo!("C#: PVPGame.cs:598")
    }
    /// C#: PVPGame.cs:616
    pub fn next_turn(&self) {
        todo!("C#: PVPGame.cs:616")
    }
    /// C#: PVPGame.cs:663
    pub fn prepare(&self) {
        todo!("C#: PVPGame.cs:663")
    }
    /// C#: PVPGame.cs:673 (override)
    pub fn pvp_remove_player(&self, gp: &Rc<dyn GamePlayer>, is_kick: bool) -> Option<Rc<Player>> {
        todo!("C#: PVPGame.cs:673")
    }
    /// C#: PVPGame.cs:711 (private)
    pub fn load_kill_suit(&self, userid: i32) -> i32 {
        todo!("C#: PVPGame.cs:711")
    }
    /// C#: PVPGame.cs:797
    pub fn start_game(&self) {
        todo!("C#: PVPGame.cs:797")
    }
    /// C#: PVPGame.cs:868
    pub fn start_loading(&self) {
        todo!("C#: PVPGame.cs:868")
    }
    /// C#: PVPGame.cs:880 (override)
    pub fn stop(&self) {
        todo!("C#: PVPGame.cs:880")
    }
}
