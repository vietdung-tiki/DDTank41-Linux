//! C# numeric conversions with .NET 8 x64 semantics (the servers run on amd64).

/// `(int)x` for a double: truncation; NaN or out of range gives int.MinValue (cvttsd2si).
pub fn to_i32(x: f64) -> i32 {
    if x.is_nan() || x >= 2147483648.0 || x <= -2147483649.0 {
        i32::MIN
    } else {
        x as i32
    }
}

/// `(int)x` for a float.
pub fn f32_to_i32(x: f32) -> i32 {
    to_i32(x as f64)
}

/// `(long)x` for a double: NaN or out of range gives long.MinValue.
pub fn to_i64(x: f64) -> i64 {
    if x.is_nan() || x >= 9.2233720368547758e18 || x < -9.2233720368547758e18 {
        i64::MIN
    } else {
        x as i64
    }
}

/// `Convert.ToInt32(double)`: round half to even, then convert (OverflowException -> panic).
pub fn convert_to_i32(x: f64) -> i32 {
    let r = x.round_ties_even();
    assert!(r >= i32::MIN as f64 && r <= i32::MAX as f64, "OverflowException: Convert.ToInt32");
    r as i32
}
