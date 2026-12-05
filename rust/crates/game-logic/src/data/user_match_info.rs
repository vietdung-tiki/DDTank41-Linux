//! C#: SqlDataProvider/Data/UserMatchInfo.cs (only the members the battle code uses).
//! Owned by a game object, mutated during the fight: `Rc<T>` with `Cell`/`RefCell` fields.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/UserMatchInfo.cs:3
#[derive(Debug, Default)]
pub struct UserMatchInfo {
    /// C#: 67 DailyLeagueFirst
    pub daily_league_first: Cell<bool>,
    /// C#: 80 DailyLeagueLastScore
    pub daily_league_last_score: Cell<i32>,
    /// C#: 119 ID
    pub id: Cell<i32>,
    /// C#: 132 maxCount
    pub max_count: Cell<i32>,
    /// C#: 158 restCount
    pub rest_count: Cell<i32>,
    /// C#: 184 UserID
    pub user_id: Cell<i32>,
}
// Not used by the battle code, not ported: addDayPrestge, dailyGameCount, dailyScore, dailyWinCount, rank, totalPrestige, weeklyGameCount, weeklyRanking, weeklyScore, leagueGrade, leagueItemsGet, WeeklyWinCount
