# DDTank game image: Center, Fighting, Road (game server), Tank.Web (website, Flash client, socket proxy) and
# GameAdmin.Web in one container. They talk to each other over 127.0.0.1, as with deploy/run-local.sh.
# Multi-arch: build it on the target machine (x64 or arm64) with deploy/docker/docker-compose.yml.
# Build context: the repository root (see /.dockerignore).

FROM --platform=$BUILDPLATFORM mcr.microsoft.com/dotnet/sdk:8.0 AS build
# amd64 or arm64, set by docker build: publish only that platform's native libraries (SkiaSharp...).
ARG TARGETARCH
WORKDIR /src
COPY . .
RUN set -e; \
    rid="linux-$( [ "$TARGETARCH" = arm64 ] && echo arm64 || echo x64 )"; \
    for p in Center.Service Fighting.Service Road.Service Tank.Web GameAdmin.Web; do \
        dotnet publish "$p/$p.csproj" -c Release -r "$rid" --self-contained false -o "/app/$p" --nologo; \
    done; \
    find /app -name '*.pdb' -delete

# The Rust ports (rust/): Tank.Web, Center, Fighting.Service and GameAdmin.Web. Used instead of the .NET ones
# when DDTANK_WEB_IMPL=rust / DDTANK_CENTER_IMPL=rust / DDTANK_FIGHT_IMPL=rust / DDTANK_ADMIN_IMPL=rust.
# Built on the build machine's platform and cross-compiled to the image's (an amd64 image built on an arm64 Mac
# would otherwise compile under qemu, many times slower).
FROM --platform=$BUILDPLATFORM rust:1-bookworm AS rust-build
ARG TARGETARCH
WORKDIR /src
RUN case "$TARGETARCH" in amd64) t=x86_64; d=amd64;; arm64) t=aarch64; d=arm64;; *) echo "unsupported $TARGETARCH"; exit 1;; esac \
    && echo "$t-unknown-linux-gnu" > /triple \
    && if [ "$(dpkg --print-architecture)" != "$d" ]; then \
         apt-get update && apt-get install -y --no-install-recommends gcc-$(echo $t | tr _ -)-linux-gnu libc6-dev-$d-cross \
         && rm -rf /var/lib/apt/lists/*; fi \
    && rustup target add "$t-unknown-linux-gnu"
COPY rust/ ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    T=$(cat /triple); A=${T%%-*}; U=$(echo "$T" | tr a-z- A-Z_) \
    && if [ "$(uname -m)" != "$A" ]; then \
         export CARGO_TARGET_${U}_LINKER=$A-linux-gnu-gcc CC_$(echo "$T" | tr - _)=$A-linux-gnu-gcc \
                AR_$(echo "$T" | tr - _)=$A-linux-gnu-ar; fi \
    && cargo build --release --target "$T" -p tank-web -p center -p fighting -p game-admin -p game-server \
         --bin tank-web --bin center --bin fighting --bin game-admin --bin road \
    && mkdir /out && cp target/$T/release/tank-web target/$T/release/center target/$T/release/fighting \
         target/$T/release/game-admin target/$T/release/road /out/

FROM mcr.microsoft.com/dotnet/aspnet:8.0
# fontconfig + Liberation fonts: SkiaSharp draws the wind numbers and captchas with "Arial" (Liberation Sans here).
RUN apt-get update \
    && apt-get install -y --no-install-recommends libfontconfig1 fontconfig fonts-liberation fonts-dejavu-core tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && fc-cache -f

# The servers write logs, records and compiled scripts next to their binaries: owned by "app".
COPY --from=build --chown=app:app /app /app
# Site content the servers read at runtime (owned by "app", so files checked out as 0600 stay readable).
COPY --chown=app:app ["Source Flash/FlashSV1", "/srv/ddtank/flash"]
COPY --chown=app:app Tank.Request /srv/ddtank/Tank.Request
COPY --chown=app:app Tank.Flash /srv/ddtank/Tank.Flash
COPY --chown=app:app GameAdmin /srv/ddtank/GameAdmin
COPY --from=rust-build --chown=app:app /out/ /app/ddtank-rs/
COPY --chmod=755 deploy/docker/start.sh /usr/local/bin/ddtank-start

RUN mkdir -p /data/resource /data/resource-cache /var/log/ddtank \
    && chown app:app /data /data/resource /data/resource-cache /var/log/ddtank

# Workstation GC: server GC keeps a heap per CPU core and uses much more memory.
ENV DOTNET_gcServer=0 \
    TZ=Asia/Ho_Chi_Minh

EXPOSE 16200 16201
VOLUME ["/data/resource-cache", "/var/log/ddtank"]
# Starts as root to fix volume ownership, then runs the servers as the "app" user.
ENTRYPOINT ["/usr/local/bin/ddtank-start"]
