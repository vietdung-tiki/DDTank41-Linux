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

## Build the Flash client

The game code is `Source Flash/FlashSV1/2.png`, a SWF despite its name. Decompiled classes are in
`Source Flash/src`; patched classes are listed in `CLASSES` in `deploy/patch-client.sh`. The script also
rebuilds the loader and character-creation assets (`DDT_Loading.swf` and `1.png`). It needs Java and
[JPEXS FFDec](https://github.com/jindrapetrik/jpexs-decompiler/releases) 26.6.0:

```bash
FFDEC=/path/to/ffdec.jar deploy/patch-client.sh
python3 deploy/patch-ui-config.py
```

Add a changed ActionScript class to `CLASSES` before building. UI styles and custom layout values belong in
the XML files under `Source Flash/FlashSV1/ui/vietnam/xml`; `patch-ui-config.py` inserts the required styles
into `xml.png`, the ZIP archive the client actually loads. Add new Vietnamese strings to `language.txt`.
Run the UI script after changing those styles or layout values; it is safe to run more than once.

The live DND client can contain patches newer than the checked-in SWF baseline. Before replacing its `2.png`
or `xml.png`, compare it with the build input. If they differ, use the live assets as the base and replace only
the changed classes/styles; otherwise a build from an older checkout can remove features already deployed.

## Build and install the Android AIR app

The AIR launcher project is in the adjacent `ddtank-android/air` repository. It needs the HARMAN AIR SDK
(defaults to `../../patch-tools/airsdk`), JDK 17+ (the script defaults to Homebrew OpenJDK 21), and the Android
SDK. From this repository:

```bash
cd ../ddtank-android/air
./build.sh                 # build/ddtank.swf and build/ddtank-air.apk
```

To install and launch on a connected device:

```bash
adb pair <device-ip>:<pairing-port>       # wireless debugging; pair once
adb connect <device-ip>:<debugging-port>
./build.sh install
```

`install` runs `adb install -r`, sets ADB reverse ports 16200/16202 for local development, and launches the
app. Enter the intended server URL in the launcher's server field (the public DND URL when connecting to
DND). Keep `../ddtank-android/air/cert.p12` backed up and private: the same signing certificate is needed to
update an already-installed APK. A change to the server's Flash client does not require rebuilding the APK;
the AIR app downloads assets using the hashes in `/flash/config.xml`.

## Deploy to DND

### Flash-only changes

Build the client on the Mac, then copy only the changed assets to DND. For the DND Docker setup, its Flash
directory is `/srv/ddtank/flash` inside `ddtank-game-1`. The relevant paths are:

| Asset | Container path |
|---|---|
| `2.png`, `1.png`, `DDT_Loading.swf` | `/srv/ddtank/flash/` |
| `xml.png`, `store.xml`, `quest.xml` | `/srv/ddtank/flash/ui/vietnam/xml/` |
| `language.txt` | `/srv/ddtank/flash/ui/vietnam/` |

For a durable deployment, stage the changed assets and a Dockerfile on DND (or stage/save the image on the
Mac and transfer it with `docker save`/`docker load`). Base the overlay on the current active image:

```dockerfile
FROM ddtank-game:amd64-rs
COPY 2.png /srv/ddtank/flash/2.png
COPY xml.png /srv/ddtank/flash/ui/vietnam/xml/xml.png
COPY store.xml /srv/ddtank/flash/ui/vietnam/xml/store.xml
COPY quest.xml /srv/ddtank/flash/ui/vietnam/xml/quest.xml
COPY language.txt /srv/ddtank/flash/ui/vietnam/language.txt
```

Omit `COPY` lines for unchanged files. Build a dated candidate tag, verify it, then preserve the active tag
before promoting the candidate:

```bash
docker build --pull=false -t ddtank-game:amd64-rs-client-<build-id> .
docker tag ddtank-game:amd64-rs ddtank-game:amd64-rs-pre-<build-id>
docker tag ddtank-game:amd64-rs-client-<build-id> ddtank-game:amd64-rs
```

Copy changed assets into the running container too; changing an image tag alone does not update a running
container:

```bash
docker cp 2.png ddtank-game-1:/srv/ddtank/flash/2.png
docker cp xml.png ddtank-game-1:/srv/ddtank/flash/ui/vietnam/xml/xml.png
docker exec ddtank-game-1 chown app:app /srv/ddtank/flash/2.png /srv/ddtank/flash/ui/vietnam/xml/xml.png
```

Repeat for changed loose XML or language files. Static client files are served directly, so this does not
require restarting the game services or MariaDB.

Verify the asset URLs return HTTP 200 and that `/flash/config.xml` lists new hashes for changed files. Fully
close and reopen the browser game or AIR app to load the updated client. Keep the rollback image until the
game has been checked.

### Server-code changes

For a full Linux AMD64 server image, the Dockerfile builds the .NET services and cross-compiles the Rust
services. On a Mac with Docker Buildx, build the image locally and transfer it to DND instead of using the
VPS as the build machine:

The full image also copies the entire `Source Flash/FlashSV1` directory. Make sure those local client assets
include every feature already deployed before building, or use a small overlay that copies only the changed
server binary/files.

```bash
docker buildx build --platform linux/amd64 --load \
  -t ddtank-game:amd64-rs-BUILD_ID -f deploy/docker/Dockerfile .
docker save ddtank-game:amd64-rs-BUILD_ID | gzip | ssh dnd 'gzip -dc | docker load'
```

Replace `BUILD_ID` with a unique build label. On DND, tag the current image for rollback, then promote the
transferred candidate:

```bash
docker tag ddtank-game:amd64-rs ddtank-game:amd64-rs-pre-BUILD_ID
docker tag ddtank-game:amd64-rs-BUILD_ID ddtank-game:amd64-rs
```

Recreate only the game service with the same Compose files used by that installation:

```bash
docker compose -f docker-compose.yml -f docker-compose.lowmem.yml -f docker-compose.rust.yml \
  up -d --no-deps game
docker compose -f docker-compose.yml -f docker-compose.lowmem.yml -f docker-compose.rust.yml \
  logs --tail=100 game
```

The DND `docker-compose.rust.yml` is deployment-specific and is not checked into this repository; it selects
Rust for Tank.Web, Center, Fighting, and GameAdmin. Road remains .NET. Keep this override in the Compose
command so a deployment does not silently switch service implementations. `--no-deps` leaves MariaDB
running, but recreating `game` briefly interrupts gameplay. Confirm the logs reach “All services are running”
and MariaDB remains healthy before considering the deployment complete.

