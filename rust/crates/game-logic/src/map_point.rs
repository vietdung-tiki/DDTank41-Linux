//! C#: Game.Logic/MapPoint.cs (complete). Spawn points of a map, owned by MapMgr (`&'static MapPoint`).

use crate::prelude::*;

/// C#: MapPoint.cs:6
#[derive(Clone, Debug, Default)]
pub struct MapPoint {
    /// C#: 8 posX (property `PosX`)
    pub pos_x: Vec<Point>,
    /// C#: 10 posX1 (property `PosX1`)
    pub pos_x1: Vec<Point>,
}
