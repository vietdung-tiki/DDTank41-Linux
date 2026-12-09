# TODO

## Deploy: case-colliding Tank.Request files

Three pairs in `Tank.Request/` differ only in letter case and have different contents:

- `DailyAwardList.xml` / `dailyawardlist.xml`
- `LoadPetMoeProperty.xml` / `loadpetmoeproperty.xml`
- `MapServerList.xml` / `mapserverlist.xml`

A Mac checkout (case-insensitive disk) keeps only one file per pair, so an image built from it ships the same
content under both names. For now, after every container (re)creation on the server, rewrite the six files from git:

```sh
for p in Tank.Request/DailyAwardList.xml Tank.Request/dailyawardlist.xml \
         Tank.Request/LoadPetMoeProperty.xml Tank.Request/loadpetmoeproperty.xml \
         Tank.Request/MapServerList.xml Tank.Request/mapserverlist.xml; do
  git show HEAD:$p | ssh dnd "sudo docker exec -i -u app ddtank-game-1 sh -c \"cat > '/srv/ddtank/$p'\""
done
```

Later: make the image build write them from git itself (build from `git archive`, or a Dockerfile step), so the
manual step goes away. Never commit these files from a Mac checkout (they always show as modified there).
