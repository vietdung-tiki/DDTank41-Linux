# Porting the .NET servers to Rust

The goal is byte-identical behaviour: same URLs, same response bodies and headers, same database
calls, so a Rust service can replace a .NET one without the Flash client noticing.

## Layout

- `crates/ddt-core`: shared pieces.
  - `db`: stored procedure calls (`Db::call`), rows read by column name (`R`).
  - `xml::El`: XElement-style builder. `to_xml()` matches `XElement.ToString(false)`.
  - `netfmt`: .NET formatting of doubles and dates.
  - `zlib`, `config::AppSettings`.
- `crates/tank-web`: Tank.Web (the login site and the `/Request/*.ashx` API).
  - `handlers/<area>.rs`: one module per area. Each has `register()` listing its URLs.
  - `legacy.rs`: csFunction, LanguageMgr, PlayerManager, LoadingManager, url/html encoding.
  - `center.rs`: calls to Center.Service (SOAP over HTTP, same operations as CenterServiceClient).
  - `pages.rs`: config.xml, CreateLogin.aspx, LoginGame.aspx, playgame.aspx.

## Writing a handler

```rust
pub fn register(r: &mut Registry) {
    r.add("/Request/BallList.ashx", crate::h!(ball_list));
}

async fn ball_list(ctx: &mut Ctx) -> HandlerResult {
    let id = ctx.req_i32("id")?;          // int.Parse(context.Request["id"]); throws -> HTTP 500
    let name = ctx.req("name");           // context.Request["name"] (query, then form, then cookies)
    let rows = ctx.app.db.call(DbName::Player, "SP_X", &[("@ID", id.into())]).await?;
    ...
    Ok(Resp::text(result.to_xml()))       // context.Response.Write(...)
}
```

`handlers/templates_a.rs` (BallList) is the worked example. It matches the .NET output byte for byte.

### Which database

The C# Bussiness class decides:

| C# class | Base class | Rust `DbName` |
|---|---|---|
| PlayerBussiness, ConsortiaBussiness, ItemRecordBussiness, OrderBussiness, CookieInfoBussiness, ServiceBussiness, UserInfoBussiness, ManageBussiness | BaseBussiness | `Player` |
| ProduceBussiness, PveBussiness, MapBussiness, ActiveBussiness, AreaBussiness | BaseCrossBussiness | `Game` |
| MemberShipBussiness | | `Membership` |

### Matching the C# exactly

- **Parameters.** Pass them with the C# names (`"@UserID"`). Output parameters and the T-SQL
  RETURN value come back in `ProcResult::outs`: use `out_i32("@Result")` and `ret()`.
- **Attributes.** `new XAttribute(name, value)` formats by the value's C# type. Read each column
  with the getter for the C# property's type: `i32`, `bool`, `f64`, `str`, `dt`. A `bool` writes
  "true"/"false". A double writes XmlConvert's shortest form. A DateTime writes
  `2010-09-13T00:00:00` (plus fractional seconds when they are non-zero). Attribute order is the
  order of the C# code.
- **ToString().** When the C# calls `.ToString()` first, use `netfmt`:
  - DateTime: `dt_str`, giving `MM/dd/yyyy HH:mm:ss` (invariant culture).
  - bool: "True"/"False".
  - double: `f64_str`.
- **Builders.** Wrap the items as the C# does: `value` and `message` attributes on `<Result>`,
  added after the items, are written before them anyway. Many handlers end with
  `csFunction.CreateCompressXml(context, result, "Name", true)`. Use
  `legacy::create_compress_xml`, which writes `Tank.Request/Name.xml` and returns
  `Build:Name.xml,Success!`. Keep a `pub async fn build_x(app: &App) -> String` for each builder,
  because CreateAllXml calls them all.
- **Errors.** Exceptions the C# catches become the same fallback output. Exceptions it does not
  catch (int.Parse of a missing parameter...) become `Err(...)`, which gives an empty HTTP 500,
  as .NET does.
- **Texts.** `LanguageMgr.GetTranslation(id, args)` is `ctx.app.lang.t(id, &[&a, &b])`.
- **Center.** CenterServiceClient calls go through `center::call` / `call_bool` /
  `call_int` / `get_server_list` / `validate_login_and_get_id`. Add typed wrappers there when
  you need them.

## Testing against the running .NET server

The .NET Tank.Web runs in the container `ddtank-game-1`, port 16200. Run your Rust build on your
own port with your own config, then compare:

```sh
cargo build -p tank-web
./target/debug/tank-web ../Tank.Web/App.config <your local.config> &   # listens on RS_PORT
RS_PORT=<port> RS_REQ=<your req dir> tools/compare.sh get  '/Request/X.ashx?id=1'
RS_PORT=<port> RS_REQ=<your req dir> tools/compare.sh post '/Request/X.ashx' 'a=1&b=2'
RS_PORT=<port> RS_REQ=<your req dir> tools/compare.sh build Name '/Request/Name.ashx'
```

- **Snapshots.** `compare.sh` snapshots and restores the container's Tank.Request XML files
  around every .NET call, so the live server keeps its files. Never call the .NET server any
  other way.
- **Writes.** Handlers that change the database (rename, register, buy, send...) run on both
  servers when compared. Only compare them with inputs that fail validation, or on test
  accounts or data you create yourself, named `rstest...`. Never change real players' data.
  Never delete rows.
- **Finding inputs.** Read real ids from the database:
  `docker exec ddtank-mariadb-1 mariadb -uddtank -p"$PW" ...`, with the password from
  `deploy/docker/.env` read into a variable. Never print it.
