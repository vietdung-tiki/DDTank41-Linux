# game-logic: design of the skeleton

Read this together with `docs/rust/FIGHTING_PLAN.md` (porting rules) and
`docs/rust/game-logic-engine.md` (what the engine does). This file says how the C# shapes were mapped
onto Rust in the phase-2 skeleton, so that everyone filling bodies writes the same Rust.

Every Rust item carries `/// C#: File.cs:LINE`. A body that still needs porting is
`todo!("C#: File.cs:LINE")`: open that line, translate it statement by statement, delete the `todo!`.
Do not change a declared signature unless you fix every caller in the same change.

## 1. Module tree

The tree mirrors `Game.Logic/` with snake_case file names (`Phy/Object/TurnedLiving.cs` ->
`src/phy/object/turned_living.rs`). Additions:

| Rust | What |
|---|---|
| `src/data/` | SqlDataProvider/Data types the battle reads (only the members it uses) + their enums |
| `src/mgr/` | managers (BallMgr, MapMgr, ItemMgr, LanguageMgr, GameProperties, DB hooks in `bussiness.rs`, ...) |
| `src/battle_game.rs` | the room side of `BattleGame` (trait `BattleRoom`), see 6 |
| `src/phy/object/delegates.rs` | all C# delegate types and event argument structs |
| `src/drawing.rs` | `Point`, `PointF`, `Rectangle` with .NET semantics, plus PointHelper |
| `cast.rs`, `clock.rs`, `event.rs`, `rnd.rs` | casts, virtual clock, events, the shared random stream |

Every file starts with `use crate::prelude::*;`. The prelude re-exports std (`Rc`, `Weak`, `Cell`,
`RefCell`, `Any`, `TypeId`), `Packet`, `NetDict`/`NetSet`, `NaiveDateTime`, and every type, trait and
enum of the crate. The modules that hold base bodies are exported by name: `physics`, `living`,
`turned_living`, `bomb_object`, `physical_obj`, `abstract_effect`, `base_player_effect`,
`abstract_card_effect`, `base_card_effect`, `base_action`, `base_game`, `pvp_game`, `bussiness`.

`lib.rs` silences `dead_code`, `unused_variables`, ... crate-wide under a "SKELETON PHASE" banner.
Remove it when the bodies are in (the plan requires no warnings).

## 2. Type mapping

| C# | Rust |
|---|---|
| `eRoomType`, every enum | newtype `ERoomType(pub i32)` with C#-cased consts: `ERoomType::Match`, `.0` = the int. Any int value is representable, as in C# |
| class reference param | `&Rc<T>` / `&Rc<dyn Trait>` (`Living` -> `&Rc<dyn LivingObj>`, `Player` -> `&Rc<Player>`) |
| reference return | `Option<Rc<T>>` (C# may return null); field: `RefCell<Option<Rc<T>>>` |
| nullable param that C# really passes null to | `Option<&Rc<T>>` (e.g. `except`, `set_map(None)`, `Tile::dig` surface/border) |
| manager-owned data (BallInfo, ItemTemplateInfo, MapInfo, CardBuffInfo, DropItem, crater `Tile`, MapPoint) | `&'static T` (leaked once by the manager) |
| per-game mutable data (ItemInfo, PlayerInfo, BufferInfo, LivingConfig, FightBufferInfo, PetEffectInfo) | `Rc<T>` with `Cell`/`RefCell` fields |
| `int`/`bool`/... field | `Cell<i32>`/`Cell<bool>`; `string` field `RefCell<String>`; `string` param `&str`, return `String` |
| `List<T>`, `T[]`, `ArrayList` | param `&[T]`, return `Vec<T>`, field `RefCell<Vec<T>>` |
| `Dictionary<K,V>` / `HashSet<T>` | `NetDict<K,V>` / `NetSet<T>` (never std HashMap: .NET iteration order) |
| `HashSet<Physics>` | `NetSet<PhysRef>` (`PhysRef` compares `Rc<dyn PhysObj>` by address) |
| `ref`/`out` param | `&mut T` |
| `GSPacketIn` | `ddt_core::packet::Packet`, passed `&mut Packet` |
| `Point`, `PointF`, `Rectangle`, `DateTime` | Copy structs in `drawing.rs`, `NaiveDateTime` |
| `Type` (for `GetAllOfType(typeof(X))`) | `TypeId::of::<X>()` |
| `Random` fields, `rand.Next(100)` | removed; `crate::rnd::next_max(100)` (one shared stream) |
| `TickHelper.GetTickCount()` / `DateTime.Now` | `crate::clock::ticks()` / `crate::clock::now()` |
| `LanguageMgr.GetTranslation(id, a, b)` | `LanguageMgr::get_translation(id, &[&a, &b])` |
| `bool.ToString()` in packets/strings | write `"True"`/`"False"` (C# casing!) |

Names: C# `m_blood`/`_blood` -> field `blood`; `SendGameUpdateHealth` -> `send_game_update_health`;
keyword clashes get `_` (`type_`, `box`). Overloads get descriptive suffixes:
`die`/`die_delay`/`die_delay_send`/`die_send`, `add_blood`/`add_blood_type`/`add_blood_delay`,
`set_xy`/`set_xy_point`, `find_players`/`find_players_xy`/`find_players_range`/`find_players_rect`,
`new`/`new_<extra params>` for constructors. A property setter whose name collides with a method
gets `_prop` (`set_dander_prop` is the `Dander` setter, `set_dander` is the method). C# `new` hiding
is an inherent method with the same name (`Player::shoot_count`, `Player::config` hide the base ones:
call through the right type).

## 3. Object model (Physics -> Living -> TurnedLiving -> Player)

C# inheritance becomes **embedded data + a trait per level + base bodies as free functions**.

```text
Player { me: Weak<Player>, tl: TurnedLivingData, ..Player fields }
  Deref -> TurnedLivingData { living: LivingData, .. }
    Deref -> LivingData { phys: PhysicsData, .., game: Weak<BaseGame>, effect_list, events.. }
      Deref -> PhysicsData { id, x, y, map: Weak<Map>, .. }

trait PhysObj: Any                { fn phys(&self) -> &PhysicsData; fn me_phys(&self) -> Rc<dyn PhysObj>; casts; virtuals }
trait LivingObj: PhysObj          { fn living(&self) -> &LivingData; fn me_living(&self) -> Rc<dyn LivingObj>; virtuals; non-virtuals }
trait TurnedLivingObj: LivingObj  { fn tl(&self) -> &TurnedLivingData; fn me_turned(..); .. }
```

- **Fields**: `player.blood` works through `Deref`. Trivial properties are accessor methods on the
  data struct (`living.blood()`, `living.set_blood(v)`); non-trivial ones are trait methods.
- **Virtual methods** (C# `virtual`/`abstract`) are *required* trait methods. Every concrete type lists
  every one of them in its `impl`, either with its own override or by calling the nearest base body:
  `fn die_delay(&self, d: i32) { living::base_die_delay(self, d) }`. Never rely on a trait default for
  a virtual.
- **Base bodies** are free functions `physics::base_x`, `living::base_x`, `turned_living::base_x`,
  generic over the trait: `pub fn base_die<T: LivingObj + ?Sized>(this: &T)`. C# `base.Die()` inside
  an override is `living::base_die(self)`. Inside a base body, calls to other virtuals go through
  `this.x()` so they dispatch to the override, exactly like C#.
- **Non-virtual methods** are *provided* trait methods (bodies in the trait). Never override them.
- **`this`**: `self.me_living()` (or `me_phys()`, `me_turned()`, `Player::me()`) gives the `Rc` to pass
  around. Objects are created with `Rc::new_cyclic` so `me` is set before anyone sees them.
- **Casts**: `x is Player` -> `x.as_player().is_some()`, `x as Player` -> `x.as_player()` (also
  `as_living`, `as_turned_living`, `as_box`, `as_simple_bomb`, `as_physical_obj`, `as_bomb_object`,
  and the PVE `as_simple_npc`, `as_simple_boss` (true for a wing boss too), `as_simple_wing_boss`,
  `as_layer`, `as_layer_top`, `as_ball`, `as_board`, `as_transmission_gate`).
- **Back references** are `Weak` (object -> map, living -> game, effect -> living); the owner holds
  the strong `Rc` (game -> map/players/livings, living -> its effect lists). `living.game()` upgrades
  and panics like a C# null dereference if the game is gone.

The other hierarchies use the same pattern: `PhysicalObj` (`PhysicalObjData` + `PhysicalObject`;
only `GameBox` in PVP), `BombObject` (`BombObjectData` + `BombObj`; only `SimpleBomb`).

### Worked example 1: a Living method

C# (`Living.cs:1720`, non-virtual):

```csharp
public void SetSeal(bool state)
{
    if (m_isSeal != state)
    {
        m_isSeal = state;
        if (m_syncAtTime)
        {
            m_game.SendGamePlayerProperty(this, "silenceMany", state.ToString());
        }
    }
}
```

Rust (provided method of `trait LivingObj` in `phy/object/living.rs`):

```rust
/// C#: Living.cs:1720
fn set_seal(&self, state: bool) {
    let l = self.living();
    if l.is_seal.get() != state {
        l.is_seal.set(state);
        if l.sync_at_time.get() {
            // bool.ToString() is "True"/"False"
            let s = if state { "True" } else { "False" };
            l.game().send_game_player_property(&self.me_living(), "silenceMany", s);
        }
    }
}
```

An override of a virtual, e.g. `Player.Die()` calling `base.Die()` (`Player.cs:671`), goes in
`impl PhysObj for Player { fn die(&self) { ...; living::base_die(self); ... } }`. Note that `die`
is declared in `PhysObj` (the C# `virtual` is on Physics); `Living.Die` is the base body
`living::base_die`, `Physics.Die` is `physics::base_die`.

## 4. Events

C# events are `crate::event::Event<A>` fields (on `LivingData`, `Player`, `BaseGame`). One-argument
delegates use the argument directly (`Event<Rc<dyn LivingObj>>`, `Event<Rc<Player>>`,
`Event<Rc<BaseGame>>`); several arguments use the structs in `delegates.rs`
(`LivingTakedDamageArgs`, `KillLivingArgs`, `LivingMakeDamageArgs`, `PlayerSecondWeaponArgs`,
`GameOverLogArgs`). A `ref int` argument is a `Cell<i32>` in the struct: handlers `set` it, the raiser
reads it after `raise`, which is how C# sees the changed ref value.

- `x.Ev += Handler` -> `x.ev.add(HandlerKey::of(&*me, "Handler"), closure)`. The key is (address of
  the target object, method name), which is what C# delegate equality compares. The closure captures
  a **strong** `Rc` of the target: a C# delegate keeps its target alive too.
- `x.Ev -= Handler` -> `x.ev.remove(HandlerKey::of(self, "Handler"))` (removes the last equal entry;
  nothing if absent). `HandlerKey::of(self, ..)` and `HandlerKey::of(&*rc, ..)` are equal because
  `self` points into the `Rc` allocation.
- `Ev?.Invoke(a)` / `if (Ev != null) Ev(a)` -> `ev.raise(&a)` (snapshot: handlers added/removed while
  raising only affect later raises). `ev.is_set()` is `Ev != null`.
- Callbacks stored for later (`LivingCallBack`, `LivingCallBackHandle`) are `Rc<dyn Fn()>` /
  `Rc<dyn Fn(&Rc<dyn LivingObj>)>`.

### Worked example 2: effect subscribe / unsubscribe

C# (`Effects/AddAttackEffect.cs:33`):

```csharp
protected override void OnAttachedToPlayer(Player player)
{
    player.PlayerShoot += ChangeProperty;
    player.AfterPlayerShooted += player_AfterPlayerShooted;
}
protected override void OnRemovedFromPlayer(Player player)
{
    player.PlayerShoot -= ChangeProperty;
    player.AfterPlayerShooted -= player_AfterPlayerShooted;
}
```

Rust (`src/effects/add_attack_effect.rs`, `impl PlayerEffect for AddAttackEffect`):

```rust
/// C#: Effects/AddAttackEffect.cs:33 (protected override)
fn on_attached_to_player(&self, player: &Rc<Player>) {
    let me = self.me();
    let m = me.clone();
    player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
    let m = me.clone();
    player.after_player_shooted.add(HandlerKey::of(&*me, "player_AfterPlayerShooted"), move |p: &Rc<Player>| m.player_after_player_shooted(p));
}
/// C#: Effects/AddAttackEffect.cs:39 (protected override)
fn on_removed_from_player(&self, player: &Rc<Player>) {
    player.player_shoot.remove(HandlerKey::of(self, "ChangeProperty"));
    player.after_player_shooted.remove(HandlerKey::of(self, "player_AfterPlayerShooted"));
}
```

A handler with `ref` parameters keeps the C# signature as a method
(`fn player_taked_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>,
damage_amount: &mut i32, critical_amount: &mut i32)`); the closure adapts:

```rust
let m = me.clone();
living.living().before_take_damage.add(HandlerKey::of(&*me, "player_BeforeTakeDamage"), move |a: &LivingTakedDamageArgs| {
    let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
    m.player_before_take_damage(&a.living, &a.source, &mut d, &mut c);
    a.damage_amount.set(d);
    a.critical_amount.set(c);
});
```

## 5. Effects, card effects, pet effects

- `AbstractEffect` = `AbstractEffectData { type_, living: Weak, is_trigger }` embedded as `base` +
  `trait Effect { ae(), me_effect(), start, stop, on_attached, on_removed }` + free functions
  `abstract_effect::base_start/base_stop/base_on_attached/base_on_removed`.
- `BasePlayerEffect` adds `trait PlayerEffect { on_attached_to_player, on_removed_from_player }`; its
  sealed `OnAttached`/`OnRemoved` and its `Start` are `base_player_effect::on_attached/on_removed/base_start`.
  Every concrete effect's `impl Effect` already routes to the right base; only the C# overrides are `todo!`.
- A concrete effect: `struct X { me: Weak<X>, base: AbstractEffectData, ..fields as Cell }`,
  `X::new(..) -> Rc<X>` (use `Rc::new_cyclic`, `base: AbstractEffectData::new(EEffectType::X)`).
  `new X(..).Start(living)` -> `X::new(..).start(&living)`.
- `living.EffectList.GetOfType(eEffectType.X) as X` ->
  `living.living().effect_list.get_of_type(EEffectType::X).and_then(abstract_effect::downcast_effect::<X>)`.
  `StopEffect(typeof(X))` -> `stop_effect(TypeId::of::<X>())`.
- `EffectList`, `CardEffectList`, `PetEffectList` are fully implemented with ArrayList semantics
  (insertion order, remove by reference, `StopAllEffect` stops a snapshot then clears, the immunity
  bit test with C# shift masking). No borrow is held while `on_attached`/`on_removed` run.
- Card effects: same pattern with `AbstractCardEffectData` (adds `buff_info: &'static CardBuffInfo`),
  `CardEffect` (adds `pause`/`on_paused`) and `PlayerCardEffect`.
- Pet effects: only `AbstractPetEffectData`/`PetEffect`/`PetEffectList`/`PetEffectInfo` exist (Living
  holds them); concrete pet effects and pet code paths are out of scope (`todo!` stubs, unreachable in
  Fighting).

## 6. Game: AbstractGame -> BaseGame -> PVPGame -> BattleGame

There is one game struct, `BaseGame` (`base_game.rs`), holding AbstractGame's fields, BaseGame's
fields and events, `pvp: PvpGameData` (PVPGame's fields) and `battle: RefCell<Option<BattleRooms>>`
(BattleGame's two rooms). Fighting only ever builds a BattleGame (`is_pvp_game()` true). Road also builds
PVEGames (`BaseGame::new_pve`, phase 6b): `is_pve == true`, PVEGame's fields in `pve: PveGameData`
(`pve_game.rs`), `is_pve_game()` true. A PVEGame override of a BaseGame virtual is `pve_x`; the public
name dispatches on `is_pve` (only `add_living` so far, the rest in 6b-3). Branches still written
`false // PVE only` are rewritten in 6b-3.

Methods are `impl BaseGame` blocks split by C# file: `abstract_game.rs`, `base_game.rs`,
`pvp_game.rs`, `battle_game.rs`. Virtual chains are resolved statically, because the concrete class
is always BattleGame:
- the public name is the most-derived override: `stop`, `check_state`, `take_card`, `pause`, `resume`,
  `process_data`, `remove_player`, `send_to_all_except`, ...;
- the overridden bodies keep their level as a prefix so `base.X()` can call them: `abstract_x`
  (AbstractGame body), `base_x` (BaseGame body), `pvp_x` (PVPGame body, e.g. `pvp_remove_player`).

Constructors: `BaseGame::new_base` (BaseGame ctor body), `BaseGame::new_pvp` (PVPGame ctor, calls
`new_base` then fills `pvp`), `battle_game::new_battle_game` (sets the rooms).

The room side is the `BattleRoom` trait (`room_id`, `send_to_all`, `remove_player`), implemented by
the Fighting server (and the harness). `IGamePlayer` is the `GamePlayer` trait (`igame_player.rs`).

PVPGame's static config (`MONEY_MIN_RATE_LOSE`, ...) is `pvp_game::PVP_STATICS` (a `OnceLock` filled
from AppSettings at startup).

## 7. Actions, commands, spells

- `IAction` is a trait (`execute(&self, &Rc<BaseGame>, tick)`, `is_finished(&self, tick)`); the game
  queues `Rc<dyn IAction>`. `BaseAction` = `BaseActionData { tick, finish_tick, finish_delay }`
  (implemented: `new`, `new_finish`, `finish`, `is_finished`) + `trait BaseAction { ba(),
  execute_imp() }`; each action's `IAction::execute` calls `base_action::execute(self, ..)` (the
  non-virtual C# `Execute`), and `base_action::base_execute_imp` is the C# base `ExecuteImp`
  (`Finish(tick)`). Actions hold strong `Rc`s to the objects they act on, like C#.
- Commands are unit structs implementing `ICommandHandler`; `CommandMgr::load_command_handler(code)`
  looks them up in a static table built from the `[GameCommand(code)]` attributes (MissionStartCommand
  has none and is not registered, as in C#). Spells: same with `ISpellHandler`, `SpellMgr`,
  `[SpellAttibute(type)]`.

## 8. Managers

Global data in `MgrCell<T>` statics (`mgr/mod.rs`): `init()`/`re_load()` load and `set` the data,
lookups return `&'static` references that stay valid after a reload (old data is leaked; reloads are
rare). Data in managers must be `Sync`: no `Rc`/`Cell` inside. `MapMgr` stores `MapTemplate`s and
`clone_map` builds a fresh `Rc<Map>` per game. `DropInfoMgr::DROP_INFO` is a `Mutex` because C#
mutates it. `GameProperties::get()` returns the battle-relevant settings. DB calls the battle makes
directly (`Get_Suit_Manager`, `ConsortiaRichAdd`, AppSettings) are hooks in `mgr/bussiness.rs`.

## 9. Borrowing rules (repeat of the plan, because it bites)

Never hold a `RefCell` borrow (or a `Ref` returned by an accessor like `Map::ground()`) across a call
that can run game code: events, effects, virtual methods, packet sends, `add_action`. Copy the value
out, drop the borrow, then call. When C# iterates a list that the loop body can modify, iterate a
cloned `Vec` only where C# itself iterates a copy (`ToArray()`, `new List<>(x)`); otherwise port the
C# exactly (an in-place modification in C# throws, so it does not happen on valid paths).
