# Fighting.Service + Game.Logic in Rust: plan and porting rules

Goal: replace Fighting.Service (Fighting.Server + the Game.Logic battle engine it hosts) with a Rust
binary that Road (still .NET) cannot tell apart, verified by **deterministic replay**: the C# engine
and the Rust engine run the same scripted battle with the same seed and virtual clock, and must emit
byte-identical packets.

References (read before porting anything):
- `docs/rust/fighting-protocol.md`: Road <-> Fighting TCP protocol, startup, managers, threading.
- `docs/rust/game-logic-engine.md`: scheduler, physics, object model, events, effects, RNG/clock inventory.
- `docs/rust/game-logic-sizing.md`: every Game.Logic file, PVP-core / conditional / PVE-only.

Scope: Fighting only ever builds `BattleGame : PVPGame` (never PVE). Pet effects are unreachable in
Fighting today (PetMgr is never initialised there, so a player with a pet makes game creation fail;
the Rust port keeps that behaviour). So the port covers the PVP core, equip/gem effects
(`Effects/`), card effects (`CardEffect/`), spells, commands, actions, AutoBot. PVE classes, NPC/boss
AI and pet effects come later with the Road port.

## Phases

1. **C# determinism hooks + harness** (`tools/FightHarness`, see engine.md 4.8): `SqlDataProvider/Determinism/Det.cs`
   (shared seeded Random, virtual tick, virtual now; all null in production), the one-line edits it
   lists, and a single-threaded driver that builds a `BattleGame` with fake players, feeds a script of
   inputs by Update index and writes every outgoing packet as a trace.
2. **Rust skeleton** (`rust/crates/game-logic`): every struct with all its fields, every method signature
   with a `todo!()` body, compiling. Done once, by one author, so signatures are consistent.
3. **Bodies, in parallel**: one agent per group of files fills the `todo!()`s, translating the C# literally.
4. **Rust harness + diff loop**: same scripts, compare traces, fix until identical over many seeds.
5. **Fighting server shell** (`rust/crates/fighting`): TCP protocol, rooms, matchmaking, managers from the DB,
   `DDTANK_FIGHT_IMPL=rust` in deploy/docker.

## Porting rules (every agent follows these exactly)

### Translate literally
Port the C# statement by statement, same order, same branches, same bugs. Do not "fix" or simplify:
dead code that consumes random numbers or sends packets must stay; discarded results, missing
unsubscribes, swapped arguments, wrong conditions stay (comment them `// C# quirk: ...`). Keep C#
names in snake_case (`m_blood` -> `blood`, `SendGameUpdateHealth` -> `send_game_update_health`,
obfuscated `method_10` stays `method_10`). Each Rust item gets a `/// C#: File.cs:line` pointer.

### Numbers
| C# | Rust |
|---|---|
| `int`, `uint`, `long`, `short`, `byte`, `sbyte` | `i32`, `u32`, `i64`, `i16`, `u8`, `i8` |
| `float`, `double` | `f32`, `f64`: never widen or narrow where C# does not |
| unchecked overflow | plain operators; the crate builds with `overflow-checks = false` |
| `(int)x` from float/double | `crate::cast::to_i32(x)` (x64 .NET 8: NaN or out of range -> i32::MIN) |
| `(int)` of long, etc. | `as` |
| `Math.Round(x)` | `x.round_ties_even()`; `Math.Round(x, MidpointRounding.AwayFromZero)` -> `x.round()` |
| `Math.Floor/Ceiling/Abs/Sqrt/Sin/Cos/Pow/Atan2` | the same f64 method (same libm on Linux) |
| `a / b`, `a % b` on ints | same operators (truncating); `/ 0` panics like DivideByZeroException |
| `x << n` | `x.wrapping_shl(n as u32)` (C# masks the count to 5/6 bits) |
| `Convert.ToInt32(double)` | round half to even, then cast |

### Objects, nulls, mutation
- One battle runs on one thread. Shared objects are `Rc<T>`; C# `null`able references are `Option<Rc<T>>`.
- Mutable fields live in `Cell<T>` (Copy types) or `RefCell<T>`. **Never hold a `RefCell` borrow across a
  call** that could run other game code (events, effects, sends, virtual methods): copy what you need out
  of the borrow first. C# collections modified while iterated are iterated over a snapshot only where
  C# does (e.g. `ToArray()`); otherwise clone into a Vec before looping only if the loop body can't
  mutate it in C# either.
- Objects that need to pass `this` hold `me: Weak<Self>` (built with `Rc::new_cyclic`); `self.me()` upgrades.
- Inheritance -> composition + traits. Base data is embedded (`Player { tl: TurnedLivingData { living:
  LivingData { phys: PhysicsData, .. }, .. }, .. }`); virtual methods are trait methods (`PhysObj`,
  `LivingObj`), overridable, with the base implementation in a free function `fn base_x(this, ..)` so an
  override can call `base.X()`. `is`/`as` casts are `as_player()`, `as_living()`, ... returning `Option`.
- Classes that do not exist in PVP (SimpleNpc, SimpleBoss, Ball, Layer, ...) are not ported yet: a test
  like `living is SimpleBoss` becomes `false` with `// PVE only`, and a method only PVE calls is left out.

### Exceptions
C# `throw` (and runtime exceptions: null dereference, index out of range, invalid cast, KeyNotFound)
-> `panic!`. A C# `try { } catch { }` -> `crate::try_catch(|| { .. })` at the same place (catch_unwind;
state changed before the throw stays changed, as in C#). Where the C# would throw a
NullReferenceException, `.unwrap()`/`.expect("null: ...")` reproduces it.

### Collections (exact .NET order)
- `List<T>`/`ArrayList`/arrays -> `Vec<T>`. `List.Sort`/`Array.Sort` -> `ddt_core::net::net_sort_by` (introsort,
  unstable: ties land where .NET puts them). LINQ `OrderBy`/`ThenBy` -> Rust's stable `sort_by`.
- `Dictionary<K,V>` -> `ddt_core::net::NetDict` (freed slots reused last-freed-first, so iteration order
  matches). `HashSet<T>` -> `NetSet`. Never use std HashMap/HashSet where iteration order is observable.
- LINQ: keep the evaluation order and laziness that matter (e.g. `First` stops early).

### Randomness and time (engine.md section 4)
- Every `Random`/`ThreadSafeRandom`/`new Random()` draw -> `crate::rnd::next()`, `next_max(n)`,
  `next_range(a, b)`, `next_double()`: one shared stream per thread (a seeded `NetRandom` under the
  harness, randomly seeded in production). Draw in exactly the C# order, keep `&&`/`||` short-circuits.
- `TickHelper.GetTickCount()` -> `crate::clock::ticks()` (ms); `DateTime.Now` -> `crate::clock::now()`.

### Events
C# events -> `crate::event::Event<A>` fields. `x.Ev += Handler` -> `x.ev.add(HandlerKey::of(&*self_rc,
"Handler"), closure)`; `-=` -> `remove(key)` (removes the last equal one); raising -> `raise(&args)`
(snapshot semantics). `ref int` parameters become `&Cell<i32>` inside the args.

### Packets and the outside world
- `GSPacketIn` -> `ddt_core::packet::Packet` (same Write*/Read* names in snake_case).
- `IGamePlayer` -> trait `GamePlayer` (crates/game-logic/src/igame_player.rs); the Fighting server's
  ProxyPlayer and the harness's fake player implement it. Game broadcasts go through it, as in C#.
- Managers (MapMgr, BallMgr, ItemMgr, PropItemMgr, BallConfigMgr, DropMgr, WindMgr, LanguageMgr, ...) are
  read-only data loaded once (`crate::mgr::*`); the loader reads the same stored procedures and files.
  WindMgr's PNG wind pictures are rendered by SkiaSharp in C#: the Rust port sends its own PNGs and the
  trace comparison ignores those bytes.

### Done means
`cargo build` with no warnings in your files, no `todo!()` left in them, and (phase 4) the replay
traces identical.
