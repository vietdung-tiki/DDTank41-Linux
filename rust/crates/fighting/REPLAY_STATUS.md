# Fighting replay status

Traces: FightHarness seeds 1-20 (default players `2 + seed % 3`, `--steps 60000`), recorded against the
disposable test DB (compose project `ddtrs`). Command (batch, one child process per trace):

```sh
CARGO_TARGET_DIR=$HOME/.cache/ddt-wp-target cargo build -p fighting
$HOME/.cache/ddt-wp-target/debug/fight-replay <traces dir> --db <scratchpad>/fightrs/db.config
```

Result 2026-12-06: **20/20 PASS** (byte-identical outputs; WIND_PIC compared on header ids and inner code/sub only).

Re-run 2026-12-08 after the C# 20 s loading wait (PVPGame) and the ally-bot / early-packet changes: traces
regenerated, **20/20 PASS**, same packet and panic counts as below. Not covered by the harness: ally bots
(bot_count >> 8 from Road) and the Game.Server early-packet queue (BaseRoomRingStation, not ported yet).

Re-run 2026-12-09 (after road phase 2a/2b): **20/20 PASS** against `traces-20261208/`. An earlier 0/20 came from replaying the
old Dec-5 traces (recorded with the 60 s loading wait) instead of the Dec-8 set; there is no DB drift. `first_diff` in
`replay.rs` now skips the checksum bytes when it reports a mismatch (the comparison is unchanged).

| trace | result | caught panics (= C# exceptions) |
|---|---|---|
| seed1 | PASS (207 packets) | 0 |
| seed2 | PASS (948) | 1 |
| seed3 | PASS (395) | 0 |
| seed4 | PASS (792) | 1 |
| seed5 | PASS (1201) | 1 |
| seed6 | PASS (240) | 0 |
| seed7 | PASS (363) | 0 |
| seed8 | PASS (1694) | 0 |
| seed9 | PASS (471) | 0 |
| seed10 | PASS (533) | 1 |
| seed11 | PASS (386) | 0 |
| seed12 | PASS (843) | 0 |
| seed13 | PASS (596) | 0 |
| seed14 | PASS (2505) | 0 |
| seed15 | PASS (273) | 0 |
| seed16 | PASS (363) | 1 |
| seed17 | PASS (927) | 0 |
| seed18 | PASS (234) | 0 |
| seed19 | PASS (1018) | 1 |
| seed20 | PASS (784) | 1 |

The single panic in some traces is `KeyNotFoundException` in `SendPlayerConsortiaFight` after a player left
(C# ServerClient.cs:621 indexes the players dictionary by 0..n-1; caught and logged, no 42 sent), the same
error the C# traces record (`errors: 48` in their end line).
