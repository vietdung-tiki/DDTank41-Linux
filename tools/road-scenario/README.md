# Road C# vs Rust scenario (quests, phase 5a)

Scripts used on 2026-12-16 to compare the C# and the Rust Road on the local `ddtrs` stack (docs/rust/ROAD_STATUS.md, "Phase 5a").
The paths point at the session scratchpad they ran from (`$S`); adjust `S` before reuse.

- `q.sh`: runs SQL on `ddtrs-mariadb-1`. The root password is read inside the container.
- `game.sh <dotnet|rust> <image>`: recreates `ddtrs-game-1` with that Road implementation.
  - The settings come from a saved `docker inspect` (`q5/game-inspect.json`).
  - start.sh stops the whole container when one server exits, so the Road cannot be swapped in place.
- `run.sh <dotnet|rust> <label>`: one run of the scenario.
  1. Restores the player-DB snapshot and starts the stack.
  2. Starts road-proxy on 127.0.0.1:16202, in place of the `ddtrs-fwd-road` socat.
  3. Starts the AIR client in adl as rstestc1. The password is in `$S/center/stack/rstestc.pw` and is never printed.
  4. Injects quest packets through `<label>.jsonl.inject`.
  5. Dumps questdata, the user row and the bags into `<label>.db.txt`.
- `cmp.py a.jsonl b.jsonl`: aligns the s2c packets of two runs by code, and decodes 178 when two 178s differ.
