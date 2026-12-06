//! `Console.WriteLine` and log4net output of the C# server. The replay harness mutes the console
//! lines (they are not part of the protocol) and can collect the error logs.

use std::cell::Cell;

thread_local! {
    static MUTED: Cell<bool> = const { Cell::new(false) };
}

/// Mutes [`console_line`] on this thread (replay harness).
pub fn mute(on: bool) {
    MUTED.with(|m| m.set(on));
}

/// C# `Console.WriteLine(text)`.
pub fn console_line(text: &str) {
    if !MUTED.with(|m| m.get()) {
        println!("{text}");
    }
}
