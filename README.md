# DDTank 4.1 (Gunny) on Linux

A DDTank / Gunny 4.1 private server ported to Linux, with the Flash client running in
the browser through [Ruffle](https://ruffle.rs)

Disclamer: I have no idea how this code works, all I did was ask claude do port to Linux, then I do the testing & ask
Claude to fix any bug I found while playing. I migrate the database to mariadb because it require less resource to run.

Game resources/art/sound files ... are NOT in this repo, the code get the resource from VNG CDN. More on it in [game-art](#game-art)

**What's different from the original server** (gameplay changes, admin site features, bug fixes) is listed in
[CHANGES.md](CHANGES.md).

## Quick start (Docker)

```bash
git clone https://github.com/leduythuccs/DDTank41-Linux.git && cd DDTank41/deploy/docker

# 1. Init the env with random passwords
./init-env.sh http://127.0.0.1:16200

# 2. Build and start the docker
docker compose up -d --build
docker compose logs -f game        # wait for "All services are running"
```

Open `http://127.0.0.1:16200/index.htm`, click **Đăng ký nhanh** to create an account, then log in.

Only port **16200** has to be reachable from the internet (open it in the firewall). The game socket goes
through the web site, so no other port is needed.


That's all you need to do to spin up a server

### Settings (deploy/docker/.env)

`init-env.sh` writes this file; you could edit it and run `docker compose up -d` to apply.

| Variable | Meaning |
|---|---|
| `DDTANK_PUBLIC_URL` | The address players open, e.g. `http://127.0.0.1:16200`, or a domain: `https://example.com` |
| `DDTANK_ADMIN_PASSWORD` | Admin site password. |
| `MARIADB_ROOT_PASSWORD`, `DDTANK_DB_PASSWORD` | MariaDB `root` and the `ddtank` user the servers use. Read only when the databases are created: changing them later does not change the database. |
| `DDTANK_RESOURCE_UPSTREAM` | Where art and sound files are downloaded from when they are not cached. Default to VNG CDN |
| `DDTANK_RUFFLE_URL` | Optional. The Ruffle build the game page loads; default 0.8.0. |
| `DDTANK_ADMIN_BIND`, `DDTANK_DB_BIND` | Optional. Default `127.0.0.1` |
| `DDTANK_TZ` | Optional. Time zone of the game (daily resets, events), default `Asia/Ho_Chi_Minh`. |

### Ports

All in the 162xx range:

| Port | Service | Reachable from |
|---|---|---|
| 16200 | Tank.Web: login page, game page, the client's HTTP API, art files, and a WebSocket proxy to the game server (Ruffle cannot open raw TCP sockets). | the internet |
| 16201 | GameAdmin.Web: the admin site. | the server (127.0.0.1) |
| 16207 | MariaDB: `Project_Player34`, `Project_Game34`, `Db_Membership`. | the server (127.0.0.1) |
| 16202 | Road, the game server. Reached through Tank.Web at `/socket/16202`. | inside the container |
| 16203, 16205, 16206 | Center: login and server coordination. | inside the container |
| 16204 | Fighting: matchmaking and battles. | inside the container |

### Behind nginx (domain and HTTPS)

To serve the game on a domain, let nginx forward it to port 16200:

1. In `.env`, set `DDTANK_PUBLIC_URL` to the address players open, without the port, e.g.
   `DDTANK_PUBLIC_URL=https://game.example.com`. Then `docker compose up -d`.
2. Forward everything to 16200. The game socket is a WebSocket under `/socket/`.

```nginx
server {
    server_name game.example.com;

    location / {
        proxy_pass http://127.0.0.1:16200;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    }

    location /socket/ {
        proxy_pass http://127.0.0.1:16200;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_read_timeout 1h;
        proxy_send_timeout 1h;
    }
}
```

With `https://` in `DDTANK_PUBLIC_URL`, the client uses `wss://` for the game socket by itself.

## Database

The game was written for SQL Server: about 550 stored procedures in T-SQL. This branch runs on MariaDB:

- `Database/mariadb/<Db>.schema.sql`, `.data.sql` and `.routines.sql` create the tables, the starting data
  and the procedures. Docker loads them on the first start; `deploy/restore-databases.sh` does the same for
  [Development without Docker](#development-without-docker).
- These scripts were translated from the original SQL Server backups, T-SQL procedures included; a few
  procedures are written by hand in `Database/mariadb/manual/`. They are now the source of the database:
  change them directly.
- `SqlDataProvider` talks to MariaDB through MySqlConnector, and gives the game code the same value types
  SQL Server did.

To back up the data of the Docker setup, from `deploy/docker`:

```bash
docker compose exec mariadb sh -c 'MYSQL_PWD="$MARIADB_ROOT_PASSWORD" mariadb-dump -uroot -P16207 --routines \
  --databases Project_Player34 Project_Game34 Db_Membership' > ddtank-backup.sql
```

## Game art

The art and sound files (about 1 GB) are **not in this repository**. When the client ask for a file, we download it from
`DDTANK_RESOURCE_UPSTREAM` (default to VNG CDN: `http://gunny.vcdn.vn/`), put it in a cache at `deploy/docker/data/resource-cache/`. 

If you have your own resource files, put it in `deploy/docker/data/resource`. The order of lookup is:
1. Check if file is in `/resource`
2. Check if file is in `/resource-cache`
3. Get file from `DDTANK_RESOURCE_UPSTREAM`


Instead of get the file on demain, you could download everything ahead of time, run this while the servers run without Docker (with Docker, copy a
filled `resource-cache/` into `deploy/docker/data/resource-cache/` instead). It works out the file names from
the database and skips files that are already cached or known to be missing, so you can stop it and run it
again:

```bash
python3 deploy/prefetch-resources.py --jobs 2 --delay 0.2
```

## Admin site

Port 16201 (see [Ports](#ports)); <http://127.0.0.1:8081/> without Docker. The password is
`DDTANK_ADMIN_PASSWORD` in the `.env` file.

- **SendMail:** mail with up to 5 items (strengthen level, hợp thành, expiry), or xu, vàng and lễ kim. The
  receiver can be an account name, a character name or a character ID. Online players get the mail
  immediately.
- **Cấu hình:** game options, such as strengthening always succeeding or no captcha (the full list is in
  [CHANGES.md](CHANGES.md#options-on-the-admin-site-cấu-hình)). A change applies to the running server at once.
- **Thông báo:** the server notices players see when they log in. Changes apply without a restart.

## Development without Docker

To work on the code, run the servers directly. You need Linux, Docker (for MariaDB only, with your user in
the `docker` group), the [.NET 8 SDK](https://dotnet.microsoft.com/download/dotnet/8.0) (`dotnet` on the
PATH, or `~/.dotnet/dotnet`) and Python 3. The servers then use the original ports (8080, 8081, 9500...),
all on `127.0.0.1`.

1. Create `deploy/.env` with `MARIADB_ROOT_PASSWORD`, `DDTANK_DB_PASSWORD`,
   `DDTANK_RUFFLE_URL=https://unpkg.com/@ruffle-rs/ruffle@0.8.0/ruffle.js` and
   `DDTANK_RESOURCE_UPSTREAM=http://gunny.vcdn.vn/`.
2. Start MariaDB, create the databases and write the service configs:
   `cd deploy && (cd mariadb && docker compose --env-file ../.env up -d) && ./restore-databases.sh && ./configure-local.sh`
3. Build and run (Ctrl+C stops all services cleanly):
   `dotnet build DDTank.Server.Linux.sln && deploy/run-local.sh`

Open <http://127.0.0.1:8080/index.htm>; the admin site is <http://127.0.0.1:8081/>. Logs are in
`deploy/logs/*.log`. If a service hangs at "starting...", another process probably still holds its port
(check with `ss -tlnp`).

Optional in `deploy/.env`: `DDTANK_ADMIN_PASSWORD` (generated when missing), `DDTANK_DB_HOST` /
`DDTANK_MARIADB_PORT` (default `127.0.0.1` / `3306`), and `DDTANK_PORT_OFFSET`, added to every port to run a
second copy next to another one. After changing it, run `deploy/configure-local.sh` again and restart
`run-local.sh`. `deploy/restore-databases.sh --force` recreates the databases (**this deletes all accounts
and characters**).

## Changing the client and deploying (read this first)

These rules come from real breakages (12/2026: a client built from the wrong checkout removed the camera and
trainer buttons and the "Chia đều" button from the live server; layout edits were made where the game never
reads them). Follow them in order.

### 1. Branches and what runs where

**What runs on DND** (one container `ddtank-game-1`, services started by `deploy/docker/start.sh`):

| Service | Runs | Code | Switch |
|---|---|---|---|
| Tank.Web (site, login, `/flash`, `/request/*.ashx`) | **Rust** | `rust/crates/tank-web` | `DDTANK_WEB_IMPL=rust` |
| Center.Service | **Rust** | `rust/crates/center` | `DDTANK_CENTER_IMPL=rust` |
| Fighting.Service (PvP battles) | **Rust** | `rust/crates/fighting` | `DDTANK_FIGHT_IMPL=rust` |
| GameAdmin.Web (admin site) | **Rust** | `rust/crates/game-admin` | `DDTANK_ADMIN_IMPL=rust` |
| Road.Service = Game.Server (players, bag, shop, rooms, **dungeons/PvE**, guilds…) | **C#** | `Game.Server`, `Game.Logic`, `Bussiness`, `SqlDataProvider` | being ported in `rust/crates/game-server` (not used on DND yet) |
| Flash client | Flash | `Source Flash` (see steps 2-3) | |
| Database | MariaDB 11.4 | `Database/mariadb` | container `ddtank-mariadb-1` |

The switches are set on DND in `~/ddtank/deploy/docker/docker-compose.rust.yml` (not in git). Without it every
service runs the C# version.

**Branches:**

- `main`: the C# server, the Flash client, SQL, `deploy/` scripts and this README. It has no Rust code, and its
  Dockerfile builds only the C# services.
- `rust-rewrite`: everything on `main` plus the Rust port (`rust/`, `docs/rust/`); its Dockerfile also builds
  the Rust services. **DND images are built from `rust-rewrite`.**
- The working folder stays on `rust-rewrite`. A feature or fix (client, C#, SQL, scripts) is committed on
  `main` and merged in:

  ```bash
  git switch main        # commit the change here
  git switch rust-rewrite && git merge main
  ```

  (or commit on `rust-rewrite` only when the change is Rust code). On a conflict in
  `Game.Logic/Cmd/BotCommand.cs` keep the `rust-rewrite` side (`Det.NewRandom()`). A C# change that the Rust
  port must copy gets a "Rust port note:" paragraph in its commit message.

**Fixing the server, by service:**

- Road / Game.Server (C#): fix the C# on `main`, merge into `rust-rewrite`, build the full image there and
  deploy it (step 5, "Server change"). If the Rust `game-server` crate has the same code, fix it too.
- Web, Center, Fighting, Admin (Rust on DND): fix the Rust code on `rust-rewrite` (the C# version on `main` only
  matters for installs without the Rust override; fix it too when it is the same bug). Build the full image
  from `rust-rewrite` and deploy it.
- SQL procedures (`Database/mariadb/*.routines.sql`): commit on `main`, merge, and run the changed procedure on
  the DND database (take a backup first). They are not applied by a redeploy.

**Before every build:**

- `2.png` contains exactly the classes listed in `CLASSES` (in `deploy/patch-client.sh`), compiled from
  `Source Flash/src` *of the folder you build in*. A change that is not in that folder is removed from the game
  when you deploy. Run `git status` and `git log -3` and know what is in the build.
- Commit when the work is done (ask the owner first). Do not leave half-finished edits, and never hand-edit
  `2.png`, `1.png`, `DDT_Loading.swf` or `xml.png`: they are build outputs.

### 2. Change game code (ActionScript)

1. Edit the class in `Source Flash/src` (for example `store/view/strength/StoreIIStrengthBG.as`).
2. Make sure the class is listed in `CLASSES` in `deploy/patch-client.sh`, with one comment line at the top of
   that script saying what the patch does.
3. Build. This needs Java and [JPEXS FFDec](https://github.com/jindrapetrik/jpexs-decompiler/releases) 26.6.0
   (on the owner's Mac: `../patch-tools/ffdec/ffdec.jar`). It takes several minutes; wait until it exits:

   ```bash
   FFDEC=../patch-tools/ffdec/ffdec.jar deploy/patch-client.sh
   ```

   It rewrites `Source Flash/FlashSV1/2.png`, `1.png` and `DDT_Loading.swf`. A compile error stops it; read
   the output, do not deploy a half-built file.

### 3. Change UI layout, styles and texts

- The client loads its UI XML from `Source Flash/FlashSV1/ui/vietnam/xml/xml.png`, a ZIP of the XML files.
  **The loose `store.xml`, `quest.xml`… next to it are only copies for reading; editing them changes nothing in
  the game.**
- Layout changes go into `deploy/patch-ui-config.py`:
  - `ATTRIBUTES`: attributes of an existing component (`x`, `y`, `width`, `height`, `backStyle`…). They are
    applied on every run and override what is in the XML, so to move or resize a component, change its entry
    here.
  - `COMPONENTS`: a new component, inserted after an anchor component when it is missing.

  Then run `python3 deploy/patch-ui-config.py`. It updates `xml.png` and the loose copies, and is safe to run
  again.
- Coordinates of a component are relative to its parent view (for example `store.StoreIIStrengthBG`), not the
  screen. Check the result in the game, not only in the XML.
- New texts go into `Source Flash/FlashSV1/ui/vietnam/language.txt` (UTF-8, **CRLF line endings**: keep them,
  a rewrite with LF changes every line).

### 4. Phone app (Android AIR) specifics

- The phone app is in the sibling repository `../ddtank-android/air`. It downloads the client (`2.png`, `xml.png`,
  …) from the server, so a client change needs **no** new APK. Rebuild the APK only when that repository
  changes.
- The app renders with `renderMode gpu`: on Android, Flash filters are **not drawn** (`GlowFilter`,
  `DropShadowFilter`, the grey `ColorMatrixFilter` of disabled buttons). A black outline around text must be
  drawn as extra text copies. See `countText` in `../ddtank-android/air/src/air/MobileUI.as`, which does it
  for the bag, forge and quest counts.
- Phone-only changes to the game's views go into `MobileUI.as` (bag, forge, quests, chat) and `BattleUI.as`
  (battle layout, camera-follow and trajectory/trainer buttons). `BattleUI` needs
  `game.view.map.MapView.autoCameraFollowEnabled` from the client: if `2.png` is built without the
  `MapView`/`RouteComputer`/`AnimationSet`/`SimpleBomb` patches, the battle layout and these buttons break.
- Build and install on a phone connected with adb (pair once with `adb pair`, then `adb connect`):

  ```bash
  cd ../ddtank-android/air
  ./build.sh install        # builds build/ddtank-air.apk, installs it, starts it
  ```

  Keep `cert.p12` private and backed up: an installed APK only updates with the same certificate.

### 5. Deploy to DND

DND facts:

| | |
|---|---|
| SSH | `ssh -o ClearAllForwardings=yes dnd` |
| Compose folder | `~/ddtank/deploy/docker` |
| Compose files | `-f docker-compose.yml -f docker-compose.lowmem.yml -f docker-compose.rust.yml` (keep all three: the last one selects the Rust services) |
| Containers | `ddtank-game-1` (all game services), `ddtank-mariadb-1` |
| Client folder in the container | `/srv/ddtank/flash` (`2.png`, `1.png`, `DDT_Loading.swf`; XML in `ui/vietnam/xml/`; `language.txt` in `ui/vietnam/`) |
| Disk | small (48 GB, often above 90 %): remove old image tags after a good deploy, keep one rollback tag |

Players are on this server. **Ask the owner before recreating or restarting `ddtank-game-1`.**

**Client-only change** (no server code changed): copy the files into the running container. No restart is
needed; players get the new client the next time they open the game.

```bash
F="Source Flash/FlashSV1"
scp "$F/2.png" "$F/1.png" "$F/DDT_Loading.swf" "$F/ui/vietnam/xml/xml.png" "$F/ui/vietnam/language.txt" dnd:/tmp/
ssh -o ClearAllForwardings=yes dnd 'set -e; C=ddtank-game-1; D=/srv/ddtank/flash
  for f in 2.png 1.png DDT_Loading.swf; do sudo docker cp /tmp/$f $C:$D/$f; done
  sudo docker cp /tmp/xml.png $C:$D/ui/vietnam/xml/xml.png
  sudo docker cp /tmp/language.txt $C:$D/ui/vietnam/language.txt
  sudo docker exec $C chown -R app:app $D'
```

Files copied this way are lost when the container is recreated. They come back only if the same change is
committed here and built into the next image, which is one more reason to commit.

**Server change** (C#, Rust, SQL, scripts): build the full image on the Mac (needs about 10 GB free on the Mac
disk) and load it on DND. Build it on `rust-rewrite` after `git merge main` (the Dockerfile on `main` has no Rust
services). The image also contains the whole `Source Flash/FlashSV1` of the folder, so steps 1-3 apply.

```bash
TAG=amd64-rs-$(date +%Y%m%d-%H%M)
docker buildx build --platform linux/amd64 --load -t ddtank-game:$TAG -f deploy/docker/Dockerfile .
docker save ddtank-game:$TAG | gzip | ssh -o ClearAllForwardings=yes dnd 'gzip -dc | sudo docker load'
ssh -o ClearAllForwardings=yes dnd "cd ~/ddtank/deploy/docker &&
  sudo docker tag ddtank-game:amd64-rs ddtank-game:amd64-rs-prev &&
  sudo docker tag ddtank-game:$TAG ddtank-game:amd64-rs &&
  sudo docker compose -f docker-compose.yml -f docker-compose.lowmem.yml -f docker-compose.rust.yml up -d --no-deps game"
```

DND's `docker-compose.lowmem.yml` mounts `~/ddtank/deploy/docker/start.sh` over the one in the image, so a change
to `deploy/docker/start.sh` also has to be copied to that file on DND (keep its `DDTANK_*_IMPL` lines).

Rollback: tag `amd64-rs-prev` back to `amd64-rs` and run the same `up -d --no-deps game`. Take a database
backup first when the change touches the database (`export-db.sh` in the compose folder).

**Check after every deploy:**

- The files in the container are the ones you built:
  `ssh -o ClearAllForwardings=yes dnd 'sudo docker exec ddtank-game-1 md5sum /srv/ddtank/flash/2.png /srv/ddtank/flash/ui/vietnam/xml/xml.png'`
  gives the same sums as `md5 "Source Flash/FlashSV1/2.png" "Source Flash/FlashSV1/ui/vietnam/xml/xml.png"`.
- After a restart, the logs reach "All services are running":
  `sudo docker logs --tail=100 ddtank-game-1`.
- Then open the game (fully close the app first) and check the feature you changed and the battle screen.
