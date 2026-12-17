//! GamePlayer as the battle engine's `IGamePlayer` (Game.Server/GamePlayer.cs implements
//! IGamePlayer): the players of the games Road runs itself ([`crate::games`]).
//!
//! Lives on the game thread. What the engine reads (PlayerCharacter, weapons, healstone, pet,
//! buffers, base attack/defence/blood, the GP/offer rates) is a snapshot taken when the game is
//! created, decoded from the same per-player block Road sends to a Fighting server
//! (FightServerConnector.SendAddRoom, built by [`crate::fight::add_room_packet`]), so the engine
//! sees what a Fighting server would see. C#'s engine reads the live GamePlayer instead; the
//! values only differ when they change during the game.
//!
//! What the engine changes (GP, gold, offer, items, quests, the room's game player id...) runs
//! the GamePlayer methods directly, under the player's data lock, blocking the game thread like
//! C#'s game thread runs them inline.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use chrono::NaiveDateTime;
use game_logic::data::item_info::ItemInfo as EItem;
use game_logic::prelude::*;

use crate::client::ClientHandle;
use crate::player::GamePlayer as RoadGamePlayer;
use crate::world::World;
use crate::{bag, fight, out, props};

/// What the room task hands the game thread for one player (all `Send`).
pub struct Spec {
    pub id: i32,
    pub team: i32,
    pub gp: Arc<RoadGamePlayer>,
    pub client: Arc<ClientHandle>,
    pub world: Arc<World>,
    pub rt: tokio::runtime::Handle,
}

/// The weapon / healstone fields of the block (Fighting's ProxyPlayerInfo).
#[derive(Default)]
struct Gear {
    template_id: i32,
    weapon_strength_level: i32,
    gold_template_id: i32,
    gold_begin_time: Option<NaiveDateTime>,
    gold_valid_date: i32,
    second_weapon: i32,
    strength_level: i32,
    healstone: i32,
    healstone_count: i32,
}

/// `ItemInfo.CreateFromTemplate(ItemMgr.FindItemTemplate(id), 1, 1)`.
fn create(id: i32) -> Rc<EItem> {
    let t = ItemMgr::find_item_template(id).unwrap_or_else(|| panic!("NullReferenceException: no item template {id}"));
    EItem::create_from_template(t, 1, 1).expect("null: CreateFromTemplate")
}

impl Gear {
    fn main_weapon(&self) -> Option<Rc<EItem>> {
        let mut item = None;
        if self.template_id != 0 {
            let i = create(self.template_id);
            i.strengthen_level.set(self.weapon_strength_level);
            item = Some(i);
        }
        if self.gold_template_id != 0 {
            if let Some(i) = &item {
                i.gold_equip.set(ItemMgr::find_item_template(self.gold_template_id));
                if let Some(t) = self.gold_begin_time {
                    i.gold_begin_time.set(t);
                }
                i.gold_valid_date.set(self.gold_valid_date);
            }
        }
        item
    }

    fn second_weapon(&self) -> Option<Rc<EItem>> {
        (self.second_weapon != 0).then(|| {
            let i = create(self.second_weapon);
            i.strengthen_level.set(self.strength_level);
            i
        })
    }

    fn healstone(&self) -> Option<Rc<EItem>> {
        (self.healstone != 0).then(|| {
            let i = create(self.healstone);
            i.count.set(self.healstone_count);
            i
        })
    }
}

pub struct RoadPlayer {
    id: i32,
    team: i32,
    gp: Arc<RoadGamePlayer>,
    client: Arc<ClientHandle>,
    world: Arc<World>,
    rt: tokio::runtime::Handle,
    character: Rc<PlayerInfo>,
    main_weapon: Option<Rc<EItem>>,
    second_weapon: Option<Rc<EItem>>,
    healstone: Option<Rc<EItem>>,
    pet: Option<Rc<UsersPetInfo>>,
    match_info: Rc<UserMatchInfo>,
    equip_effect: Vec<i32>,
    fight_buffs: Vec<Rc<BufferInfo>>,
    card_buff: Vec<i32>,
    zone_id: i32,
    zone_name: String,
    base_attack: f64,
    base_defence: f64,
    base_blood: f64,
    is_viewer: Cell<bool>,
    can_use_prop: Cell<bool>,
    can_x2_exp: Cell<bool>,
    can_x3_exp: Cell<bool>,
    game_player_id: Cell<i32>,
    game_id: Cell<i32>,
    server_id: Cell<i32>,
    current_enemy_id: Cell<i32>,
    gp_add_plus: Cell<f64>,
    offer_add_plus: Cell<f64>,
    gp_apprentice_online: Cell<f64>,
    gp_apprentice_team: Cell<f64>,
    gp_spouse_team: Cell<f64>,
    is_account_limit: Cell<bool>,
    process_labyrinth_award: RefCell<String>,
}

/// Runs `$body` with the player's data (`None` once the player is gone), blocking the game thread.
macro_rules! with_data {
    ($s:expr, |$w:ident, $c:ident, $d:ident| $body:expr) => {{
        let ($w, $c, gp, ch) = ($s.world.clone(), $s.client.clone(), $s.gp.clone(), $s.character.clone());
        $s.rt.block_on(async move {
            let mut g = gp.data.lock().await;
            match g.as_mut() {
                Some($d) => {
                    let r = $body;
                    sync_character(&ch, $d);
                    Some(r)
                }
                None => None,
            }
        })
    }};
}

/// C#'s engine reads the GamePlayer's live PlayerCharacter (PVPGame's GAME_OVER writes GP right
/// after AddGP): the fields the side effects change are copied back into the snapshot.
fn sync_character(c: &PlayerInfo, d: &crate::player::PlayerData) {
    let r = &d.row;
    c.gp.set(r.i32("GP"));
    c.grade.set(r.i32("Grade"));
    c.money.set(r.i32("Money"));
    c.offer.set(r.i32("Offer"));
    c.win.set(r.i32("Win"));
    c.total.set(r.i32("Total"));
}

/// GamePlayer.permissionChars.
const PERMISSION_CHARS: [char; 4] = ['1', '3', '7', 'F'];
/// GamePlayer.fightlabpermissionChars.
const FIGHTLAB_PERMISSION_CHARS: [char; 4] = ['0', '1', '2', '3'];

/// GamePlayer.m_pvepermissions: PlayerCharacter.PvePermission, or InitPvePermission (50 x '1')
/// when it is empty (LoadFromDatabase; every change writes both).
fn pve_permissions(d: &crate::player::PlayerData) -> Vec<char> {
    let s = d.row.str("PvePermission");
    if s.is_empty() {
        vec!['1'; 50]
    } else {
        s.chars().collect()
    }
}

/// GamePlayer.m_fightlabpermissions: PlayerCharacter.FightLabPermission, or
/// InitFightLabPermission ('1' then 49 x '0') when it is empty.
fn fight_lab_permissions(d: &crate::player::PlayerData) -> Vec<char> {
    let s = d.row.str("FightLabPermission");
    if s.is_empty() {
        let mut v = vec!['0'; 50];
        v[0] = '1';
        v
    } else {
        s.chars().collect()
    }
}

/// `array[index]` with C#'s IndexOutOfRangeException.
fn at<T: Copy>(a: &[T], index: i32, what: &str) -> Result<T, String> {
    if index < 0 || index as usize >= a.len() {
        return Err(format!("IndexOutOfRangeException: {what}[{index}]"));
    }
    Ok(a[index as usize])
}

/// GamePlayer.IsPvePermission(copyId, hardLevel) (GamePlayer.cs:2918). Err = the C# exception.
pub fn is_pve_permission(d: &crate::player::PlayerData, copy_id: i32, hard_level: i32) -> Result<bool, String> {
    let perm = pve_permissions(d);
    if copy_id <= perm.len() as i32 && copy_id > 0 {
        return Ok(perm[copy_id as usize - 1] >= at(&PERMISSION_CHARS, hard_level, "permissionChars")?);
    }
    Ok(true)
}

/// GamePlayer.IsFightLabPermission(copyId, hardLevel) (GamePlayer.cs:3221). Err = the C# exception.
pub fn is_fight_lab_permission(d: &crate::player::PlayerData, copy_id: i32, hard_level: i32) -> Result<bool, String> {
    let perm = fight_lab_permissions(d);
    if copy_id > perm.len() as i32 || copy_id <= 0 {
        return Ok(true);
    }
    let num = (copy_id - 5) * 2;
    Ok(at(&perm, num, "m_fightlabpermissions")? >= at(&FIGHTLAB_PERMISSION_CHARS, hard_level + 1, "fightlabpermissionChars")?)
}

/// GamePlayer.SetPvePermission(copyId, hardLevel) (GamePlayer.cs:5014). Err = the C# exception.
fn set_pve_permission(c: &ClientHandle, d: &mut crate::player::PlayerData, copy_id: i32, hard_level: i32) -> Result<bool, String> {
    let mut perm = pve_permissions(d);
    if copy_id <= perm.len() as i32 && copy_id > 0 && hard_level != EHardLevel::Epic.0 {
        let need = at(&PERMISSION_CHARS, if hard_level - 1 < 0 { hard_level } else { hard_level - 1 }, "permissionChars")?;
        if perm[copy_id as usize - 1] == need {
            perm[copy_id as usize - 1] = at(&PERMISSION_CHARS, hard_level, "permissionChars")?;
            d.row.set("PvePermission", perm.iter().collect::<String>());
            props::on_properties_changed(c, d);
            return Ok(true);
        }
    }
    Ok(false)
}

/// The rewards part of GamePlayer.SetFightLabPermission (GamePlayer.cs:3144-3191): the
/// DropInventory.FightLabUserDrop items (drawn by the engine on the game thread) into the prop bag
/// or the mail, the special items as gold / money / gift token / GP, and the GM notice.
async fn fight_lab_rewards(w: &World, c: &Arc<ClientHandle>, d: &mut crate::player::PlayerData, info: Vec<Option<crate::item::ItemInfo>>) {
    let (mut gold, mut money, mut gift_token, mut gp) = (0, 0, 0, 0);
    let mut flag = false;
    let mut text = bag::tr(w, "Phần thưởng từ phòng tập", &[]) + ": ";
    let count = info.len();
    for item in info {
        // an engine item whose template Road does not know: C# would have the same item here
        let Some(item) = item else { continue };
        let name = w.template(item.template_id).map(|t| t.name.clone()).unwrap_or_default();
        text = text + &bag::tr(w, "Game.Server.Quests.FinishQuest.RewardProp", &[&name, &item.count]) + " ";
        let special = matches!(item.template_id, 11107 | -100 | -200 | -300);
        if count > 0 && d.prop.empty_count(d.prop.begin_slot) < 1 {
            if !special {
                let content = bag::tr(w, "Game.Server.GameUtils.Content2", &[]);
                let title = bag::tr(w, "Game.Server.GameUtils.Title2", &[]);
                if crate::mail::send_items_to_mail(w, c, d, vec![item.clone()], Some(&content), Some(&title), crate::mail::MAIL_TYPE_ITEM_OVERDUE).await {
                    crate::mail::send_mail_response(w, d.id(), crate::mail::MAIL_RESP_RECEIVER);
                }
                flag = true;
            }
        } else if !special {
            let stacked = d.prop.stack_item_to_another(&item);
            if !stacked {
                let begin = d.prop.begin_slot;
                let _ = d.prop.try_add_item(item.clone(), begin);
            }
            // outside Begin/CommitChanges: the bag update goes out at once
            bag::commit_bag(w, c, d, 1).await;
        }
        // ItemInfo.FindSpecialItemInfo(item, ref gold, ref money, ref giftToken, ref gp)
        match item.template_id {
            -300 => gift_token += item.count,
            -200 => money += item.count,
            -100 => gold += item.count,
            11107 => gp += item.count,
            _ => {}
        }
    }
    bag::add_gold(c, d, gold);
    crate::mail::add_money(w, c, d, money).await;
    bag::add_gift_token(c, d, gift_token);
    fight::add_gp_x2(w, c, d, gp, false).await;
    if flag {
        text += &bag::tr(w, "Game.Server.GameUtils.Title2", &[]);
    }
    out::send_message(c, MSG_GM_NOTICE, &text);
}

/// eMessageType.GM_NOTICE.
const MSG_GM_NOTICE: i32 = 0;
/// eMessageType.ChatNormal.
const MSG_CHAT_NORMAL: i32 = 2;

impl RoadPlayer {
    /// Decodes one player of SendAddRoom's list (the reads of Fighting's
    /// ServerClient.HandleGameRoomCreate).
    pub fn decode(spec: Spec, pkg: &mut Packet) -> anyhow::Result<RoadPlayer> {
        let c = PlayerInfo::default();
        c.id.set(pkg.read_int()?);
        *c.user_name.borrow_mut() = pkg.read_string()?;
        let is_viewer = pkg.read_bool()?;
        let zone_id = pkg.read_int()?;
        let zone_name = pkg.read_string()?;
        let current_enemy_id = pkg.read_int()?;
        *c.nick_name.borrow_mut() = pkg.read_string()?;
        c.sex.set(pkg.read_bool()?);
        c.hide.set(pkg.read_int()?);
        *c.style.borrow_mut() = pkg.read_string()?;
        *c.colors.borrow_mut() = pkg.read_string()?;
        *c.skin.borrow_mut() = pkg.read_string()?;
        c.offer.set(pkg.read_int()?);
        c.gp.set(pkg.read_int()?);
        c.grade.set(pkg.read_int()?);
        c.repute.set(pkg.read_int()?);
        c.consortia_id.set(pkg.read_int()?);
        *c.consortia_name.borrow_mut() = pkg.read_string()?;
        c.consortia_level.set(pkg.read_int()?);
        c.consortia_repute.set(pkg.read_int()?);
        c.is_show_consortia.set(pkg.read_bool()?);
        c.badge_id.set(pkg.read_int()?);
        *c.honor.borrow_mut() = pkg.read_string()?;
        c.achievement_point.set(pkg.read_int()?);
        let _weakless = pkg.read_string()?;
        let _money_plus = pkg.read_int()?;
        c.fight_power.set(pkg.read_int()?);
        c.nimbus.set(pkg.read_int()?);
        c.apprenticeship_state.set(pkg.read_int()?);
        c.master_id.set(pkg.read_int()?);
        *c.master_or_apprentices.borrow_mut() = pkg.read_string()?;
        c.win.set(pkg.read_int()?);
        c.total.set(pkg.read_int()?);
        c.attack.set(pkg.read_int()?);
        c.defence.set(pkg.read_int()?);
        c.agility.set(pkg.read_int()?);
        c.luck.set(pkg.read_int()?);
        c.hp.set(pkg.read_int()?);
        let base_attack = pkg.read_double()?;
        let base_defence = pkg.read_double()?;
        let _base_agility = pkg.read_double()?;
        let base_blood = pkg.read_double()?;
        let mut gear = Gear { template_id: pkg.read_int()?, weapon_strength_level: pkg.read_int()?, ..Default::default() };
        let gold = pkg.read_int()?;
        if gold != 0 {
            gear.gold_template_id = gold;
            gear.gold_begin_time = Some(pkg.read_datetime()?);
            gear.gold_valid_date = pkg.read_int()?;
        }
        let can_use_prop = pkg.read_bool()?;
        gear.second_weapon = pkg.read_int()?;
        gear.strength_level = pkg.read_int()?;
        gear.healstone = pkg.read_int()?;
        gear.healstone_count = pkg.read_int()?;
        let gp_add_plus = pkg.read_double()?;
        let offer_add_plus = pkg.read_double()?;
        let gp_apprentice_online = pkg.read_double()?;
        let gp_apprentice_team = pkg.read_double()?;
        let gp_spouse_team = pkg.read_double()?;
        let server_id = pkg.read_int()?;
        // BufferList.GetAllBuffer: the engine gets them through FightBuffs only
        for _ in 0..pkg.read_int()? {
            pkg.read_int()?;
            pkg.read_bool()?;
            pkg.read_datetime()?;
            pkg.read_int()?;
            pkg.read_int()?;
        }
        let mut equip_effect = Vec::new();
        for _ in 0..pkg.read_int()? {
            equip_effect.push(pkg.read_int()?);
        }
        let mut fight_buffs = Vec::new();
        for _ in 0..pkg.read_int()? {
            let b = BufferInfo::default();
            b.type_.set(pkg.read_int()?);
            b.value.set(pkg.read_int()?);
            fight_buffs.push(Rc::new(b));
        }
        c.type_vip.set(pkg.read_byte()?);
        c.vip_level.set(pkg.read_int()?);
        let _vip_expire = pkg.read_datetime()?;
        let match_info = UserMatchInfo::default();
        match_info.daily_league_first.set(pkg.read_bool()?);
        match_info.daily_league_last_score.set(pkg.read_int()?);
        let mut pet = None;
        if pkg.read_bool()? {
            let p = UsersPetInfo::default();
            p.place.set(pkg.read_int()?);
            p.template_id.set(pkg.read_int()?);
            p.id.set(pkg.read_int()?);
            *p.name.borrow_mut() = pkg.read_string()?;
            p.user_id.set(pkg.read_int()?);
            p.level.set(pkg.read_int()?);
            let _skill = pkg.read_string()?;
            *p.skill_equip.borrow_mut() = pkg.read_string()?;
            pet = Some(Rc::new(p));
        }
        let mut card_buff = Vec::new();
        for _ in 0..pkg.read_int()? {
            card_buff.push(pkg.read_int()?);
        }
        Ok(RoadPlayer {
            id: spec.id,
            team: spec.team,
            gp: spec.gp,
            client: spec.client,
            world: spec.world,
            rt: spec.rt,
            character: Rc::new(c),
            main_weapon: gear.main_weapon(),
            second_weapon: gear.second_weapon(),
            healstone: gear.healstone(),
            pet,
            match_info: Rc::new(match_info),
            equip_effect,
            fight_buffs,
            card_buff,
            zone_id,
            zone_name,
            base_attack,
            base_defence,
            base_blood,
            is_viewer: Cell::new(is_viewer),
            can_use_prop: Cell::new(can_use_prop),
            can_x2_exp: Cell::new(false),
            can_x3_exp: Cell::new(false),
            game_player_id: Cell::new(0),
            game_id: Cell::new(0),
            server_id: Cell::new(server_id),
            current_enemy_id: Cell::new(current_enemy_id),
            gp_add_plus: Cell::new(gp_add_plus),
            offer_add_plus: Cell::new(offer_add_plus),
            gp_apprentice_online: Cell::new(gp_apprentice_online),
            gp_apprentice_team: Cell::new(gp_apprentice_team),
            gp_spouse_team: Cell::new(gp_spouse_team),
            is_account_limit: Cell::new(false),
            process_labyrinth_award: RefCell::new(String::new()),
        })
    }

    pub fn id(&self) -> i32 {
        self.id
    }

    /// CurrentRoomTeam (1 = red).
    pub fn team(&self) -> i32 {
        self.team
    }

    fn not_ported(&self, what: &str) {
        tracing::warn!("Road game: {what} is not ported (player {})", self.id);
    }
}

/// The engine's item as Road's (the fields Fighting's HandlePlayerAddTemplate reads).
fn road_item(world: &World, i: &EItem) -> Option<crate::item::ItemInfo> {
    let t = world.template(i.template_id.get())?;
    let count = i.count.get();
    let mut item = crate::item::ItemInfo::create_from_template(t, count, 118);
    item.count = count;
    item.valid_date = i.valid_date.get();
    item.is_binds = i.is_binds.get();
    // IsUsed: the engine's items are never used (false, as created)
    item.strengthen_level = i.strengthen_level.get();
    item.attack_compose = i.attack_compose.get();
    item.defend_compose = i.defend_compose.get();
    item.agility_compose = i.agility_compose.get();
    item.luck_compose = i.luck_compose.get();
    Some(item)
}

fn game_view_name(v: EGameView) -> &'static str {
    match v.0 {
        0 => "BatleTypeGet",
        1 => "dungeonTypeGet",
        2 => "RouletteTypeGet",
        3 => "CaddyTypeGet",
        4 => "beadTypeGet",
        5 => "GiftTypeGet",
        11 => "BlessTypeGet",
        14 => "celebrationTypeGet",
        _ => "OtherTypeGet",
    }
}

impl GamePlayer for RoadPlayer {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn is_viewer(&self) -> bool {
        self.is_viewer.get()
    }
    fn set_is_viewer(&self, value: bool) {
        self.is_viewer.set(value)
    }
    fn all_world_dame_boss(&self) -> i64 {
        0
    }
    fn can_use_prop(&self) -> bool {
        self.can_use_prop.get()
    }
    fn set_can_use_prop(&self, value: bool) {
        self.can_use_prop.set(value)
    }
    fn can_x2_exp(&self) -> bool {
        self.can_x2_exp.get()
    }
    fn set_can_x2_exp(&self, value: bool) {
        self.can_x2_exp.set(value)
    }
    fn can_x3_exp(&self) -> bool {
        self.can_x3_exp.get()
    }
    fn set_can_x3_exp(&self, value: bool) {
        self.can_x3_exp.set(value)
    }
    fn equip_effect(&self) -> Vec<i32> {
        self.equip_effect.clone()
    }
    fn fight_buffs(&self) -> Vec<Rc<BufferInfo>> {
        self.fight_buffs.clone()
    }
    fn card_buff(&self) -> Vec<i32> {
        self.card_buff.clone()
    }
    fn game_player_id(&self) -> i32 {
        self.game_player_id.get()
    }
    /// GamePlayer.GamePlayerId (a plain property): the room reads it for GAME_CMD's Parameter1.
    fn set_game_player_id(&self, value: i32) {
        self.game_player_id.set(value);
        crate::rooms::post(crate::rooms::Msg::SetGamePlayerId(self.id, value));
    }
    fn healstone(&self) -> Option<Rc<EItem>> {
        self.healstone.clone()
    }
    fn main_weapon(&self) -> Option<Rc<EItem>> {
        self.main_weapon.clone()
    }
    fn match_info(&self) -> Option<Rc<UserMatchInfo>> {
        Some(self.match_info.clone())
    }
    fn pet(&self) -> Option<Rc<UsersPetInfo>> {
        self.pet.clone()
    }
    fn player_character(&self) -> Rc<PlayerInfo> {
        self.character.clone()
    }
    /// GamePlayer.ProcessLabyrinthAward (a plain property, set by LoadLabyrinth / InitProcessAward /
    /// UpdateLabyrinth): read live from the player's labyrinth state.
    fn process_labyrinth_award(&self) -> String {
        with_data!(self, |_w, _c, d| d.laby.process_award.clone()).unwrap_or_else(|| self.process_labyrinth_award.borrow().clone())
    }
    fn set_process_labyrinth_award(&self, value: &str) {
        *self.process_labyrinth_award.borrow_mut() = value.to_string();
        let v = value.to_string();
        with_data!(self, |_w, _c, d| d.laby.process_award = v);
    }
    fn second_weapon(&self) -> Option<Rc<EItem>> {
        self.second_weapon.clone()
    }
    fn server_id(&self) -> i32 {
        self.server_id.get()
    }
    fn set_server_id(&self, value: i32) {
        self.server_id.set(value)
    }
    fn worldboss_bood(&self) -> i64 {
        0
    }
    fn zone_id(&self) -> i32 {
        self.zone_id
    }
    fn zone_name(&self) -> String {
        self.zone_name.clone()
    }
    fn gp_add_plus(&self) -> f64 {
        self.gp_add_plus.get()
    }
    fn set_gp_add_plus(&self, value: f64) {
        self.gp_add_plus.set(value)
    }
    fn offer_add_plus(&self) -> f64 {
        self.offer_add_plus.get()
    }
    fn set_offer_add_plus(&self, value: f64) {
        self.offer_add_plus.set(value)
    }
    fn gp_apprentice_online(&self) -> f64 {
        self.gp_apprentice_online.get()
    }
    fn set_gp_apprentice_online(&self, value: f64) {
        self.gp_apprentice_online.set(value)
    }
    fn gp_apprentice_team(&self) -> f64 {
        self.gp_apprentice_team.get()
    }
    fn set_gp_apprentice_team(&self, value: f64) {
        self.gp_apprentice_team.set(value)
    }
    fn gp_spouse_team(&self) -> f64 {
        self.gp_spouse_team.get()
    }
    fn set_gp_spouse_team(&self, value: f64) {
        self.gp_spouse_team.set(value)
    }
    fn is_account_limit(&self) -> bool {
        self.is_account_limit.get()
    }
    fn set_is_account_limit(&self, value: bool) {
        self.is_account_limit.set(value)
    }
    fn current_enemy_id(&self) -> i32 {
        self.current_enemy_id.get()
    }
    fn set_current_enemy_id(&self, value: i32) {
        self.current_enemy_id.set(value)
    }
    fn game_id(&self) -> i32 {
        self.game_id.get()
    }
    fn set_game_id(&self, value: i32) {
        self.game_id.set(value)
    }
    /// GamePlayer.AddGold.
    fn add_gold(&self, value: i32) -> i32 {
        with_data!(self, |_w, c, d| bag::add_gold(&c, d, value)).unwrap_or(0)
    }
    /// GamePlayer.AddGP.
    fn add_gp(&self, gp: i32) -> i32 {
        with_data!(self, |w, c, d| fight::add_gp(&w, &c, d, gp).await).unwrap_or(0)
    }
    /// GamePlayer.AddGiftToken.
    fn add_gift_token(&self, value: i32) -> i32 {
        with_data!(self, |_w, c, d| bag::add_gift_token(&c, d, value)).unwrap_or(0)
    }
    /// GamePlayer.AddMoney.
    fn add_money(&self, value: i32) -> i32 {
        with_data!(self, |w, c, d| crate::mail::add_money(&w, &c, d, value).await).unwrap_or(0)
    }
    /// GamePlayer.AddMoney(value, igroneAll): the same body for these callers.
    fn add_money_igrone_all(&self, value: i32, _igrone_all: bool) -> i32 {
        self.add_money(value)
    }
    /// GamePlayer.AddOffer(value) = AddOffer(value, IsRate: true).
    fn add_offer(&self, value: i32) -> i32 {
        with_data!(self, |_w, c, d| fight::add_offer(&c, d, value, true)).unwrap_or(0)
    }
    /// GamePlayer.AddRichesOffer.
    fn add_riches_offer(&self, value: i32) -> i32 {
        if value <= 0 {
            return 0;
        }
        with_data!(self, |_w, c, d| {
            d.row.set("RichesOffer", d.row.i32("RichesOffer").wrapping_add(value));
            props::on_properties_changed(&c, d);
        });
        value
    }
    /// GamePlayer.AddRobRiches.
    fn add_rob_riches(&self, value: i32) -> i32 {
        if value <= 0 {
            return 0;
        }
        with_data!(self, |_w, c, d| {
            d.row.set("RichesRob", d.row.i32("RichesRob").wrapping_add(value));
            crate::achievement::fire_local(&c, d, crate::quest::Ev::AddItem { kind: "RichesRob", value });
            props::on_properties_changed(&c, d);
        });
        value
    }
    /// GamePlayer.AddTemplate(cloneItem, bagType, count, gameView).
    fn add_template(&self, clone_item: &Rc<EItem>, bag_type: EBageType, count: i32, game_view: EGameView) -> bool {
        let Some(mut item) = road_item(&self.world, clone_item) else { return false };
        item.count = count;
        let view = game_view_name(game_view);
        with_data!(self, |w, c, d| fight::add_template_view(&w, &c, d, item, bag_type.0, view).await).unwrap_or(false)
    }
    /// GamePlayer.ClearFightBag.
    fn clear_fight_bag(&self) -> bool {
        with_data!(self, |w, c, d| {
            let bt = d.fight.bag_type;
            d.fight.clear_bag();
            bag::commit_bag(&w, &c, d, bt).await;
        });
        true
    }
    fn clear_fight_buff_one_match(&self) {
        with_data!(self, |_w, _c, d| crate::buffer::clear_fight_buff_one_match(d));
    }
    /// GamePlayer.ClearTempBag.
    fn clear_temp_bag(&self) -> bool {
        with_data!(self, |w, c, d| {
            let bt = d.temp.bag_type;
            d.temp.clear_bag();
            bag::commit_bag(&w, &c, d, bt).await;
        });
        true
    }
    /// GamePlayer.ConsortiaFight -> ConsortiaMgr.ConsortiaFight.
    fn consortia_fight(&self, _consortia_win: i32, _consortia_lose: i32, _players: &NetDict<i32, Rc<Player>>, _room_type: ERoomType, _game_class: EGameType, _total_kill_health: i32, _count: i32) -> i32 {
        self.not_ported("ConsortiaFight");
        0
    }
    /// GamePlayer.Disconnect.
    fn disconnect(&self) {
        self.client.disconnect();
    }
    /// GamePlayer.UpdateRestCount: BattleData.Update.
    fn update_rest_count(&self) {
        let id = self.id;
        with_data!(self, |_w, c, d| {
            d.match_info.rest_count -= 1;
            d.match_info.dirty = true;
            out::send_league_notice(&c, id, d.match_info.rest_count, 30, 3);
        });
    }
    fn get_base_attack(&self) -> f64 {
        self.base_attack
    }
    fn get_base_blood(&self) -> f64 {
        self.base_blood
    }
    fn get_base_defence(&self) -> f64 {
        self.base_defence
    }
    /// GamePlayer.LogAddMoney: an empty body in C#.
    fn log_add_money(&self, _master_type: AddMoneyType, _son_type: AddMoneyType, _user_id: i32, _moneys: i32, _spare_money: i32) {}
    /// GamePlayer.OnGameOver.
    fn on_game_over(&self, game: &Rc<BaseGame>, is_win: bool, gain_gp: i32, is_span_area: bool, is_couple: bool, blood: i32, player_count: i32) {
        let (room_type, game_type) = (game.room_type().0, game.game_type().0);
        with_data!(self, |w, c, d| fight::on_game_over(&w, &c, d, room_type, game_type, is_win, gain_gp, is_span_area, is_couple, blood, player_count));
    }
    /// GamePlayer.OnKillingBoss (GamePlayer.cs:3587): raises `AfterKillingBoss`, which nothing in
    /// Game.Server subscribes to.
    fn on_killing_boss(&self, _game: &Rc<BaseGame>, _npc: &'static NpcInfo, _damage: i32) {}
    /// GamePlayer.OnKillingLiving.
    fn on_killing_living(&self, game: &Rc<BaseGame>, type_: i32, id: i32, is_living: bool, _demage: i32) {
        let (room_type, game_type) = (game.room_type().0, game.game_type().0);
        with_data!(self, |w, c, d| {
            let guild_counts = crate::quest::guild_war_counts(&w, room_type, game_type);
            crate::quest::fire(&w, &c, d, crate::quest::Ev::KillingLiving { room_type, game_type, guild_counts, type_, id, living: is_living });
        });
    }
    /// GamePlayer.OnMissionOver (GamePlayer.cs:3628): MissionOver (quests GameCopyOver /
    /// GameCopyPass, achievements), MissionTurnOver on a win (GameMissionOverCondition,
    /// StartMissionCondition), MissionFullOver (ConsortiaTask MissionCompleteCondition: its
    /// subscriptions come from ConsortiaTaskMgr.AddPlayer, not ported, so nothing listens).
    fn on_mission_over(&self, game: &Rc<BaseGame>, is_win: bool, mission_id: i32, turn_num: i32) {
        let (room_type, game_type) = (game.room_type().0, game.game_type().0);
        with_data!(self, |w, c, d| {
            crate::quest::fire(&w, &c, d, crate::quest::Ev::MissionOver { game_type, mission: mission_id, win: is_win });
            if is_win {
                crate::quest::fire(&w, &c, d, crate::quest::Ev::MissionTurnOver { room_type, mission: mission_id, turn: turn_num });
            }
        });
    }
    /// GamePlayer.RemoveGold.
    fn remove_gold(&self, value: i32) -> i32 {
        with_data!(self, |_w, c, d| bag::remove_gold(&c, d, value)).unwrap_or(0)
    }
    /// GamePlayer.RemoveGP.
    fn remove_gp(&self, gp: i32) -> i32 {
        with_data!(self, |w, c, d| fight::remove_gp(&w, &c, d, gp).await);
        if gp > 0 {
            gp
        } else {
            0
        }
    }
    fn remove_gift_token(&self, value: i32) -> i32 {
        with_data!(self, |_w, c, d| bag::remove_gift_token(&c, d, value)).unwrap_or(0)
    }
    /// GamePlayer.RemoveHealstone.
    fn remove_healstone(&self) -> bool {
        with_data!(self, |w, c, d| {
            match d.equip.get(18) {
                Some(i) if i.count > 0 => {
                    d.equip.remove_count_from_stack(18, 1);
                    bag::commit_bag(&w, &c, d, 0).await;
                    true
                }
                _ => false,
            }
        })
        .unwrap_or(false)
    }
    fn remove_medal(&self, _value: i32) -> i32 {
        self.not_ported("RemoveMedal");
        0
    }
    /// GamePlayer.RemoveMoney.
    fn remove_money(&self, value: i32) -> i32 {
        with_data!(self, |w, c, d| crate::shop::remove_money(&w, &c, d, value).await).unwrap_or(0)
    }
    /// GamePlayer.RemoveOffer.
    fn remove_offer(&self, value: i32) -> i32 {
        with_data!(self, |_w, c, d| fight::remove_offer(&c, d, value)).unwrap_or(0)
    }
    fn send_consortia_fight(&self, _consortia_id: i32, _riches: i32, _msg: &str) {
        self.not_ported("SendConsortiaFight");
    }
    /// GamePlayer.SetPvePermission(copyId, hardLevel).
    fn set_pve_permission(&self, copy_id: i32, hard_level: EHardLevel) -> bool {
        let r = with_data!(self, |_w, c, d| set_pve_permission(&c, d, copy_id, hard_level.0)).unwrap_or(Ok(false));
        r.unwrap_or_else(|e| panic!("{e}"))
    }
    /// GamePlayer.IsPvePermission(copyId, hardLevel).
    fn is_pve_permission(&self, copy_id: i32, hard_level: EHardLevel) -> bool {
        let r = with_data!(self, |_w, _c, d| is_pve_permission(d, copy_id, hard_level.0)).unwrap_or(Ok(true));
        r.unwrap_or_else(|e| panic!("{e}"))
    }
    /// GamePlayer.SendHideMessage.
    fn send_hide_message(&self, msg: &str) {
        out::send_message(&self.client, 3, msg);
    }
    /// GamePlayer.SendInsufficientMoney.
    fn send_insufficient_money(&self, type_: i32) {
        crate::actives::send_insufficient_money(&self.client, self.id, type_ as u8);
    }
    /// GamePlayer.SendMessage(msg).
    fn send_message(&self, msg: &str) {
        out::send_message(&self.client, 0, msg);
    }
    /// GamePlayer.SendTCP.
    fn send_tcp(&self, pkg: &mut Packet) {
        self.client.send(pkg);
    }
    /// GamePlayer.UpdateBarrier: CurrentRoom.Pic / barrierNum / currentFloor (the room task's).
    fn update_barrier(&self, barrier: i32, pic: &str) {
        crate::rooms::post(crate::rooms::Msg::UpdateBarrier(self.id, barrier, pic.to_string()));
    }
    fn update_pve_result(&self, _type_: &str, _value: i32, _is_win: bool) {
        self.not_ported("UpdatePveResult (PvE)");
    }
    /// GamePlayer.UsePropItem.
    fn use_prop_item(&self, _game: &Rc<BaseGame>, bag: i32, place: i32, template_id: i32, is_living: bool) -> bool {
        with_data!(self, |w, c, d| fight::use_prop_item(&w, &c, d, bag, place, template_id, is_living).await).unwrap_or(false)
    }
    /// GamePlayer.SetFightLabPermission(copyId, hardLevel, missionId) (GamePlayer.cs:3115). The
    /// C# exceptions (a hard level or copy id out of the permission tables) are panics, caught by
    /// the game loop like C#'s.
    fn set_fight_lab_permission(&self, copy_id: i32, hard_level: EHardLevel, mission_id: i32) -> bool {
        let copy_id = match copy_id {
            1000 => 5,
            1001 => 6,
            1002 => 7,
            1003 => 8,
            1004 => 9,
            n => n,
        };
        let hard = hard_level.0;
        let r: Result<bool, String> = (|| {
            let mut perm = with_data!(self, |_w, _c, d| fight_lab_permissions(d)).unwrap_or_default();
            if perm.is_empty() {
                return Ok(true);
            }
            if copy_id > perm.len() as i32 || copy_id <= 0 {
                return Ok(true);
            }
            let num = (copy_id - 5) * 2;
            if at(&perm, num, "m_fightlabpermissions")? != at(&FIGHTLAB_PERMISSION_CHARS, hard + 1, "fightlabpermissionChars")? {
                return Ok(true);
            }
            let (a, b) = (perm[num as usize], at(&perm, num + 1, "m_fightlabpermissions")?);
            if b <= '2' && a as i32 - b as i32 == 1 {
                perm[num as usize + 1] = a;
                // DropInventory.FightLabUserDrop(missionId, ref info): the engine's drop tables
                let mut info: Vec<Rc<EItem>> = Vec::new();
                if DropInventory::fight_lab_user_drop(mission_id, &mut info) && !info.is_empty() {
                    let items: Vec<Option<crate::item::ItemInfo>> = info.iter().map(|i| road_item(&self.world, i)).collect();
                    with_data!(self, |w, c, d| fight_lab_rewards(&w, &c, d, items).await);
                }
            }
            if copy_id == 5 && hard == EHardLevel::Normal.0 {
                for i in [2, 4, 6] {
                    if perm[i] == '0' {
                        perm[i] = '1';
                    }
                }
            }
            if (copy_id == 7 || copy_id == 8) && hard == EHardLevel::Hard.0 && perm[8] == '0' {
                perm[8] = '1';
            }
            if hard < EHardLevel::Hard.0 && perm[num as usize] < at(&FIGHTLAB_PERMISSION_CHARS, hard + 2, "fightlabpermissionChars")? {
                perm[num as usize] = FIGHTLAB_PERMISSION_CHARS[(hard + 2) as usize];
            }
            let v: String = perm.iter().collect();
            with_data!(self, |_w, c, d| {
                d.row.set("FightLabPermission", v);
                props::on_properties_changed(&c, d);
            });
            Ok(true)
        })();
        r.unwrap_or_else(|e| panic!("{e}"))
    }
    /// GamePlayer.IsFightLabPermission(copyId, hardLevel).
    fn is_fight_lab_permission(&self, copy_id: i32, hard_level: EHardLevel) -> bool {
        let r = with_data!(self, |_w, _c, d| is_fight_lab_permission(d, copy_id, hard_level.0)).unwrap_or(Ok(true));
        r.unwrap_or_else(|e| panic!("{e}"))
    }
    /// GamePlayer.PVERewardNotice: WorldMgr.SendSysNotice(ChatNormal, msg, itemID, templateID, null)
    /// to every player here and to the Center.
    fn pve_reward_notice(&self, msg: &str, item_id: i32, template_id: i32) {
        out::send_sys_notice(&self.world, MSG_CHAT_NORMAL, msg, item_id, template_id, None);
    }
    /// GamePlayer.AddLog.
    fn add_log(&self, type_: &str, content: &str) {
        let (t, ct) = (type_.to_string(), content.to_string());
        with_data!(self, |w, _c, d| crate::shop::add_log(&w, d, &t, &ct).await);
    }
    fn use_pay_buff(&self, _type_: BuffType) -> bool {
        self.not_ported("UsePayBuff");
        false
    }
    /// GamePlayer.UpdateLabyrinth(floor, missionId, bigAward).
    fn update_labyrinth(&self, current_floor: i32, m_mission_info_id: i32, big_award: bool) {
        let r = with_data!(self, |w, c, d| crate::labyrinth::update_labyrinth(&w, &c, d, current_floor, m_mission_info_id, big_award).await);
        if let Some(Err(e)) = r {
            panic!("{e}");
        }
    }
    /// GamePlayer.OutLabyrinth(isWin).
    fn out_labyrinth(&self, is_win: bool) {
        with_data!(self, |w, c, d| crate::labyrinth::out_labyrinth(&w, &c, d, is_win));
    }
    fn add_elite_score(&self, value: i32) -> i32 {
        self.not_ported("AddEliteScore");
        value
    }
    fn remove_elite_score(&self, value: i32) -> i32 {
        self.not_ported("RemoveEliteScore");
        value
    }
    fn send_win_elite_champion(&self) {
        self.not_ported("SendWinEliteChampion");
    }
    /// GamePlayer.ResetRoom: a Dungeon CurrentRoom goes back to map 10000 (the room task's).
    fn reset_room(&self, _is_win: bool, _parram: &str) {
        crate::rooms::post(crate::rooms::Msg::ResetRoom(self.id));
    }
    fn update_public_player(&self, _temp_style: &str) {
        self.not_ported("UpdatePublicPlayer (temp style)");
    }
    fn add_damage_scores(&self, value: i32) -> i32 {
        self.not_ported("AddDamageScores");
        value
    }
    /// GamePlayer.AddHonor: PlayerCharacter.myHonor.
    fn add_honor(&self, value: i32) -> i32 {
        if value > 0 {
            with_data!(self, |_w, c, d| {
                d.row.set("myHonor", d.row.i32("myHonor").wrapping_add(value));
                props::on_properties_changed(&c, d);
            });
            value
        } else {
            0
        }
    }
    /// GamePlayer.AddPrestige.
    fn add_prestige(&self, is_win: bool, _room_type: ERoomType) {
        with_data!(self, |_w, c, d| {
            if d.row.i32("Grade") >= 20 {
                tracing::warn!("AddPrestige({is_win}): the league data is not ported");
                props::on_properties_changed(&c, d);
            } else {
                out::send_message(&c, 0, "Cấp nhỏ hơn 20 không thể nhận lệnh bài!");
            }
        });
    }
}
