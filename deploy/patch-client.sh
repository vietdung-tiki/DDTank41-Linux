#!/usr/bin/env bash
# Recompiles patched client classes into the game client SWF (Source Flash/FlashSV1/2.png).
#
# 2.png is the main game code: a plain compressed SWF that Loading.swf loads (it is not md5-checked,
# only 1.png is). Each class listed below is compiled from "Source Flash/src" with JPEXS FFDec
# (https://github.com/jindrapetrik/jpexs-decompiler) and replaces the same class in the SWF.
#
# Patched classes:
#   phy.maps.Tile  crater brink masked with copyPixels instead of a BlendMode.ALPHA draw, which
#                  Ruffle renders wrong (filled discs over every crater and broken walking).
#   ddt.data.analyze.{ItemTemplete,ShopItem,ShopItemDisCount,ShopItemSort,InventoryItem}Analyzer
#                  parse for up to 25 ms per tick instead of 40 items per 30 ms tick (the item
#                  templates alone took a fixed ~5.6 s of the loading screen).
#   store.view.fusion.StoreIIFusionBG
#                  adds a guarded button to redistribute matching fusion-slot stacks evenly.
#   ddt.manager.DragManager
#                  finds the drop target with hitTestPoint instead of stage.getObjectsUnderPoint, a rough
#                  stub in Ruffle that returns cells the point is not on (selling and dragging items in the
#                  bag did nothing).
#   room.view.roomView.MatchRoomView, ddt.manager.GameInSocketOut
#                  "Đấu với: N bot" button in the PvP room (1-4 bots when matchmaking falls back to bots);
#                  the count is sent with GAME_START, then the "Đồng đội: N bot" count (allies on the room's side).
#   ddt.view.character.GameCharacter
#                  randomCryType / drawFrame skip the face bitmaps a character does not have (its layers did not load):
#                  #1009 popups at every turn otherwise.
#   ddt.view.character.{BaseCharacterLoader,GameCharacterLoader}
#                  a character whose face layers 404 (random bot outfits) still completes: blank faces instead of
#                  BitmapData(0, 0) (#2015), and a drawing error no longer stops the load (battle loading stuck < 100 %).
#   game.view.card.SmallCardsView
#                  10 s to turn a card after a battle (was 5).
#   room.view.roomView.DungeonRoomView
#                  "Đồng đội: N bot" button in a dungeon room (owner only, 0-3, players + bots <= 4): ally bots that
#                  fight the NPCs with the players; sent as GameInSocketOut.dungeonAllyBotCount with GAME_START.
#   bagAndInfo.bag.SellGoodsBtn, bagAndInfo.cell.BagCell
#                  valuable equipment (+7 and up, etc.) can be sold; the sell frame still asks to confirm.
#   ddt.manager.SoundManager
#                  a new NetStream for each music track: Ruffle kept playing the previous track when the
#                  same stream was closed and played again (same music in the lobby, rooms and every map).
#   game.view.map.MapView
#                  gates automatic camera centering; the Android battle overlay can turn it off without disabling
#                  manual dragging of the map.
#   game.view.RouteComputer
#                  predicts the projectile path from the muzzle and always removes its temporary physics object.
#   game.animations.AnimationSet
#                  blocks automatic camera animations when camera-follow is off; explicitly manual map drags remain enabled.
#   game.objects.SimpleBomb
#                  resets map zoom after a bomb without resetting the camera position to the map origin.
#   game.view.GameView, game.view.experience.ExpView
#                  the reward screen after a battle skips the map snapshot and the motion-blur tweens: both
#                  use BitmapData.draw, a slow GPU readback in Ruffle that made the game stutter there.
#   game.view.smallMap.SmallMapView
#                  ExternalInterface callback ddtPanMap(dx, dy): the page can move the battle view by dx/dy stage
#                  pixels (the Android app's two-finger drag), the same as dragging the frame on the small map.
#   ddt.view.tips.GoodTip
#                  the weapon tooltip shows the strengthen bonus on the damage again, e.g. "60(+216)" like
#                  hats and clothes: the decompiled code overwrote it with an unset variable.
#   CharacterFactory, littleGame.ScenarioLoader
#                  SWF bytes loaded with allowCodeImport: Adobe AIR (the Android AIR app) refuses them otherwise.
#   com.pickgliss.ui.controls.alert.BaseAlerFrame, com.pickgliss.ui.controls.Frame
#                  confirm dialogs show Hủy bỏ on the left and Đồng ý on the right; for the other popups, which place
#                  their buttons themselves, Frame swaps an OK / Đồng ý / Xác nhận button left of a Hủy bỏ button in the
#                  same row when it is shown.
#   ddt.loader.StartupResourceLoader
#                  the right-click menu only where ContextMenu is supported (not AIR on Android: the error stopped
#                  the loading queue).
#   com.pickgliss.loader.{LoaderManager,CompressTextLoader}, ddt.data.ConfigParaser (and the loader classes
#                  in DDT_Loading.swf, see LOADING_CLASSES)
#                  browser caching: files of the Flash site are loaded as ?h=<content hash> (the hashes come in
#                  <ASSET_HASHES> of config.xml, see Tank.Web/AssetHashes.cs) and cached for good; text/XML
#                  requests lose the per-session ?rnd= and are revalidated with the server's ETag (304).
#   com.pickgliss.loader.LoaderSavingManager (also in DDT_Loading.swf and 1.png)
#                  when the Android AIR app's air.AssetCache is there, SWFs loaded as ?h=<hash> are read from and
#                  saved to the phone through it (the game's own SharedObject cache stays off), so a login only
#                  downloads files whose hash changed.
#
# DDT_Loading.swf also gets classes from "Source Flash/src-loading" (decompiled from DDT_Loading.swf, whose loader
# classes differ from the 2.png copies in src), for the Android AIR app (VD/ddtank-android/air), which logs in by
# itself and loads DDT_Loading.swf into its own application sandbox:
#   DDT_Loading    reads user/key/config from Loading.airParams when the app set it, else from the page as before;
#                  sets the content hashes of config.xml right away, so 2.png and xml.png load as ?h=<hash> too.
#   com.pickgliss.loader.{DisplayLoader,ModuleLoader}
#                  SWF bytes (2.png, UI modules) loaded with allowCodeImport, which AIR requires.
#
# 1.png is the character creation module. It starts with a 37-byte "road7<md5>" header that Loading.swf
# compares with md5.xml; the header is put back unchanged, so md5.xml needs no change. Its classes are
# compiled from "Source Flash/src-register", which holds only the patched classes (decompiled from 1.png):
#   register.view.MainFigureView
#                  sends OldPlayer=true with VisualizeRegister.ashx after the "Người Chơi Cũ" button, so the
#                  server marks the character as an old player and skips its fight-item newbie quests. Both
#                  buttons skip the intro tutorial (3.png), as the only button did before.
#
# Usage: FFDEC=/path/to/ffdec.jar deploy/patch-client.sh     (needs java and python3)
set -euo pipefail
cd "$(dirname "$0")/.."
FFDEC="${FFDEC:?set FFDEC to the path of ffdec.jar}"
CLASSES=(
  phy.maps.Tile
  ddt.data.analyze.ItemTempleteAnalyzer
  ddt.data.analyze.ShopItemAnalyzer
  ddt.data.analyze.ShopItemDisCountAnalyzer
  ddt.data.analyze.ShopItemSortAnalyzer
  ddt.data.analyze.InventoryItemAnalyzer
  ddt.manager.DragManager
  store.view.fusion.StoreIIFusionBG
  ddt.manager.GameInSocketOut
  room.view.roomView.MatchRoomView
  room.view.roomView.DungeonRoomView
  store.view.strength.StoreIIStrengthBG
  quest.QuestRewardCell
  bagAndInfo.info.PlayerInfoView
  ddt.view.character.GameCharacter
  ddt.view.character.BaseCharacterLoader
  ddt.view.character.GameCharacterLoader
  game.view.card.SmallCardsView
  bagAndInfo.bag.SellGoodsBtn
  bagAndInfo.cell.BagCell
  ddt.manager.SoundManager
  game.animations.AnimationSet
  game.objects.SimpleBomb
  game.view.GameView
  game.view.RouteComputer
  game.view.map.MapView
  game.view.experience.ExpView
  ddt.view.tips.GoodTip
  game.view.smallMap.SmallMapView
  CharacterFactory
  littleGame.ScenarioLoader
  ddt.loader.StartupResourceLoader
  com.pickgliss.ui.controls.alert.BaseAlerFrame
  com.pickgliss.ui.controls.Frame
  com.pickgliss.loader.LoaderManager
  com.pickgliss.loader.CompressTextLoader
  com.pickgliss.loader.TextLoader
  com.pickgliss.loader.LoaderSavingManager
  ddt.data.ConfigParaser
)

# DDT_Loading.swf (the loader that starts 2.png) and 1.png hold the com.pickgliss.loader classes the game really
# uses: 2.png is loaded into a child ApplicationDomain, so the parent's copies win over its own.
LOADING_CLASSES=(
  com.pickgliss.loader.LoaderManager
  com.pickgliss.loader.CompressTextLoader
  com.pickgliss.loader.TextLoader
  com.pickgliss.loader.LoaderSavingManager
)

AIR_LOADING_CLASSES=(
  DDT_Loading
  com.pickgliss.loader.DisplayLoader
  com.pickgliss.loader.ModuleLoader
)

REGISTER_CLASSES=(
  register.view.MainFigureView
)

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# patch_swf <file> <header bytes before the SWF> <source folder> <class>...
patch_swf() {
  local file="$1" head="$2" root="$3"
  shift 3
  # CWS (zlib) -> FWS for FFDec
  python3 - "$file" "$work/in.swf" "$head" <<'EOF'
import sys, zlib
d = open(sys.argv[1], "rb").read()[int(sys.argv[3]):]
assert d[:3] in (b"CWS", b"FWS"), "expected a CWS or FWS file"
open(sys.argv[2], "wb").write(d if d[:3] == b"FWS" else b"FWS" + d[3:8] + zlib.decompress(d[8:]))
EOF

  local cur="$work/in.swf" cls src out
  for cls in "$@"; do
    src="$root/${cls//.//}.as"
    out="$work/$cls.swf"
    java -jar "$FFDEC" -replace "$cur" "$out" "$cls" "$src" 2>&1 | grep -v -e "EXPERIMENTAL" -e "^Replacing" || true
    [ -s "$out" ] || { echo "replacing $cls failed"; exit 1; }
    cur="$out"
  done

  # FWS -> CWS (FWS files stay FWS), header length updated, the bytes before the SWF put back
  python3 - "$cur" "$file" "$head" <<'EOF'
import sys, zlib, struct
d = open(sys.argv[1], "rb").read()
orig = open(sys.argv[2], "rb").read()
head = orig[:int(sys.argv[3])]
body = d[8:]
if orig[len(head):len(head) + 3] == b"FWS":
    out = head + b"FWS" + d[3:4] + struct.pack("<I", 8 + len(body)) + body
else:
    out = head + b"CWS" + d[3:4] + struct.pack("<I", 8 + len(body)) + zlib.compress(body, 9)
open(sys.argv[2], "wb").write(out)
print(f"wrote {sys.argv[2]} ({len(out)} bytes)")
EOF
}

patch_swf "Source Flash/FlashSV1/2.png" 0 "Source Flash/src" "${CLASSES[@]}"
patch_swf "Source Flash/FlashSV1/DDT_Loading.swf" 0 "Source Flash/src" "${LOADING_CLASSES[@]}"
patch_swf "Source Flash/FlashSV1/DDT_Loading.swf" 0 "Source Flash/src-loading" "${AIR_LOADING_CLASSES[@]}"
patch_swf "Source Flash/FlashSV1/1.png" 37 "Source Flash/src-register" "${REGISTER_CLASSES[@]}"
# 1.png is the parent of 2.png for a new account (character creation, then the game): same loader classes.
patch_swf "Source Flash/FlashSV1/1.png" 37 "Source Flash/src" "${LOADING_CLASSES[@]}"
