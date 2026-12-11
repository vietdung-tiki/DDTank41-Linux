# TODO

## Deploy: case-colliding Tank.Request files (resolved 2026-12-11)

`Tank.Request/` used to track three pairs that differ only in letter case (DailyAwardList, LoadPetMoeProperty,
MapServerList `.xml`). Only one name per pair is kept now: the one the web handlers write (`DailyAwardList.xml`,
`MapServerList.xml`, `loadpetmoeproperty.xml`), with the DB-synced content. The client asks for
`LoadPetMoeProperty.xml`; tank-web resolves it case-insensitively, so the lower-case file is served (before, Linux
served the stale 2022 `LoadPetMoeProperty.xml`). The manual copy-from-git step after a restart is no longer needed.
Keep the repo free of case-only name pairs: `git ls-files | awk '{print tolower($0)}' | sort | uniq -d` must print nothing.
