//! C#: Game.Logic/Phy/Maths/EulerVector.cs (complete).

/// C#: Phy/Maths/EulerVector.cs:3. A class in C#, but always owned by one BombObject: held by value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EulerVector {
    pub x0: f32,
    pub x1: f32,
    pub x2: f32,
}

impl EulerVector {
    /// C#: EulerVector.cs:11
    pub fn new(x0: i32, x1: i32, x2: f32) -> Self {
        EulerVector { x0: x0 as f32, x1: x1 as f32, x2 }
    }

    /// C#: EulerVector.cs:18
    pub fn clear(&mut self) {
        self.x0 = 0.0;
        self.x1 = 0.0;
        self.x2 = 0.0;
    }

    /// C#: EulerVector.cs:25
    pub fn clear_motion(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
    }

    /// C#: EulerVector.cs:31 (semi-implicit Euler, float, no FMA).
    pub fn compute_one_euler_step(&mut self, m: f32, af: f32, f: f32, dt: f32) {
        self.x2 = (f - af * self.x1) / m;
        self.x1 += self.x2 * dt;
        self.x0 += self.x1 * dt;
    }

    /// C#: EulerVector.cs:38 (float formatting is .NET's; only used in logs).
    pub fn to_string(&self) -> String {
        format!("x:{},v:{},a{}", self.x0, self.x1, self.x2)
    }
}
