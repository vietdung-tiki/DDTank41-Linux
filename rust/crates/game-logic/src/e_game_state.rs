//! C#: Game.Logic/eGameState.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eGameState.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EGameState(pub i32);

impl EGameState {
    pub const Inited: Self = Self(0);
    pub const Prepared: Self = Self(1);
    pub const Loading: Self = Self(2);
    pub const GameStartMovie: Self = Self(3);
    pub const GameStart: Self = Self(4);
    pub const Playing: Self = Self(5);
    pub const GameOverMovie: Self = Self(6);
    pub const PrepareGameOver: Self = Self(7);
    pub const GameOver: Self = Self(8);
    pub const TryAgain: Self = Self(9);
    pub const Stopped: Self = Self(10);
    pub const SessionPrepared: Self = Self(11);
    pub const ALLSessionStopped: Self = Self(12);
    pub const Waiting: Self = Self(13);
}
