# GameAdmin.Web port: status (2026-12-08)

## What is ported
`rust/crates/game-admin`, binary `game-admin GameAdmin.Web.dll.config appSettings.local.config` (run from
`/app/GameAdmin.Web`, ready line `GameAdmin listening on <Admin.Urls>`). Deploy: `DDTANK_ADMIN_IMPL=rust` in
deploy/docker/start.sh (default dotnet); the Dockerfile builds and copies `game-admin`.

All of GameAdmin.Web/*.cs:
- `server.rs` (Program.cs): `/login` GET/POST (Admin.Password, SHA-256 + fixed-time compare, 1 s delay on a
  failure, ReturnUrl only when local), `/logout`, the 9 page routes, `POST /Admin/mainRequest.ashx/{method}` and
  `/mainRequest.ashx/{method}` (401 when not signed in; pages redirect to `/login?ReturnUrl=...`), static
  Images/Scripts/Styles (case-insensitive). Routes ignore case, as ASP.NET's do.
- `webforms.rs` (WebFormsLite.cs), `pages.rs` (ItemPages.cs), `item_html.rs` (ItemHtml.cs), `methods.rs`
  (AdminMethods.cs: all 14 page methods, argument binding by name ignoring case, the same error JSON),
  `users.rs` (UsersBussiness.cs), `json.rs` (Newtonsoft's loose JObject.Parse, ToObject conversions, and
  SerializeObject's escaping), `bussiness.rs` (ProduceBussiness / ServiceBussiness / PlayerBussiness.SendMail +
  AddGoods, ItemMgr, WorldEventMgr.SendItemsToMail, ItemInfo.CreateFromTemplate/CloneFromTemplate/OpenHole).

Shared instead of duplicated:
- `ddt-core::player`: PlayerInfo / InitPlayerInfo / GetUserSingleByUserName|NickName|UserID (moved out of
  tank-web's auth.rs, which now calls it).
- `ddt-core::web` (feature `web`): the Center SOAP client (moved from tank-web/src/center.rs, plus `Reload`) and
  the static-file helpers (resolve / content types / conditional GET, moved from tank-web).
- `ddt-core::html`: WebUtility.HtmlEncode / HtmlDecode. tank-web's `html_encode` now uses it, which also fixes it
  to encode U+00A0..U+00FF as `&#NNN;` and non-BMP characters as `&#NNNNN;` like .NET (it did not before).
- game-logic's `ItemTemplateInfo` gained CanCompose, CanEquip, CanStrengthen, Hole, MaxCount, NeedSex, Quality;
  `init_item_template_info` now also reads them and BindType (it left BindType at 0, so
  `ItemInfo::create_from_template` always gave IsBinds false). The item insert reuses
  `game_logic::ItemInfo::create_from_template`.
- GameProperties defaults of the 8 game options are a table in methods.rs (game-logic's GameProperties only has
  the battle's keys).

## How it was verified
Test stack `ddtrs` (image built from this tree), `127.0.0.1:16401`. The same curl script (not in the repo)
(~20 page/static requests, 48 page-method calls, DB rows written) was run against
the .NET GameAdmin.Web (`DDTANK_ADMIN_IMPL=dotnet`, same image) and the Rust one, outputs diffed:
- login (wrong / right / non-local ReturnUrl), the unauthenticated redirect and 401: identical.
- every page (Default, sendMail5Item, serverConfig, notice, users, popup, popupInfo, customItem incl. error
  cases, case-insensitive paths), statics and 404: byte-identical bodies.
- page methods: Search_Item, Load_ItemIcon, Load_ItemIconFilter (Vietnamese keyword "Kiên Cường", folded
  "cuong", ID, empty, none found), Load_ItemIcon2, AddItemsMail, GetUsers, Get/SetGameOption (Reloaded true via
  the Rust Center), Get/Save/DeleteEdictum, SendMoney, SendMailByAdmin (no items, defaults, 5 items incl.
  MaxCount-1 splitting, OpenHole holes, ValidDate > 999 -> 365, unknown template, 7 items -> 2 mails), SelectFunc,
  unknown method, missing / unconvertible argument, bad JSON: identical bodies except the two differences below.
- rows written for rstestc1 (User_Messages and Sys_Users_Goods, every column except IDs/times): identical.

## Differences
- An exception inside SendMailByAdmin answers `Encode(e.ToString())`: the Rust text is the exception's first
  line only (`System.FormatException: The input string 'abc' was not in a correct format.`), without .NET's
  stack trace.
- JSON parse error messages are Newtonsoft's for the cases seen (unexpected end, not an object); other malformed
  bodies get a similar but not always identical message.
- The login cookie is a ticket signed (HMAC-SHA256) with a key derived from Admin.Password, not an ASP.NET Data
  Protection ticket: cookies of one implementation are not accepted by the other; changing the password signs
  everyone out. Same name and attributes, 12 h lifetime, sliding renewal after 6 h.
- HTTP details: header names are lower case and there is no `Server: Kestrel`; a URL with raw `<`/`>` (not
  percent-encoded) is refused with 400 by hyper where Kestrel accepted it (browsers always encode them).
- WebUtility.HtmlDecode (only for asp:Label `Text=` attributes, all empty in this site) knows the markup and
  Latin-1 entity names, not .NET's whole HTML 4 list.
- FoldText drops every combining mark (Mn, Mc, Me), .NET only NonSpacingMark (Mn): no difference for Vietnamese.
- InitItemTemplateInfo / InitEdictum do not fail on a NULL column the way the C# casts do (except Edictum dates).
- The C# ItemMgr fills its dictionary while loading (Load_ItemIconFilter could see a partial list); the Rust one
  is empty until loaded, then falls back to SP_Items_All like C# does for an empty list.
