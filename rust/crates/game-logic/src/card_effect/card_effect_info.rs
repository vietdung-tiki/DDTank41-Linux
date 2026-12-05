//! C#: Game.Logic/CardEffect/CardEffectInfo.cs (complete).

/// C#: CardEffect/CardEffectInfo.cs:3 (mutable bag, shared as `Rc<CardEffectInfo>`)
#[derive(Debug, Default)]
pub struct CardEffectInfo {
    /// C#: 5 AddMaxBloodValue
    pub add_max_blood_value: std::cell::Cell<i32>,
}
