//! C#: Game.Logic/AddMoneyType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: AddMoneyType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct AddMoneyType(pub i32);

impl AddMoneyType {
    pub const Auction: Self = Self(1);
    pub const Auction_Update: Self = Self(101);
    pub const Award: Self = Self(8);
    pub const Award_Answer: Self = Self(804);
    pub const Award_BossDrop: Self = Self(805);
    pub const Award_Daily: Self = Self(801);
    pub const Award_Drop: Self = Self(803);
    pub const Award_Quest: Self = Self(802);
    pub const Award_TakeCard: Self = Self(806);
    pub const Box: Self = Self(9);
    pub const Box_Open: Self = Self(901);
    pub const Consortia: Self = Self(5);
    pub const Consortia_Rich: Self = Self(412);
    pub const Charge: Self = Self(7);
    pub const Charge_RMB: Self = Self(701);
    pub const Game: Self = Self(10);
    pub const Game_Boos: Self = Self(1001);
    pub const Game_Other: Self = Self(1004);
    pub const Game_PaymentTakeCard: Self = Self(1002);
    pub const Game_Shoot: Self = Self(1005);
    pub const Game_TryAgain: Self = Self(1003);
    pub const Item: Self = Self(6);
    pub const Item_Color: Self = Self(602);
    pub const Item_Move: Self = Self(601);
    pub const Mail: Self = Self(2);
    pub const Mail_Money: Self = Self(201);
    pub const Mail_Pay: Self = Self(202);
    pub const Mail_Send: Self = Self(203);
    pub const Marry: Self = Self(4);
    pub const Marry_Flower: Self = Self(408);
    pub const Marry_Follow: Self = Self(404);
    pub const Marry_Gift: Self = Self(403);
    pub const Marry_Hymeneal: Self = Self(410);
    pub const Marry_Room: Self = Self(406);
    pub const Marry_RoomAdd: Self = Self(407);
    pub const Marry_Spark: Self = Self(401);
    pub const Marry_Stage: Self = Self(402);
    pub const Marry_Unmarry: Self = Self(405);
    pub const Shop: Self = Self(3);
    pub const Shop_Buy: Self = Self(301);
    pub const Shop_Card: Self = Self(303);
    pub const Shop_Continue: Self = Self(302);
    pub const Shop_Present: Self = Self(304);
    pub const LuckyStar: Self = Self(14);
    pub const LuckyStar_Add: Self = Self(1014);
}
