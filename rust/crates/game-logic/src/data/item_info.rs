//! C#: SqlDataProvider/Data/ItemInfo.cs (only the members the battle code uses).
//! Owned by a game object, mutated during the fight: `Rc<T>` with `Cell`/`RefCell` fields.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/ItemInfo.cs:6
#[derive(Debug, Default)]
pub struct ItemInfo {
    /// C#: 187 Count
    pub count: Cell<i32>,
    /// C#: 374 Blood
    pub blood: Cell<i32>,
    /// C#: 413 IsBinds
    pub is_binds: Cell<bool>,
    /// C#: 454 IsLogs
    pub is_logs: Cell<bool>,
    /// C#: 466 IsTips
    pub is_tips: Cell<bool>,
    /// C#: ItemID (0 for an item not saved yet, e.g. every drop item)
    pub item_id: Cell<i32>,
    /// C#: 545 Place
    pub place: Cell<i32>,
    /// C#: 597 Skin
    pub skin: RefCell<String>,
    /// C#: 610 StrengthenLevel
    pub strengthen_level: Cell<i32>,
    /// C#: 649 Template
    pub template: Cell<Option<&'static ItemTemplateInfo>>,
    /// C#: 668 UserID
    pub user_id: Cell<i32>,
    /// C#: 681 ValidDate (raw field; the C# setter clamps, see `set_valid_date`)
    pub valid_date: Cell<i32>,
    // Backing fields read by the ported members (added in phase 3; whoever builds an ItemInfo fills them).
    /// C#: ItemInfo.cs:8 _agilityCompose
    pub agility_compose: Cell<i32>,
    /// C#: ItemInfo.cs:9 _attackCompose
    pub attack_compose: Cell<i32>,
    /// C#: ItemInfo.cs:14 _defendCompose
    pub defend_compose: Cell<i32>,
    /// C#: ItemInfo.cs:36 _luckCompose
    pub luck_compose: Cell<i32>,
    /// C#: ItemInfo.cs:16 _goldEquip (the `GoldEquip` getter falls back to `Template` when null)
    pub gold_equip: Cell<Option<&'static ItemTemplateInfo>>,
    /// C#: ItemInfo.cs:45 _templateId (raw field; the gold-aware `TemplateID` getter is `template_id()`)
    pub template_id: Cell<i32>,
    /// C#: ItemInfo.cs:15 _goldBeginTime
    pub gold_begin_time: Cell<NaiveDateTime>,
    /// C#: ItemInfo.cs:17 _goldValidDate
    pub gold_valid_date: Cell<i32>,
}

impl ItemInfo {
    /// `_template`: C# dereferences it without a null check (NullReferenceException).
    fn tmpl(&self) -> &'static ItemTemplateInfo {
        self.template.get().expect("null: ItemInfo._template")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:681 property `ValidDate` (set)
    pub fn set_valid_date(&self, value: i32) {
        self.valid_date.set(if value > 999 { 365 } else { value });
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:96 property `Agility`
    pub fn agility(&self) -> i32 {
        let mut agility = self.tmpl().agility;
        if self.is_gold() && self.gold_equip().is_some() {
            agility = self.gold_equip().unwrap().agility;
        }
        self.agility_compose.get() + agility
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:122 property `Attack`
    pub fn attack(&self) -> i32 {
        let mut attack = self.tmpl().attack;
        if self.is_gold() && self.gold_equip().is_some() {
            attack = self.gold_equip().unwrap().attack;
        }
        self.attack_compose.get() + attack
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:200 property `Defence`
    pub fn defence(&self) -> i32 {
        let mut defence = self.tmpl().defence;
        if self.is_gold() && self.gold_equip().is_some() {
            defence = self.gold_equip().unwrap().defence;
        }
        self.defend_compose.get() + defence
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:241 property `GoldEquip`
    pub fn gold_equip(&self) -> Option<&'static ItemTemplateInfo> {
        match self.gold_equip.get() {
            None => self.template.get(),
            Some(g) => Some(g),
        }
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:507 property `Luck`
    pub fn luck(&self) -> i32 {
        let mut luck = self.tmpl().luck;
        if self.is_gold() && self.gold_equip().is_some() {
            luck = self.gold_equip().unwrap().luck;
        }
        self.luck_compose.get() + luck
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:533 property `Pic`
    pub fn pic(&self) -> String {
        if self.is_gold() && self.gold_equip().is_some() {
            return self.gold_equip().unwrap().pic.clone();
        }
        self.tmpl().pic.clone()
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:558 property `RefineryLevel`
    pub fn refinery_level(&self) -> i32 {
        if self.is_gold() && self.gold_equip().is_some() {
            return self.gold_equip().unwrap().refinery_level;
        }
        self.tmpl().refinery_level
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:651 property `TemplateID`
    pub fn template_id(&self) -> i32 {
        if self.is_gold() && self.gold_equip().is_some() {
            return self.gold_equip().unwrap().template_id;
        }
        self.template_id.get()
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:731 property `isGold`
    pub fn is_gold(&self) -> bool {
        self.is_valid_gold_item()
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:1373 property `Name`
    pub fn name(&self) -> String {
        let t = self.tmpl();
        if t.category_id == 11 && t.property1 == 31 {
            t.data.clone()
        } else {
            t.name.clone()
        }
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:767
    pub fn clone_item(&self) -> Rc<ItemInfo> {
        // C# also copies ItemID (= 0), IsJudge, IsExist, IsUsed, Color, BeginDate, BagType, Holes,
        // RemoveDate/Type, _isGold, latentEnergy* and sets _isDirty: those fields are not ported.
        // C# does not copy Place, IsLogs, IsTips, Blood (they stay default), nor here.
        Rc::new(ItemInfo {
            template: Cell::new(self.template.get()),
            user_id: Cell::new(self.user_id.get()),
            valid_date: Cell::new(self.valid_date.get()),
            template_id: Cell::new(self.template_id.get()),
            gold_equip: Cell::new(self.gold_equip.get()),
            strengthen_level: Cell::new(self.strengthen_level.get()),
            luck_compose: Cell::new(self.luck_compose.get()),
            is_binds: Cell::new(self.is_binds.get()),
            defend_compose: Cell::new(self.defend_compose.get()),
            count: Cell::new(self.count.get()),
            skin: RefCell::new(self.skin.borrow().clone()),
            attack_compose: Cell::new(self.attack_compose.get()),
            agility_compose: Cell::new(self.agility_compose.get()),
            gold_begin_time: Cell::new(self.gold_begin_time.get()),
            gold_valid_date: Cell::new(self.gold_valid_date.get()),
            ..Default::default()
        })
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:863
    pub fn copy(&self, item: &Rc<ItemInfo>) {
        // C# also copies ItemID (= 0), IsJudge, IsExist, IsUsed, Color, BeginDate, BagType, IsDirty,
        // RemoveDate/Type, Holes: not ported. The getters it reads are still evaluated in C# order.
        self.user_id.set(item.user_id.get());
        self.valid_date.set(item.valid_date.get());
        self.template_id.set(item.template_id());
        self.strengthen_level.set(item.strengthen_level.get());
        self.luck_compose.set(item.luck_compose.get());
        self.is_binds.set(item.is_binds.get());
        self.defend_compose.set(item.defend_compose.get());
        self.count.set(item.count.get());
        *self.skin.borrow_mut() = item.skin.borrow().clone();
        self.attack_compose.set(item.attack_compose.get());
        self.agility_compose.set(item.agility_compose.get());
        let _is_gold = item.is_gold(); // C#: _isGold = item.IsGold (field not ported)
        self.gold_begin_time.set(item.gold_begin_time.get());
        self.gold_valid_date.set(item.gold_valid_date.get());
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:901 (static)
    pub fn create_from_template(goods: &'static ItemTemplateInfo, count: i32, type_: i32) -> Option<Rc<ItemInfo>> {
        // `if (goods == null) return null;`: `goods` is a reference here, callers check None first.
        let item = ItemInfo { template: Cell::new(Some(goods)), ..Default::default() };
        // Object initializer, in C# order. Not ported: BeginDate (= Det.Now), Color, IsUsed, IsDirty,
        // IsExist, IsJudge, _removeDate (= Det.Now), _removeType (= type), Holes, latentEnergy*.
        item.agility_compose.set(0);
        item.attack_compose.set(0);
        *item.skin.borrow_mut() = String::new();
        item.defend_compose.set(0);
        item.luck_compose.set(0);
        item.strengthen_level.set(0);
        item.template_id.set(goods.template_id);
        item.set_valid_date(0);
        item.count.set(count);
        item.is_binds.set(goods.bind_type == 1);
        let _remove_type = type_;
        item.gold_valid_date.set(0);
        item.gold_begin_time.set(clock::now());
        item.blood.set(0);
        Some(Rc::new(item))
    }
    // C#: SqlDataProvider/Data/ItemInfo.cs:956 FindSpecialItemInfo(ItemInfo, SpecialItemDataInfo): not used by the battle code.
    /// C#: SqlDataProvider/Data/ItemInfo.cs:979 (static)
    pub fn find_special_item_info(info: &Rc<ItemInfo>, gold: &mut i32, money: &mut i32, gift_token: &mut i32) -> Option<Rc<ItemInfo>> {
        let mut gp = 0;
        ItemInfo::find_special_item_info_gp(info, gold, money, gift_token, &mut gp)
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:985 (static)
    pub fn find_special_item_info_gp(info: &Rc<ItemInfo>, gold: &mut i32, money: &mut i32, gift_token: &mut i32, gp: &mut i32) -> Option<Rc<ItemInfo>> {
        match info.template_id() {
            -300 => {
                *gift_token += info.count.get();
                None
            }
            -200 => {
                *money += info.count.get();
                None
            }
            -100 => {
                *gold += info.count.get();
                None
            }
            11107 => {
                *gp += info.count.get();
                None
            }
            _ => Some(info.clone()),
        }
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:1181
    pub fn is_valid_gold_item(&self) -> bool {
        if self.gold_valid_date.get() > 0 {
            let end = self.gold_begin_time.get() + chrono::Duration::days(self.gold_valid_date.get() as i64);
            return end > clock::now();
        }
        false
    }
}
// The *Compose / goldBeginTime / goldValidDate properties are only their backing fields above.
// Not used by the battle code, not ported: BagType, BeginDate, Color, GetBagType, Hole1, Hole2, Hole3, Hole4, Hole5, Hole5Exp, Hole5Level, Hole6, Hole6Exp, Hole6Level, IsExist, IsGold, IsJudge, IsUsed, ItemID, RemoveDate, RemoveType, StrengthenExp, StrengthenTimes, latentEnergyCurStr, latentEnergyNewStr, latentEnergyEndTime
