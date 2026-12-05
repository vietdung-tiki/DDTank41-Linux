# Rewriting the server in Rust

This branch (`rust-rewrite`) explores replacing the .NET servers with Rust. The Flash client, the
MariaDB schema and the stored procedures stay the same, so a Rust service can replace one .NET
service at a time while the others keep running.

## What there is to rewrite

Measured on `main` at daca8a7 (lines of C#):

| Project | Lines | Role |
|---|---:|---|
| Game.Server | 144,447 | Road: lobby, rooms, items, guilds, PvE, the client socket (16202) |
| Game.Logic | 58,366 | Battle engine: maps, physics, bombs, NPC AI scripts |
| Bussiness | 25,126 | Data access, calls the stored procedures |
| SqlDataProvider | 23,114 | Entity classes for the database rows |
| Tank.Request | 12,421 | HTTP `.ashx` handlers the client loads (XML data, login) |
| GameAdmin | 6,480 | Admin pages (WebForms) |
| Game.Base | 4,240 | Packet and socket framework |
| Center.Server | 3,524 | Center: login keys, server list, cross-server messages |
| Fighting.Server | 3,005 | Fighting: matchmaking and battles across servers |
| Tank.Web, Road.*, *.Service, others | ~5,900 | Hosts and the socket proxy |
| **Total** | **~287,000** | |

There are also 185 `.aspx`/`.ashx` pages and 503 stored procedures in `Database/mariadb`.

## What it would buy

At idle the whole stack uses about 1% CPU and 850 MB RAM. Speed is not the problem, so the gains are:

- **RAM:** probably 850 MB → 100–200 MB (no .NET runtime per process, no JIT, no GC heaps).
- **Image size:** 1.1 GB → roughly 150–250 MB. Most of the current image is the ASP.NET base image,
  five copies of the shared DLLs and two copies of `map/` (see below).
- **Start time:** seconds rather than the current JIT warm-up.
- **One binary** in place of five processes talking over WCF/NetTcp.

The cost is very large. Game.Server and Game.Logic alone are about 200k lines, and the battle
physics must match the client to the pixel, or shots land in different places on the server and
the client.

## Plan: replace one service at a time

Each step ships on its own and can be rolled back by switching that service back to .NET.

1. **Tank.Web and Tank.Request (HTTP).** Stateless: login (`checkuser.ashx`, `LoginGame.aspx`) and
   the XML lists the client downloads. Use axum and sqlx (MySQL), calling the same stored procedures.
   Check it by fetching every endpoint from both servers and diffing the responses.
2. **Center.** Small (3.5k lines). The other servers reach it over WCF, so first add a simple
   socket or HTTP protocol in front of it, or replace Center and its callers together.
3. **Packet framework (Game.Base).** Packet layout, encryption and compression in a shared crate.
   Test it by replaying packets captured from the .NET server.
4. **Fighting and Game.Logic (battles).** The hardest part: physics, maps (`GameData/map`), bombs
   and the NPC scripts (C# compiled at runtime, so each script must be ported by hand). Check it by
   running the same battles with fixed random seeds on both engines and comparing them.
5. **Road (Game.Server).** The biggest part. Split it by feature (items, shop, guild, mail, pets,
   quests...) and route packets for finished features to Rust while the rest still go to .NET.
6. **GameAdmin.** Last, or keep the WebForms version as long as it runs.

## Things to keep in mind

- Keep the database exactly as it is, so .NET and Rust can run against the same data during the
  move.
- `GameData/map` (79 MB) is copied into both Road.Service and Fighting.Service (136 MB each in the
  image). A single shared copy works for .NET too, and is worth doing before any rewrite.
- The NPC and mission scripts are C# source compiled at runtime. They are the part that cannot be
  converted mechanically.
