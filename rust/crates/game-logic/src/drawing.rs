//! System.Drawing value types (`Point`, `PointF`, `Rectangle`) with .NET semantics.

/// System.Drawing.Point. `Point.Empty` = (0, 0).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const EMPTY: Point = Point { x: 0, y: 0 };

    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    /// `Point.IsEmpty`.
    pub fn is_empty(&self) -> bool {
        self.x == 0 && self.y == 0
    }

    /// `Point.Offset(dx, dy)`.
    pub fn offset(&mut self, dx: i32, dy: i32) {
        self.x = self.x.wrapping_add(dx);
        self.y = self.y.wrapping_add(dy);
    }

    /// PointHelper.Distance(this Point, Point) (Phy/Maths/PointHelper.cs:8).
    pub fn distance(&self, target: Point) -> f64 {
        let dx = self.x - target.x;
        let dy = self.y - target.y;
        ((dx * dx + dy * dy) as f64).sqrt()
    }

    /// PointHelper.Distance(this Point, int, int) (PointHelper.cs:15).
    pub fn distance_xy(&self, tx: i32, ty: i32) -> f64 {
        let dx = self.x - tx;
        let dy = self.y - ty;
        ((dx * dx + dy * dy) as f64).sqrt()
    }

    /// PointHelper.Length(this Point) (PointHelper.cs:22).
    pub fn length(&self) -> f64 {
        ((self.x * self.x + self.y * self.y) as f64).sqrt()
    }

    /// PointHelper.Normalize(this Point, int len) (PointHelper.cs:32):
    /// `new Point((int)((double)(X * len) / Length()), (int)((double)(Y * len) / Length()))`.
    pub fn normalize(&self, len: i32) -> Point {
        let l = self.length();
        Point {
            x: crate::cast::to_i32((self.x.wrapping_mul(len)) as f64 / l),
            y: crate::cast::to_i32((self.y.wrapping_mul(len)) as f64 / l),
        }
    }
}

/// System.Drawing.PointF.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

impl PointF {
    pub fn new(x: f32, y: f32) -> Self {
        PointF { x, y }
    }

    /// PointHelper.Length(this PointF) (PointHelper.cs:27): `Math.Sqrt(X * X + Y * Y)` (float products).
    pub fn length(&self) -> f64 {
        ((self.x * self.x + self.y * self.y) as f64).sqrt()
    }

    /// PointHelper.Normalize(this PointF, float len) (PointHelper.cs:38).
    pub fn normalize(&self, len: f32) -> PointF {
        let l = self.length();
        PointF { x: ((self.x * len) as f64 / l) as f32, y: ((self.y * len) as f64 / l) as f32 }
    }
}

/// System.Drawing.Rectangle (X, Y, Width, Height; Right = X + Width, Bottom = Y + Height).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rectangle {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rectangle {
    pub const EMPTY: Rectangle = Rectangle { x: 0, y: 0, width: 0, height: 0 };

    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Rectangle { x, y, width, height }
    }

    pub fn left(&self) -> i32 {
        self.x
    }

    pub fn top(&self) -> i32 {
        self.y
    }

    pub fn right(&self) -> i32 {
        self.x.wrapping_add(self.width)
    }

    pub fn bottom(&self) -> i32 {
        self.y.wrapping_add(self.height)
    }

    pub fn is_empty(&self) -> bool {
        self.x == 0 && self.y == 0 && self.width == 0 && self.height == 0
    }

    /// `rect.Offset(dx, dy)` (mutates, like the C# struct method).
    pub fn offset(&mut self, dx: i32, dy: i32) {
        self.x = self.x.wrapping_add(dx);
        self.y = self.y.wrapping_add(dy);
    }

    /// `Rectangle.Intersect(a, b)`: empty when they do not overlap; zero-size results allowed.
    pub fn intersect_of(a: Rectangle, b: Rectangle) -> Rectangle {
        let x1 = a.x.max(b.x);
        let x2 = a.right().min(b.right());
        let y1 = a.y.max(b.y);
        let y2 = a.bottom().min(b.bottom());
        if x2 >= x1 && y2 >= y1 {
            Rectangle::new(x1, y1, x2 - x1, y2 - y1)
        } else {
            Rectangle::EMPTY
        }
    }

    /// `rect.Intersect(other)` (instance form, mutates).
    pub fn intersect(&mut self, other: Rectangle) {
        *self = Rectangle::intersect_of(*self, other);
    }

    /// `rect.IntersectsWith(r)`.
    pub fn intersects_with(&self, r: Rectangle) -> bool {
        r.x < self.right() && self.x < r.right() && r.y < self.bottom() && self.y < r.bottom()
    }

    /// `rect.Contains(x, y)`.
    pub fn contains(&self, x: i32, y: i32) -> bool {
        self.x <= x && x < self.right() && self.y <= y && y < self.bottom()
    }
}
