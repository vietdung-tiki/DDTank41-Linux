//! C#: SqlDataProvider/Data/PveInfo.cs (complete). Manager-owned template data, shared as `&'static`.

/// C#: SqlDataProvider/Data/PveInfo.cs:5
#[derive(Clone, Debug, Default)]
pub struct PveInfo {
    pub advice_tips: String,
    pub boss_fight_need_money: String,
    pub description: String,
    /// Never read from the DB (`SP_PveInfos_All` has no Epic columns): always null.
    pub epic_game_script: Option<String>,
    pub epic_template_ids: Option<String>,
    /// `reader["HardGameScript"] as string`: DBNull -> null.
    pub hard_game_script: Option<String>,
    pub hard_template_ids: String,
    pub id: i32,
    pub level_limits: i32,
    pub name: String,
    pub normal_game_script: Option<String>,
    pub normal_template_ids: String,
    pub ordering: i32,
    pub pic: String,
    pub simple_game_script: Option<String>,
    pub simple_template_ids: String,
    pub terror_game_script: Option<String>,
    pub terror_template_ids: String,
    pub type_: i32,
    pub last_floor: String,
}

impl PveInfo {
    /// C#: PveInfo.cs:47 GetPrice. `int.Parse` of a missing part (IndexOutOfRange) or of a bad
    /// number (FormatException) throws.
    pub fn get_price(&self, selected_level: i32) -> i32 {
        let mut money = 1;
        let split: Vec<&str> = self.boss_fight_need_money.split('|').collect();
        if !split.is_empty() && (0..=4).contains(&selected_level) {
            let i = selected_level as usize;
            let s = split.get(i).unwrap_or_else(|| panic!("IndexOutOfRangeException: BossFightNeedMoney[{i}]"));
            money = s.trim().parse::<i32>().unwrap_or_else(|_| panic!("FormatException: '{s}'"));
        }
        money
    }
}
