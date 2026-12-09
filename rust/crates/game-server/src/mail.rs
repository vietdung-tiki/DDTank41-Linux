//! SqlDataProvider MailInfo and PlayerBussiness.SendMail (SP_Mail_Send), plus the mail
//! response the Center relays back (SendMailResponse 117).

use ddt_core::{DbName, P};

use crate::world::{now, World};

/// MailInfo (the members SendMail writes).
#[derive(Debug, Clone, Default)]
pub struct MailInfo {
    pub id: i32,
    pub sender_id: i32,
    pub sender: String,
    pub receiver_id: i32,
    pub receiver: String,
    pub title: String,
    pub content: String,
    pub annex: [String; 5],
    pub annex_name: [String; 5],
    pub gold: i32,
    pub money: i32,
    pub gift_token: i32,
    pub type_: i32,
    pub valid_date: i32,
    pub annex_remark: String,
}

/// PlayerBussiness.SendMail: SP_Mail_Send; the new ID comes back in `mail.id`.
pub async fn send_mail(world: &World, mail: &mut MailInfo) -> bool {
    let s = |v: &String| -> P { P::Str(v.clone()) };
    let params: Vec<(&str, P)> = vec![
        ("@ID", mail.id.into()),
        ("@Annex1", s(&mail.annex[0])),
        ("@Annex2", s(&mail.annex[1])),
        ("@Content", s(&mail.content)),
        ("@Gold", mail.gold.into()),
        ("@IsExist", true.into()),
        ("@Money", mail.money.into()),
        ("@Receiver", s(&mail.receiver)),
        ("@ReceiverID", mail.receiver_id.into()),
        ("@Sender", s(&mail.sender)),
        ("@SenderID", mail.sender_id.into()),
        ("@Title", s(&mail.title)),
        ("@IfDelS", false.into()),
        ("@IsDelete", false.into()),
        ("@IsDelR", false.into()),
        ("@IsRead", false.into()),
        ("@SendTime", now().into()),
        ("@Type", mail.type_.into()),
        ("@Annex1Name", s(&mail.annex_name[0])),
        ("@Annex2Name", s(&mail.annex_name[1])),
        ("@Annex3", s(&mail.annex[2])),
        ("@Annex4", s(&mail.annex[3])),
        ("@Annex5", s(&mail.annex[4])),
        ("@Annex3Name", s(&mail.annex_name[2])),
        ("@Annex4Name", s(&mail.annex_name[3])),
        ("@Annex5Name", s(&mail.annex_name[4])),
        ("@ValidDate", mail.valid_date.into()),
        ("@AnnexRemark", s(&mail.annex_remark)),
        ("@GiftToken", mail.gift_token.into()),
    ];
    match world.db.call(DbName::Player, "SP_Mail_Send", &params).await {
        Ok(r) => {
            mail.id = r.out_i32("ID").unwrap_or(0);
            true
        }
        Err(e) => {
            tracing::error!("SP_Mail_Send: {e:#}");
            false
        }
    }
}

/// AbstractPacketLib.SendMailResponse(playerID, type): code 117 to the Center, which sends it back
/// to the player's server (LoginServerConnector.HandleMailResponse forwards it to the client).
pub fn send_mail_response(world: &World, player_id: i32, type_: i32) {
    let mut p = ddt_core::packet::Packet::new(117);
    p.write_int(player_id);
    p.write_int(type_);
    world.send_center(&mut p);
}

/// eMailRespose.
pub const MAIL_RESP_RECEIVER: i32 = 1;
