//! C#: SqlDataProvider/Data/BallInfo.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/BallInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct BallInfo {
    /// C#: 5 ActionType
    pub action_type: i32,
    /// C#: 7 Amount
    pub amount: i32,
    /// C#: 9 AttackResponse
    pub attack_response: i32,
    /// C#: 11 BombPartical
    pub bomb_partical: String,
    /// C#: 13 BombSound
    pub bomb_sound: String,
    /// C#: 15 Crater
    pub crater: String,
    /// C#: 17 Delay
    pub delay: i32,
    /// C#: 19 DragIndex
    pub drag_index: i32,
    /// C#: 21 FlyingPartical
    pub flying_partical: String,
    /// C#: 23 HasTunnel
    pub has_tunnel: bool,
    /// C#: 25 ID
    pub id: i32,
    /// C#: 27 IsSpin
    pub is_spin: bool,
    /// C#: 29 Mass
    pub mass: i32,
    /// C#: 31 Name
    pub name: String,
    /// C#: 33 Power
    pub power: f64,
    /// C#: 35 Radii
    pub radii: i32,
    /// C#: 37 Shake
    pub shake: bool,
    /// C#: 39 ShootSound
    pub shoot_sound: String,
    /// C#: 41 SpinV
    pub spin_v: i32,
    /// C#: 43 SpinVA
    pub spin_va: f64,
    /// C#: 45 Weight
    pub weight: i32,
    /// C#: 47 Wind
    pub wind: i32,
}

impl BallInfo {
    /// C#: SqlDataProvider/Data/BallInfo.cs:49
    pub fn is_special(&self) -> bool {
        matches!(
            self.id,
            1 | 3 | 5 | 16 | 59 | 64 | 97 | 98 | 110 | 117 | 10001 | 10002 | 10003 | 10004 | 10005 | 10006 | 10007 | 10008 | 10009 | 10010 | 10011
                | 10012 | 10013 | 10014 | 10015 | 10016 | 10017 | 10018 | 10019 | 10020 | 10021 | 10022 | 10023
        )
    }
}
