//! The farm: PlayerFarmInventory + PlayerFarm (UserFarmInfo / UserFieldInfo, 30 field slots,
//! the visited friend's farm), the FARM (81) handlers of FarmLogicProcessor and the pet
//! BuyPetExpItem (68/19) that spends the farm's buyExpRemainNum.
//!
//! | sub | handler | status |
//! |---|---|---|
//! | 1 | EnterFarm (own farm + first/daily adopt list, or a friend's farm) | full |
//! | 2 | GrowFields | full |
//! | 4 | GainFields (own field or a friend's: steal) | full |
//! | 6 | PayField | full |
//! | 7 | KillCropField | full |
//! | 8 | HelperPayField | full |
//! | 9 | HelperSwitchField | full |
//! | 16 | ExitFarm | full |
//! | 18 | FarmGropFastforward | full |
//!
//! C# shares UserFieldInfo objects between an online owner and his visitors (EnterFriendFarm
//! keeps references to the owner's CurrentFields). Here a visitor keeps a copy plus
//! `other_shared`; a steal from an online owner's farm works on the owner's live field.
//! GamePlayer.ViFarms and Farm.Status (read by other players) live on `GamePlayer`
//! (`vi_farms`, `farm_status`). FarmProcessor's static lock is `FARM_LOCK`.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use anyhow::{anyhow, bail};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime};
use ddt_core::db::DbName;
use ddt_core::packet::Packet;
use ddt_core::R;

use crate::bag::tr;
use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::out;
use crate::player::{GamePlayer, PlayerData};
use crate::world::{now, World};

pub const CAPACITY: usize = 30;
const MAIL_ITEM_OVERDUE: i32 = 9;
const MSG_GM_NOTICE: i32 = 0;

/// FarmProcessor._syncStop: one farm packet at a time, server-wide.
static FARM_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// (int)double on .NET 8 x64 (cvttsd2si): out of range or NaN gives int.MinValue.
fn cs_int(v: f64) -> i32 {
    if v.is_nan() || v >= 2147483648.0 || v <= -2147483649.0 {
        i32::MIN
    } else {
        v as i32
    }
}

/// DateTime.AddDays: ArgumentOutOfRangeException outside years 1-9999.
fn add_days(d: NaiveDateTime, days: i64) -> anyhow::Result<NaiveDateTime> {
    let r = Duration::try_days(days).and_then(|x| d.checked_add_signed(x)).ok_or_else(|| anyhow!("AddDays({days}): ArgumentOutOfRangeException"))?;
    if r.year() < 1 || r.year() > 9999 {
        bail!("AddDays({days}): ArgumentOutOfRangeException");
    }
    Ok(r)
}

/// DateTime.MinValue.
fn min_date() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(1, 1, 1).and_then(|d| d.and_hms_opt(0, 0, 0)).unwrap_or_default()
}

fn total_ms(a: NaiveDateTime, b: NaiveDateTime) -> f64 {
    let d = a - b;
    d.num_microseconds().map(|u| u as f64 / 1000.0).unwrap_or(d.num_milliseconds() as f64)
}

/// UserFieldInfo. `dirty` is DataObject.IsDirty: every setter (the DB load too) sets it, only
/// SP_Users_Fields_Add clears it.
#[derive(Clone, Debug)]
pub struct Field {
    pub id: i32,
    pub farm_id: i32,
    pub field_id: i32,
    pub seed_id: i32,
    pub plant_time: NaiveDateTime,
    pub accelerate_time: i32,
    pub field_valid_date: i32,
    pub pay_time: NaiveDateTime,
    pub pay_field_time: i32,
    pub gain_count: i32,
    pub auto_seed_id: i32,
    pub auto_fertilizer_id: i32,
    pub auto_seed_id_count: i32,
    pub auto_fertilizer_count: i32,
    pub is_automatic: bool,
    pub is_exit: bool,
    pub automatic_time: NaiveDateTime,
    pub dirty: bool,
}

impl Field {
    fn new(farm_id: i32, field_id: i32, pay_time: NaiveDateTime, pay_field_time: i32) -> Field {
        let n = now();
        Field {
            id: 0,
            farm_id,
            field_id,
            seed_id: 0,
            plant_time: n,
            accelerate_time: 0,
            field_valid_date: 1,
            pay_time,
            pay_field_time,
            gain_count: 0,
            auto_seed_id: 0,
            auto_fertilizer_id: 0,
            auto_seed_id_count: 0,
            auto_fertilizer_count: 0,
            is_automatic: false,
            is_exit: true,
            automatic_time: n,
            dirty: true,
        }
    }

    fn from_row(r: &R) -> Field {
        Field {
            id: r.i32("ID"),
            farm_id: r.i32("FarmID"),
            field_id: r.i32("FieldID"),
            seed_id: r.i32("SeedID"),
            plant_time: r.dt("PlantTime"),
            accelerate_time: r.i32("AccelerateTime"),
            field_valid_date: r.i32("FieldValidDate"),
            pay_time: r.dt("PayTime"),
            pay_field_time: r.i32("payFieldTime"),
            gain_count: r.i32("GainCount"),
            auto_seed_id: r.i32("AutoSeedID"),
            auto_fertilizer_id: r.i32("AutoFertilizerID"),
            auto_seed_id_count: r.i32("AutoSeedIDCount"),
            auto_fertilizer_count: r.i32("AutoFertilizerCount"),
            is_automatic: r.bool("isAutomatic"),
            is_exit: r.bool("IsExit"),
            automatic_time: r.dt("AutomaticTime"),
            dirty: true,
        }
    }

    /// UserFieldInfo.IsValidField (AddDays can throw).
    pub fn is_valid(&self) -> anyhow::Result<bool> {
        if self.pay_field_time != 0 {
            return Ok(add_days(self.pay_time, self.pay_field_time as i64)? > now());
        }
        Ok(true)
    }

    /// UserFieldInfo.isDig.
    pub fn is_dig(&self) -> bool {
        let used = cs_int(total_ms(now(), self.plant_time) / 60000.0);
        self.field_valid_date.wrapping_sub(used.wrapping_add(self.accelerate_time)) <= 0
    }

    /// killCropField's reset.
    fn kill(&mut self) {
        self.seed_id = 0;
        self.field_valid_date = 1;
        self.accelerate_time = 0;
        self.gain_count = 0;
        self.dirty = true;
    }

    fn params(&self, with_id: bool) -> Vec<(&'static str, ddt_core::P)> {
        let mut v: Vec<(&'static str, ddt_core::P)> = vec![
            ("@FarmID", self.farm_id.into()),
            ("@FieldID", self.field_id.into()),
            ("@SeedID", self.seed_id.into()),
            ("@PlantTime", self.plant_time.into()),
            ("@AccelerateTime", self.accelerate_time.into()),
            ("@FieldValidDate", self.field_valid_date.into()),
            ("@PayTime", self.pay_time.into()),
            ("@GainCount", self.gain_count.into()),
            ("@AutoSeedID", self.auto_seed_id.into()),
            ("@AutoFertilizerID", self.auto_fertilizer_id.into()),
            ("@AutoSeedIDCount", self.auto_seed_id_count.into()),
            ("@AutoFertilizerCount", self.auto_fertilizer_count.into()),
            ("@isAutomatic", self.is_automatic.into()),
            ("@AutomaticTime", self.automatic_time.into()),
            ("@IsExit", self.is_exit.into()),
            ("@payFieldTime", self.pay_field_time.into()),
        ];
        if with_id {
            v.insert(0, ("@ID", self.id.into()));
        } else {
            v.push(("@ID", self.id.into()));
        }
        v
    }
}

/// UserFarmInfo (IsDirty as for Field: only SP_Users_Farm_Add clears it).
#[derive(Clone, Debug)]
pub struct FarmInfo {
    pub id: i32,
    pub farm_id: i32,
    pub pay_field_money: String,
    pub pay_auto_money: String,
    pub auto_pay_time: NaiveDateTime,
    pub auto_valid_date: i32,
    pub vip_limit_level: i32,
    pub farmer_name: String,
    pub gain_field_id: i32,
    pub mature_id: i32,
    pub kill_crop_id: i32,
    pub is_auto_id: i32,
    pub is_farm_helper: bool,
    pub buy_exp_remain_num: i32,
    pub is_arrange: bool,
    pub tree_level: i32,
    pub tree_exp: i32,
    pub love_score: i32,
    pub monster_exp: i32,
    pub poultry_state: i32,
    pub count_down_time: NaiveDateTime,
    pub tree_cost_exp: i32,
    pub dirty: bool,
}

impl FarmInfo {
    /// new UserFarmInfo(): everything at its default (strings null, dates MinValue).
    fn blank() -> FarmInfo {
        FarmInfo {
            id: 0,
            farm_id: 0,
            pay_field_money: String::new(),
            pay_auto_money: String::new(),
            auto_pay_time: min_date(),
            auto_valid_date: 0,
            vip_limit_level: 0,
            farmer_name: String::new(),
            gain_field_id: 0,
            mature_id: 0,
            kill_crop_id: 0,
            is_auto_id: 0,
            is_farm_helper: false,
            buy_exp_remain_num: 0,
            is_arrange: false,
            tree_level: 0,
            tree_exp: 0,
            love_score: 0,
            monster_exp: 0,
            poultry_state: 0,
            count_down_time: min_date(),
            tree_cost_exp: 0,
            dirty: false,
        }
    }

    fn from_row(r: &R) -> FarmInfo {
        FarmInfo {
            id: r.i32("ID"),
            farm_id: r.i32("FarmID"),
            pay_field_money: r.str("PayFieldMoney"),
            pay_auto_money: r.str("PayAutoMoney"),
            auto_pay_time: r.dt("AutoPayTime"),
            auto_valid_date: r.i32("AutoValidDate"),
            vip_limit_level: r.i32("VipLimitLevel"),
            farmer_name: r.str("FarmerName"),
            gain_field_id: r.i32("GainFieldId"),
            mature_id: r.i32("MatureId"),
            kill_crop_id: r.i32("KillCropId"),
            is_auto_id: r.i32("isAutoId"),
            is_farm_helper: r.bool("isFarmHelper"),
            buy_exp_remain_num: r.i32("buyExpRemainNum"),
            is_arrange: r.bool("isArrange"),
            tree_level: r.i32("TreeLevel"),
            tree_exp: r.i32("TreeExp"),
            love_score: r.i32("LoveScore"),
            monster_exp: r.i32("MonsterExp"),
            poultry_state: r.i32("PoultryState"),
            count_down_time: r.dt("CountDownTime"),
            tree_cost_exp: r.i32("TreeCostExp"),
            dirty: true,
        }
    }

    fn params(&self, with_id_first: bool) -> Vec<(&'static str, ddt_core::P)> {
        let mut v: Vec<(&'static str, ddt_core::P)> = vec![
            ("@FarmID", self.farm_id.into()),
            ("@PayFieldMoney", self.pay_field_money.as_str().into()),
            ("@PayAutoMoney", self.pay_auto_money.as_str().into()),
            ("@AutoPayTime", self.auto_pay_time.into()),
            ("@AutoValidDate", self.auto_valid_date.into()),
            ("@VipLimitLevel", self.vip_limit_level.into()),
            ("@FarmerName", self.farmer_name.as_str().into()),
            ("@GainFieldId", self.gain_field_id.into()),
            ("@MatureId", self.mature_id.into()),
            ("@KillCropId", self.kill_crop_id.into()),
            ("@isAutoId", self.is_auto_id.into()),
            ("@isFarmHelper", self.is_farm_helper.into()),
        ];
        if with_id_first {
            v.insert(0, ("@ID", self.id.into()));
        } else {
            v.push(("@ID", self.id.into()));
        }
        v.extend([
            ("@buyExpRemainNum", self.buy_exp_remain_num.into()),
            ("@isArrange", self.is_arrange.into()),
            ("@TreeLevel", self.tree_level.into()),
            ("@TreeExp", self.tree_exp.into()),
            ("@LoveScore", self.love_score.into()),
            ("@MonsterExp", self.monster_exp.into()),
            ("@PoultryState", self.poultry_state.into()),
            ("@CountDownTime", self.count_down_time.into()),
            ("@TreeCostExp", self.tree_cost_exp.into()),
        ]);
        v
    }

    /// payFieldMoneyToWeek / ToMonth, payFieldTimeToMonth, payAutoTimeToMonth: "time,money|time,money".
    fn money_part(s: &str, part: usize, idx: usize) -> anyhow::Result<i32> {
        let p = s.split('|').nth(part).ok_or_else(|| anyhow!("IndexOutOfRangeException: '{s}'"))?;
        let v = p.split(',').nth(idx).ok_or_else(|| anyhow!("IndexOutOfRangeException: '{s}'"))?;
        v.trim().parse::<i32>().map_err(|e| anyhow!("FormatException '{v}': {e}"))
    }
}

/// PlayerFarm (the inventory half and the GamePlayer half). Status lives on GamePlayer.
#[derive(Default)]
pub struct PlayerFarm {
    pub farm: Option<FarmInfo>,
    pub fields: Vec<Option<Field>>,
    pub other_farm: Option<FarmInfo>,
    pub other_fields: Vec<Option<Field>>,
    /// The visited farm's owner was online: C# holds his own UserFieldInfo objects.
    pub other_shared: bool,
    loaded: bool,
}

impl PlayerFarm {
    pub fn new() -> PlayerFarm {
        PlayerFarm { fields: vec![None; CAPACITY], other_fields: vec![None; CAPACITY], ..Default::default() }
    }

    /// GetFields: the valid fields in slot order.
    pub fn get_fields(&self) -> anyhow::Result<Vec<&Field>> {
        let mut v = Vec::new();
        for f in self.fields.iter().flatten() {
            if f.is_valid()? {
                v.push(f);
            }
        }
        Ok(v)
    }

    fn get_other_fields(&self) -> anyhow::Result<Vec<&Field>> {
        let mut v = Vec::new();
        for f in self.other_fields.iter().flatten() {
            if f.is_valid()? {
                v.push(f);
            }
        }
        Ok(v)
    }

    /// ripeNum: fields with a seed.
    fn ripe_num(&self) -> i32 {
        self.fields.iter().flatten().filter(|f| f.seed_id != 0).count() as i32
    }

    /// PlayerFarmInventory.AddFieldTo: stores the field (C# then reports failure, so the
    /// FarmID/FieldID fix-ups never run).
    fn add_field_to(&mut self, f: Field, place: i32) {
        if place >= 0 && (place as usize) < CAPACITY {
            self.fields[place as usize] = Some(f);
        }
    }

    /// CreateFarm(ID, name): a new farm and 8 fields (100 years paid).
    fn create_farm(&mut self, world: &World, id: i32, name: &str) {
        let cfg = |k: &str| world.tables.pets.configs.get(k).cloned().unwrap_or_default();
        let n = now();
        let mut f = FarmInfo::blank();
        f.farm_id = id;
        f.farmer_name = name.to_string();
        f.auto_pay_time = n;
        f.pay_auto_money = cfg("PayAutoMoney");
        f.pay_field_money = cfg("PayFieldMoney");
        f.buy_exp_remain_num = 20;
        f.count_down_time = n;
        f.dirty = true;
        self.farm = Some(f);
        // CreateNewField(ID, 0, 8)
        let pay = n.checked_add_months(Months::new(1200)).unwrap_or(n);
        for i in 0..8 {
            self.add_field_to(Field::new(id, i, pay, 876000), i);
        }
    }
}

/// PlayerFarm.LoadFarmLand -> LoadFromDatabase (once): SP_Get_SingleFarm / SP_Get_SingleFields,
/// else CreateFarm.
pub async fn load(world: &World, d: &mut PlayerData) {
    if d.farmland.loaded {
        return;
    }
    let id = d.id();
    let farm = crate::player::rows(world, DbName::Player, "SP_Get_SingleFarm", &[("@ID", id.into())]).await.first().map(FarmInfo::from_row);
    let fields = crate::player::rows(world, DbName::Player, "SP_Get_SingleFields", &[("@ID", id.into())]).await;
    let has = farm.is_some();
    d.farmland.farm = farm;
    if has {
        for r in &fields {
            let f = Field::from_row(r);
            let place = f.field_id;
            d.farmland.add_field_to(f, place);
        }
    }
    if d.farmland.farm.is_none() {
        let nick = d.row.str("NickName");
        d.farmland.create_farm(world, id, &nick);
    }
    d.farmland.loaded = true;
}

/// PlayerFarm.SaveToDatabase.
pub async fn save(world: &World, d: &mut PlayerData) {
    let fm = &mut d.farmland;
    let Some(f) = fm.farm.as_mut() else { return };
    if f.dirty {
        if f.id > 0 {
            if let Err(e) = world.db.call(DbName::Player, "SP_Users_Farm_Update", &f.params(true)).await {
                tracing::error!("SP_Users_Farm_Update: {e:#}");
            }
        } else {
            match world.db.call(DbName::Player, "SP_Users_Farm_Add", &f.params(false)).await {
                Ok(r) => {
                    f.id = r.out_i32("ID").unwrap_or(0);
                    f.dirty = false;
                }
                Err(e) => tracing::error!("SP_Users_Farm_Add: {e:#}"),
            }
        }
    }
    for f in fm.fields.iter_mut().flatten() {
        if !f.dirty {
            continue;
        }
        if f.id > 0 {
            if let Err(e) = world.db.call(DbName::Player, "SP_Users_Fields_Update", &f.params(true)).await {
                tracing::error!("SP_Users_Fields_Update: {e:#}");
            }
        } else {
            match world.db.call(DbName::Player, "SP_Users_Fields_Add", &f.params(false)).await {
                Ok(r) => {
                    f.id = r.out_i32("ID").unwrap_or(0);
                    f.dirty = false;
                }
                Err(e) => tracing::error!("SP_Users_Fields_Add: {e:#}"),
            }
        }
    }
}

async fn update_fields_db(world: &World, f: &Field) {
    if let Err(e) = world.db.call(DbName::Player, "SP_Users_Fields_Update", &f.params(true)).await {
        tracing::error!("SP_Users_Fields_Update: {e:#}");
    }
}

// ---- packets (FARM 81) ----

fn write_field_full(p: &mut Packet, f: &Field) {
    p.write_int(f.field_id);
    p.write_int(f.seed_id);
    p.write_datetime(&f.pay_time);
    p.write_datetime(&f.plant_time);
    p.write_int(f.gain_count);
    p.write_int(f.field_valid_date);
    p.write_int(f.accelerate_time);
}

/// SendEnterFarm(Player, farm, fields).
fn enter_farm_packet(world: &World, d: &PlayerData, farm: &FarmInfo, fields: &[&Field]) -> Packet {
    let pid = d.id();
    let mut p = Packet::with_client(81, pid);
    p.write_byte(1);
    p.write_int(farm.farm_id);
    p.write_bool(farm.is_farm_helper);
    p.write_int(farm.is_auto_id);
    p.write_datetime(&farm.auto_pay_time);
    p.write_int(farm.auto_valid_date);
    p.write_int(farm.gain_field_id);
    p.write_int(farm.kill_crop_id);
    p.write_int(fields.len() as i32);
    for f in fields {
        write_field_full(&mut p, f);
    }
    if farm.farm_id == pid {
        p.write_int(world.prop_i32("FastGrowNeedMoney"));
        p.write_string(&farm.pay_field_money);
        p.write_string(&farm.pay_auto_money);
        p.write_datetime(&farm.auto_pay_time);
        p.write_int(farm.auto_valid_date);
        p.write_int(d.row.i32("VIPLevel"));
        p.write_int(farm.buy_exp_remain_num);
    } else {
        p.write_bool(farm.is_arrange);
    }
    p
}

/// SendHelperSwitchField.
fn helper_switch_packet(pid: i32, farm: &FarmInfo) -> Packet {
    let mut p = Packet::with_client(81, pid);
    p.write_byte(9);
    p.write_bool(farm.is_farm_helper);
    p.write_int(farm.is_auto_id);
    p.write_datetime(&farm.auto_pay_time);
    p.write_int(farm.auto_valid_date);
    p.write_int(farm.gain_field_id);
    p.write_int(farm.kill_crop_id);
    p
}

/// SendtoGather.
fn gather_packet(pid: i32, f: &Field) -> Packet {
    let mut p = Packet::with_client(81, pid);
    p.write_byte(4);
    p.write_bool(true);
    p.write_int(f.field_id);
    p.write_int(f.seed_id);
    p.write_datetime(&f.plant_time);
    p.write_int(f.gain_count);
    p.write_int(f.accelerate_time);
    p
}

/// SendSeeding.
fn seeding_packet(pid: i32, f: &Field) -> Packet {
    let mut p = Packet::with_client(81, pid);
    p.write_byte(2);
    p.write_int(f.field_id);
    p.write_int(f.seed_id);
    p.write_datetime(&f.plant_time);
    p.write_datetime(&f.pay_time);
    p.write_int(f.gain_count);
    p.write_int(f.field_valid_date);
    p
}

/// SendPayFields (GetFieldAt of each id: a null one throws).
fn pay_fields_packet(d: &PlayerData, ids: &[i32]) -> anyhow::Result<Packet> {
    let mut p = Packet::with_client(81, d.id());
    p.write_byte(6);
    p.write_int(d.id());
    p.write_int(ids.len() as i32);
    for &id in ids {
        let f = (id >= 0 && (id as usize) < CAPACITY).then(|| d.farmland.fields[id as usize].as_ref()).flatten();
        let f = f.ok_or_else(|| anyhow!("SendPayFields: no field {id} (NullReferenceException)"))?;
        write_field_full(&mut p, f);
    }
    Ok(p)
}

/// The visitors of `me`'s farm (ViFarms whose Farm.Status is their own id: still in a friend's farm).
fn send_to_visitors(world: &World, me: &GamePlayer, p: &Packet) {
    let vis = me.vi_farms.lock().clone();
    for v in vis {
        if let Some(gp) = world.client_of(v).and_then(|c| c.player()) {
            if gp.farm_status.load(Ordering::SeqCst) == v {
                if let Some(c) = world.client_of(v) {
                    c.send(&mut p.clone());
                }
            }
        }
    }
}

fn type_name(t: u8) -> String {
    match t {
        0 => "FRUSH_FIELD",
        1 => "ENTER_FARM",
        2 => "GROW_FIELD",
        3 => "ACCELERATE_FIELD",
        4 => "GAIN_FIELD",
        5 => "COMPOSE_FOOD",
        6 => "PAY_FIELD",
        7 => "KILLCROP_FIELD",
        8 => "HELPER_PAY_FIELD",
        9 => "HELPER_SWITCH_FIELD",
        16 => "EXIT_FARM",
        17 => "FARM_LAND_INFO",
        18 => "FRAM_GROP_FASTFORWARD",
        19 => "BUY_PET_EXP_ITEM",
        20 => "FARM_GIFTPACKS",
        21 => "FARM_POULTYRLEVEL",
        22 => "FARM_UPGRADEINITTREE",
        23 => "FARM_CALLPOULTYR",
        24 => "FARM_POULTYWAKE",
        25 => "FARM_CONDENSER",
        32 => "FARM_WATER",
        33 => "FARM_POULTYRFEED",
        _ => return t.to_string(),
    }
    .to_string()
}

/// FarmHandler (81) -> FarmProcessor.ProcessData -> FarmLogicProcessor.OnGameData.
pub async fn handle(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let _g = FARM_LOCK.lock().await;
    let t = pkg.read_byte()?;
    println!("Type PKG = {}", type_name(t));
    let r = match t {
        1 => enter_farm(world, client, me, pkg).await,
        2 => grow_fields(world, client, me, pkg).await,
        4 => gain_fields(world, client, me, pkg).await,
        6 => pay_field(world, client, me, pkg).await,
        7 => kill_crop_field(client, me, pkg).await,
        8 => helper_pay_field(world, client, me, pkg).await,
        9 => helper_switch_field(world, client, me, pkg).await,
        16 => {
            me.farm_status.store(0, Ordering::SeqCst);
            Ok(())
        }
        18 => grop_fastforward(world, client, me, pkg).await,
        _ => {
            println!("______________ERROR______________");
            println!("LoadCommandHandler not found!");
            println!("_______________END_______________");
            Ok(())
        }
    };
    if let Err(e) = r {
        tracing::error!("IP:{}, OnGameData is Error: {e:#}", client.peer);
    }
    Ok(())
}

/// CropHelperSwitchField(isStopFarmHelper): the helper's harvest so far; when stopping (or
/// past its total) the crops are mailed and the helper is reset.
async fn crop_helper_switch_field(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, mut is_stop: bool) -> anyhow::Result<()> {
    let Some(farm) = d.farmland.farm.as_ref() else { return Ok(()) };
    if !farm.is_farm_helper {
        return Ok(());
    }
    let t = world.template(farm.is_auto_id).ok_or_else(|| anyhow!("CropHelperSwitchField: no template {} (NullReferenceException)", farm.is_auto_id))?;
    let goods = world.template(t.property4);
    let num2 = farm.auto_valid_date.wrapping_mul(60);
    let ms = total_ms(now(), farm.auto_pay_time);
    let kill = farm.kill_crop_id;
    let num = if ms < 0.0 { num2 } else { num2.wrapping_sub(cs_int(ms)) };
    if num2 == 0 {
        bail!("CropHelperSwitchField: DivideByZeroException");
    }
    let mut num3 = 1i32.wrapping_sub(num.wrapping_div(num2)).wrapping_mul(kill) / 1000;
    if num3 > kill {
        num3 = kill;
        is_stop = true;
    }
    if is_stop {
        let goods = goods.ok_or_else(|| anyhow!("CropHelperSwitchField: no goods {} (NullReferenceException)", t.property4))?;
        let mut item = ItemInfo::create_from_template(goods, 1, 102);
        item.count = num3;
        if num3 > 0 {
            let content = format!("Kết thúc trợ thủ, bạn nhận được {} {}", num3, goods.name);
            let title = tr(world, "Kết thúc trợ thủ, nhận được thức ăn thú cưng!", &[]);
            crate::store::send_item_to_mail(world, client, d, &item, &content, &title, MAIL_ITEM_OVERDUE).await;
            crate::mail::send_mail_response(world, d.id(), crate::mail::MAIL_RESP_RECEIVER);
        }
        let pid = d.id();
        let Some(farm) = d.farmland.farm.as_mut() else { return Ok(()) };
        farm.is_farm_helper = false;
        farm.is_auto_id = 0;
        farm.auto_pay_time = now();
        farm.auto_valid_date = 0;
        farm.gain_field_id = 0;
        farm.kill_crop_id = 0;
        farm.dirty = true;
        client.send(&mut helper_switch_packet(pid, farm));
    }
    Ok(())
}

/// EnterFarm (1): grade 25; the own farm (then the first / daily adopt list) or a friend's.
async fn enter_farm(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    {
        let g = me.data.lock().await;
        let Some(d) = g.as_ref() else { return Ok(()) };
        if d.row.i32("Grade") < 25 {
            out::send_message(client, 0, &tr(world, "Bạn chưa đạt cấp độ 25 không thể vào Nông Trại!", &[]));
            return Ok(());
        }
    }
    let num = pkg.read_int()?;
    if num != me.id {
        return enter_friend_farm(world, client, me, num).await;
    }
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    // PlayerFarm.EnterFarm(true)
    crop_helper_switch_field(world, client, d, false).await?;
    {
        let farm = d.farmland.farm.as_ref().ok_or_else(|| anyhow!("SendEnterFarm: no farm (NullReferenceException)"))?;
        let fields = d.farmland.get_fields()?;
        let mut p = enter_farm_packet(world, d, farm, &fields);
        client.send(&mut p);
    }
    me.farm_status.store(1, Ordering::SeqCst);
    let first = d.row.bool("IsFistGetPet");
    let stale = d.row.dt("LastRefreshPet").date() < now().date();
    if first || stale {
        crate::pet::clear_adopt_pets(world, d).await;
        for p in crate::pet::create_first_adopt_list(world, num, d.row.i32("Grade"), d.row.i32("VIPLevel")) {
            let place = p.place;
            d.pets.add_adopt_pet_to(p, place);
        }
        if first {
            // RemoveFistGetPet
            d.row.set("IsFistGetPet", false);
            d.row.set("LastRefreshPet", now() - Duration::days(1));
        } else {
            // RemoveLastRefreshPet
            d.row.set("LastRefreshPet", now());
        }
    }
    Ok(())
}

/// PlayerFarm.EnterFriendFarm(userId): the owner's live farm when online (and the visitor joins
/// his ViFarms), else the DB rows (a placeholder farm when there are none).
async fn enter_friend_farm(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, user_id: i32) -> anyhow::Result<()> {
    let owner = world.client_of(user_id).and_then(|c| c.player());
    let mut shared = false;
    let mut farm: Option<FarmInfo> = None;
    let mut fields: Vec<Field> = Vec::new();
    if let Some(o) = owner.as_ref() {
        {
            let og = o.data.lock().await;
            if let Some(od) = og.as_ref() {
                farm = od.farmland.farm.clone();
                fields = od.farmland.fields.iter().flatten().cloned().collect();
                shared = true;
            }
        }
        o.vi_farms_add(me.id);
    }
    if farm.is_none() {
        // the owner online without a farm (or offline): the DB rows; offline and no row:
        // CreateFarmForNulll / CreateFieldsForNull
        farm = crate::player::rows(world, DbName::Player, "SP_Get_SingleFarm", &[("@ID", user_id.into())]).await.first().map(FarmInfo::from_row);
        fields = crate::player::rows(world, DbName::Player, "SP_Get_SingleFields", &[("@ID", user_id.into())]).await.iter().map(Field::from_row).collect();
        shared = false;
        if farm.is_none() && owner.is_none() {
            let n = now();
            let mut f = FarmInfo::blank();
            f.farm_id = user_id;
            f.farmer_name = "Null".to_string();
            f.auto_pay_time = n;
            f.is_arrange = true;
            f.dirty = true;
            farm = Some(f);
            fields = (0..8).map(|i| Field::new(user_id, i, n, 365000)).collect();
        }
    }
    me.farm_status.store(me.id, Ordering::SeqCst);
    let Some(farm) = farm else { return Ok(()) };
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let fm = &mut d.farmland;
    fm.other_farm = Some(farm);
    fm.other_fields = vec![None; CAPACITY];
    for f in fields {
        // AddOtherFieldTo (FieldID out of range: skipped)
        let place = f.field_id;
        if place >= 0 && (place as usize) < CAPACITY {
            fm.other_fields[place as usize] = Some(f);
        }
    }
    fm.other_shared = shared;
    let d: &PlayerData = d;
    let farm = d.farmland.other_farm.as_ref().unwrap_or_else(|| unreachable!());
    let fields = d.farmland.get_other_fields()?;
    let mut p = enter_farm_packet(world, d, farm, &fields);
    client.send(&mut p);
    Ok(())
}

/// GrowFields (2): plant a seed (the farm bag's seed is not checked, only removed afterwards).
async fn grow_fields(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let _ = pkg.read_byte()?;
    let template_id = pkg.read_int()?;
    let field_id = pkg.read_int()?;
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let t = world.template(template_id);
    if field_id < 0 || field_id as usize >= CAPACITY {
        bail!("GrowField: field {field_id} (IndexOutOfRangeException)");
    }
    let pid = d.id();
    let p = {
        let f = d.farmland.fields[field_id as usize].as_mut().ok_or_else(|| anyhow!("GrowField: no field {field_id} (NullReferenceException)"))?;
        let t = t.ok_or_else(|| anyhow!("GrowField: no template {template_id} (NullReferenceException)"))?;
        f.seed_id = t.template_id;
        f.plant_time = now();
        f.gain_count = t.property2;
        f.field_valid_date = t.property3;
        f.dirty = true;
        seeding_packet(pid, f)
    };
    send_to_visitors(world, me, &p);
    client.send(&mut p.clone());
    d.farm.remove_template(template_id, 1);
    crate::bag::commit_bag(world, client, d, 13).await;
    crate::quest::fire(world, client, d, crate::quest::Ev::SeedFoodPet);
    Ok(())
}

/// GainFields (4): harvest an own field, or steal one crop from a friend's.
async fn gain_fields(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let num = pkg.read_int()?;
    let field_id = pkg.read_int()?;
    let msg = if num == me.id {
        if gain_field(world, client, me, field_id).await? {
            "Thu hoạch thành công!"
        } else {
            "Thu hoạch thất bại!"
        }
    } else if gain_friend_fields(world, client, me, num, field_id).await? {
        "Thao tác thành công."
    } else {
        "Không thể chộm nữa."
    };
    out::send_message(client, 0, &tr(world, msg, &[]));
    Ok(())
}

/// PlayerFarm.GainField: the crop goes to its bag (or the mail) and the field is reset.
async fn gain_field(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, field_id: i32) -> anyhow::Result<bool> {
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(false) };
    if field_id < 0 || field_id as usize > d.farmland.get_fields()?.len() {
        return Ok(false);
    }
    let f = (field_id as usize) < CAPACITY;
    let f = f.then(|| d.farmland.fields[field_id as usize].as_ref()).flatten().ok_or_else(|| anyhow!("GainField: no field {field_id} (NullReferenceException)"))?;
    if !f.is_dig() {
        return Ok(false);
    }
    let Some(t) = world.template(f.seed_id) else { return Ok(false) };
    let item = world.template(t.property4).map(|g| ItemInfo::create_from_template(g, f.gain_count, 102));
    let pid = d.id();
    let p = {
        let f = d.farmland.fields[field_id as usize].as_mut().unwrap_or_else(|| unreachable!());
        f.kill();
        gather_packet(pid, f)
    };
    // CreateFromTemplate(null) is null: AddTemplate throws after the field was reset
    let item = item.ok_or_else(|| anyhow!("GainField: no goods {} (NullReferenceException)", t.property4))?;
    let mut list = Vec::new();
    if !crate::mail::add_template_item(world, client, d, item.clone()).await {
        list.push(item);
    }
    client.send(&mut p.clone());
    send_to_visitors(world, me, &p);
    crate::quest::fire(world, client, d, crate::quest::Ev::CropPrimary);
    if !list.is_empty() {
        let t = tr(world, "Túi đầy", &[]);
        crate::mail::send_items_to_mail(world, client, d, list, Some(&t), Some(&t), MAIL_ITEM_OVERDUE).await;
        crate::mail::send_mail_response(world, pid, crate::mail::MAIL_RESP_RECEIVER);
    }
    Ok(true)
}

/// PlayerFarm.GainFriendFields(userId, fieldId): one crop from the visited farm's field when it
/// is NOT ripe yet (C# bug) and has more than 9 left.
async fn gain_friend_fields(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, user_id: i32, field_id: i32) -> anyhow::Result<bool> {
    let by_id = world.client_of(user_id).and_then(|c| c.player());
    if field_id < 0 || field_id as usize >= CAPACITY {
        bail!("GainFriendFields: field {field_id} (IndexOutOfRangeException)");
    }
    let fi = field_id as usize;
    // the visited farm: its owner's live field when he was (and is) online
    let (snap, shared_owner) = {
        let g = me.data.lock().await;
        let Some(d) = g.as_ref() else { return Ok(false) };
        let fm = &d.farmland;
        let owner = fm.other_farm.as_ref().map(|f| f.farm_id).filter(|_| fm.other_shared);
        (fm.other_fields[fi].clone(), owner.and_then(|o| world.client_of(o).and_then(|c| c.player())))
    };
    let Some(snap) = snap else { return Ok(false) };
    let live = match shared_owner.as_ref() {
        Some(o) => o.data.lock().await.as_ref().and_then(|od| od.farmland.fields[fi].clone()),
        None => None,
    };
    let field = live.clone().unwrap_or(snap);
    let t = world.template(field.seed_id).ok_or_else(|| anyhow!("GainFriendFields: no template {} (NullReferenceException)", field.seed_id))?;
    let goods = world.template(t.property4);
    // C# returns false when the crop IS ripe: only growing crops can be stolen
    if field.is_dig() {
        return Ok(false);
    }
    if field.gain_count <= 9 {
        return Ok(false);
    }
    let gain = field.gain_count - 1;
    if live.is_some() {
        if let Some(o) = shared_owner.as_ref() {
            if let Some(od) = o.data.lock().await.as_mut() {
                if let Some(f) = od.farmland.fields[fi].as_mut() {
                    f.gain_count = gain;
                    f.dirty = true;
                }
            }
        }
    }
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(false) };
    if let Some(f) = d.farmland.other_fields[fi].as_mut() {
        f.gain_count = gain;
        f.dirty = true;
    }
    let goods = goods.ok_or_else(|| anyhow!("GainFriendFields: no goods {} (NullReferenceException)", t.property4))?;
    let item = ItemInfo::create_from_template(goods, 1, 102);
    let mut list = Vec::new();
    // PropBag.StackItemToAnother(item) || PropBag.AddItem(item)
    let added = d.prop.stack_item_to_another(&item) || {
        let p = d.prop.find_first_empty_slot(d.prop.begin_slot);
        d.prop.add_item_to(item.clone(), p)
    };
    if !added {
        list.push(item);
    }
    crate::bag::commit_bag(world, client, d, 1).await;
    let mine = d.farmland.other_fields[fi].clone().unwrap_or(field);
    match by_id.as_ref() {
        None => {
            for f in d.farmland.other_fields.iter().flatten() {
                update_fields_db(world, f).await;
            }
        }
        Some(o) if o.farm_status.load(Ordering::SeqCst) == 1 => {
            drop(g);
            if let Some(od) = o.data.lock().await.as_mut() {
                // UpdateGainCount(fieldId, count): a null field throws
                match od.farmland.fields[fi].as_mut() {
                    Some(f) => {
                        f.gain_count = gain;
                        f.dirty = true;
                    }
                    None => bail!("UpdateGainCount: no field {field_id} (NullReferenceException)"),
                }
            }
            if let Some(c) = world.client_of(user_id) {
                c.send(&mut gather_packet(user_id, &mine));
            }
            g = me.data.lock().await;
        }
        Some(_) => {}
    }
    let Some(d) = g.as_mut() else { return Ok(true) };
    let pid = d.id();
    client.send(&mut gather_packet(pid, &mine));
    if !list.is_empty() {
        let t = tr(world, "Túi đầy", &[]);
        crate::mail::send_items_to_mail(world, client, d, list, Some(&t), Some(&t), MAIL_ITEM_OVERDUE).await;
        crate::mail::send_mail_response(world, pid, crate::mail::MAIL_RESP_RECEIVER);
    }
    Ok(true)
}

/// PayField (6): rent fields for a week or a month price each.
async fn pay_field(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let msg = tr(world, "Mở rộng thành công!", &[]);
    let num = pkg.read_int()?;
    let mut ids = Vec::new();
    for _ in 0..num.max(0) {
        ids.push(pkg.read_int()?);
    }
    let pay_time = pkg.read_int()?;
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let farm = d.farmland.farm.as_ref().ok_or_else(|| anyhow!("PayField: no farm (NullReferenceException)"))?;
    let cost = if FarmInfo::money_part(&farm.pay_field_money, 1, 0)? != pay_time {
        num.wrapping_mul(FarmInfo::money_part(&farm.pay_field_money, 0, 1)?)
    } else {
        num.wrapping_mul(FarmInfo::money_part(&farm.pay_field_money, 1, 1)?)
    };
    if !crate::actives::money_direct(world, client, d, cost).await {
        return Ok(());
    }
    // CreateField(ID, fieldIds, payFieldTime)
    let pid = d.id();
    for &id in &ids {
        if id < 0 || id as usize >= CAPACITY {
            bail!("CreateField: field {id} (IndexOutOfRangeException)");
        }
        let pay = add_days(now(), (pay_time / 24) as i64)?;
        match d.farmland.fields[id as usize].as_mut() {
            None => {
                let mut f = Field::new(pid, id, pay, pay_time);
                f.dirty = true;
                d.farmland.add_field_to(f, id);
            }
            Some(f) => {
                f.pay_time = pay;
                f.pay_field_time = pay_time;
                f.dirty = true;
            }
        }
    }
    let p = pay_fields_packet(d, &ids)?;
    send_to_visitors(world, me, &p);
    client.send(&mut p.clone());
    out::send_message(client, MSG_GM_NOTICE, &msg);
    Ok(())
}

/// KillCropField (7): dig up a crop.
async fn kill_crop_field(client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let field_id = pkg.read_int()?;
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    if field_id < 0 || field_id as usize >= CAPACITY {
        bail!("killCropField: field {field_id} (IndexOutOfRangeException)");
    }
    let pid = d.id();
    if let Some(f) = d.farmland.fields[field_id as usize].as_mut() {
        f.kill();
        // SendKillCropField
        let mut p = Packet::with_client(81, pid);
        p.write_byte(7);
        p.write_bool(true);
        p.write_int(f.field_id);
        p.write_int(f.seed_id);
        p.write_int(f.accelerate_time);
        client.send(&mut p);
    }
    Ok(())
}

/// HelperPayField (8): pays 300 (a month) or 100 and answers with a blank farm carrying only
/// the AutoValidDate; the farm itself is not extended.
async fn helper_pay_field(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let msg = tr(world, "Gia hạn trợ thủ thành công!", &[]);
    let num = pkg.read_int()?;
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let farm = d.farmland.farm.as_ref().ok_or_else(|| anyhow!("HelperPayField: no farm (NullReferenceException)"))?;
    let cost = if FarmInfo::money_part(&farm.pay_auto_money, 1, 0)? != num { 100 } else { 300 };
    if crate::actives::money_direct(world, client, d, cost).await {
        let mut f = FarmInfo::blank();
        f.auto_valid_date = num;
        out::send_message(client, MSG_GM_NOTICE, &msg);
        client.send(&mut helper_switch_packet(d.id(), &f));
    }
    Ok(())
}

/// HelperSwitchField (9): start the farm helper (Money when the client says -1, GiftToken for
/// -2; MoneyDirect is tried first either way) or stop it.
async fn helper_switch_field(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let mut msg = "Kích hoạt trợ thủ thất bại!";
    let flag = pkg.read_bool()?;
    let seed_id = pkg.read_int()?;
    let seed_time = pkg.read_int()?;
    let have_count = pkg.read_int()?;
    let get_count = pkg.read_int()?;
    let num3 = pkg.read_int()?;
    let num4 = pkg.read_int()?;
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let mut ok = false;
    if flag {
        if crate::actives::money_direct(world, client, d, num4).await && num3 == -1 {
            ok = true;
        } else if d.row.i32("GiftToken") < num4 || num3 != -2 {
            msg = if num3 != -1 { "Xu khóa không đủ!" } else { "Xu không đủ!" };
        } else {
            crate::bag::remove_gift_token(client, d, num4);
            ok = true;
        }
    } else {
        msg = "Hủy trợ thủ thành công!";
        crop_helper_switch_field(world, client, d, true).await?;
    }
    if ok {
        msg = "Kích hoạt trợ thủ thành công!";
        // PlayerFarm.HelperSwitchField -> HelperSwitchFields
        let pid = d.id();
        let fm = &mut d.farmland;
        if flag {
            for f in fm.fields.iter_mut().flatten() {
                f.kill();
            }
        }
        let farm = fm.farm.as_mut().ok_or_else(|| anyhow!("HelperSwitchFields: no farm (NullReferenceException)"))?;
        farm.is_farm_helper = flag;
        farm.is_auto_id = seed_id;
        farm.auto_pay_time = now();
        farm.auto_valid_date = seed_time;
        farm.gain_field_id = get_count / 10;
        farm.kill_crop_id = get_count;
        farm.dirty = true;
        client.send(&mut helper_switch_packet(pid, farm));
        d.farm.remove_template(seed_id, have_count);
        crate::bag::commit_bag(world, client, d, 13).await;
    }
    out::send_message(client, MSG_GM_NOTICE, &tr(world, msg, &[]));
    Ok(())
}

/// FarmGropFastforward (18): FastGrowNeedMoney per planted field, in GiftToken or Money;
/// FastGrowSubTime minutes off one field or all of them.
async fn grop_fastforward(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let flag = pkg.read_bool()?;
    let all = pkg.read_bool()?;
    let field_id = pkg.read_int()?;
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let num = d.farmland.ripe_num();
    let cost = world.prop_i32("FastGrowNeedMoney").wrapping_mul(num);
    if cost <= 0 {
        return Ok(());
    }
    let paid = if flag {
        cost <= d.row.i32("GiftToken") && crate::bag::remove_gift_token(client, d, cost) > 0
    } else {
        cost <= d.row.i32("Money") && crate::shop::remove_money(world, client, d, cost).await > 0
    };
    if !paid {
        return Ok(());
    }
    out::send_message(client, 0, &format!("Thành công! bạn đã rút ngắn 30 phút thời gian trồng của {num} cây"));
    let sub = world.prop_i32("FastGrowSubTime");
    let fm = &mut d.farmland;
    if all {
        for f in fm.fields.iter_mut().flatten() {
            if f.seed_id != 0 {
                f.accelerate_time = f.accelerate_time.wrapping_add(sub);
                f.dirty = true;
            }
        }
    } else {
        if field_id < 0 || field_id as usize >= CAPACITY {
            bail!("GropFastforward: field {field_id} (IndexOutOfRangeException)");
        }
        if let Some(f) = fm.fields[field_id as usize].as_mut() {
            if f.seed_id != 0 {
                f.accelerate_time = f.accelerate_time.wrapping_add(sub);
                f.dirty = true;
            }
        }
    }
    // SenddoMature
    let mut p = Packet::with_client(81, d.id());
    p.write_byte(3);
    p.write_int(CAPACITY as i32);
    for f in &d.farmland.fields {
        match f {
            Some(f) => {
                p.write_bool(true);
                p.write_int(f.field_id);
                p.write_int(f.gain_count);
                p.write_int(f.accelerate_time);
            }
            None => p.write_bool(false),
        }
    }
    client.send(&mut p);
    Ok(())
}

/// BuyPetExpItem (68/19): pet food 334102 for Money (isBand) or GiftToken / Money; the price
/// row is picked by the farm's buyExpRemainNum.
pub async fn buy_pet_exp_item(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let is_band = pkg.read_bool()?;
    if d.row.bool("HasBagPassword") && d.row.bool("IsLocked") {
        out::send_message(client, 0, &tr(world, "Bag.Locked", &[]));
        return Ok(());
    }
    let time_buy = d.farmland.farm.as_ref().ok_or_else(|| anyhow!("BuyPetExpItem: no farm (NullReferenceException)"))?.buy_exp_remain_num;
    let real = if (1..=19).contains(&time_buy) { 21 - time_buy } else { 1 };
    let Some(&(need, item_count)) = world.tables.pets.exp_item_prices.get(&real) else { return Ok(()) };
    if time_buy < 1 {
        return Ok(());
    }
    let mut cont = false;
    if is_band {
        if money_direct_anti_mult(world, client, d, need).await {
            cont = true;
        }
    } else if need <= d.row.i32("GiftToken") {
        crate::bag::remove_gift_token(client, d, need);
        cont = true;
    } else if need < d.row.i32("Money") {
        crate::shop::remove_money(world, client, d, need).await;
        cont = true;
    }
    if !cont {
        out::send_message(client, 0, &tr(world, "PetHandler.Msg14", &[]));
        return Ok(());
    }
    let t = world.template(334102).ok_or_else(|| anyhow!("BuyPetExpItem: no template 334102 (NullReferenceException)"))?;
    let mut item = ItemInfo::create_from_template(t, item_count, 102);
    item.is_binds = true;
    let bt = crate::bag::template_bag_type(t.category_id);
    crate::mail::add_template_item_view(world, client, d, item, bt, "RouletteTypeGet").await;
    let farm = d.farmland.farm.as_mut().unwrap_or_else(|| unreachable!());
    farm.buy_exp_remain_num -= 1;
    farm.dirty = true;
    let mut p = Packet::new(68);
    p.write_byte(19);
    p.write_int(farm.buy_exp_remain_num);
    client.send(&mut p);
    Ok(())
}

/// GamePlayer.MoneyDirect(value, IsAntiMult: true, false): the check counts MoneyLock but
/// RemoveMoney(value, true, false) only takes Money (nothing when Money is short).
async fn money_direct_anti_mult(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, value: i32) -> bool {
    if value < 0 {
        return false;
    }
    if d.row.i32("Money") as i64 + d.row.i32("MoneyLock") as i64 >= value as i64 {
        if value > 0 && value <= d.row.i32("Money") {
            d.row.set("Money", d.row.i32("Money") - value);
            crate::player::update_event_condition_plus(world, client, d, 3, value).await;
            crate::player::update_event_condition_plus(world, client, d, 5, value).await;
            crate::props::on_properties_changed(client, d);
            crate::props::on_properties_changed(client, d);
        }
        let log = format!("Tài khoản {}sử dụng {}xu ở tài khoản{}", d.row.str("UserName"), value, d.row.str("NickName"));
        crate::shop::add_log(world, d, "RemoveMoney", &log).await;
        crate::props::on_properties_changed(client, d);
        return true;
    }
    crate::actives::send_insufficient_money(client, d.id(), 0);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cs_int_overflow() {
        assert_eq!(cs_int(1.9), 1);
        assert_eq!(cs_int(-1.9), -1);
        assert_eq!(cs_int(3e9), i32::MIN);
        assert_eq!(cs_int(-3e9), i32::MIN);
    }

    #[test]
    fn money_parts() {
        let s = "168,100|720,300";
        assert_eq!(FarmInfo::money_part(s, 0, 1).unwrap(), 100);
        assert_eq!(FarmInfo::money_part(s, 1, 0).unwrap(), 720);
        assert_eq!(FarmInfo::money_part(s, 1, 1).unwrap(), 300);
        assert!(FarmInfo::money_part("1,2", 1, 0).is_err());
    }

    #[test]
    fn add_days_range() {
        let d = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
        assert!(add_days(d, 876000).is_ok());
        assert!(add_days(d, 3_000_000).is_err());
    }
}
