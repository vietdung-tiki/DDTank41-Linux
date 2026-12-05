# Build/run environment for FightHarness: the .NET 8 SDK plus what SkiaSharp needs for WindMgr.Init
# (same fonts as the game image, deploy/docker/Dockerfile). See docs/rust/fight-harness.md.
FROM mcr.microsoft.com/dotnet/sdk:8.0
RUN apt-get update \
    && apt-get install -y --no-install-recommends libfontconfig1 fontconfig fonts-liberation fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/* \
    && fc-cache -f
