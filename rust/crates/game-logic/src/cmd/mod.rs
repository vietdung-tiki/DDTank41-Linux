//! C#: Game.Logic/Cmd. `CommandMgr` finds handlers by reflection over `[GameCommand(code)]`;
//! here the registry is a static table built from those attributes (one stateless handler each).

use crate::prelude::*;

pub mod boss_take_card_command;
pub mod bot_command;
pub mod direction_command;
pub mod fire_command;
pub mod fire_tag_command;
pub mod fly_command;
pub mod game_trusteeship_command;
pub mod general_command;
pub mod load_command;
pub mod mission_event_command;
pub mod mission_prepare_command;
pub mod mission_start_command;
pub mod move_start_command;
pub mod move_stop_command;
pub mod pass_drama_command;
pub mod payment_take_card_command;
pub mod pet_kill_command;
pub mod pick_command;
pub mod prop_use_command;
pub mod second_weapon_command;
pub mod select_object_command;
pub mod set_ghost_target_command;
pub mod skip_next_command_p;
pub mod stunt_command;
pub mod suicide_command;
pub mod take_card_command;
pub mod transmission_gate_command;
pub mod try_again_command;
pub mod update_play_step;
pub mod wanna_lead_command;

/// C#: Cmd/ICommandHandler.cs:6
pub trait ICommandHandler: Sync {
    /// C#: Cmd/ICommandHandler.cs:8
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet);
}

/// C#: Cmd/GameCommandAttribute.cs:5 `[GameCommand(code, description)]`
#[derive(Clone, Copy, Debug)]
pub struct GameCommandAttribute {
    pub code: i32,
    pub description: &'static str,
}

/// C#: Cmd/CommandMgr.cs:9 `CommandMgr`
pub struct CommandMgr;

impl CommandMgr {
    /// The `handles` dictionary as SearchCommandHandlers fills it (attr[0].Code -> handler).
    pub fn handlers() -> &'static [(i32, &'static dyn ICommandHandler)] {
        static HANDLERS: &[(i32, &dyn ICommandHandler)] = &[
            (130, &boss_take_card_command::BossTakeCardCommand), // [GameCommand(130)]
            (ETankCmdType::BOT_COMMAND.0, &bot_command::BotCommand), // [GameCommand((byte)eTankCmdType.BOT_COMMAND)]
            (7, &direction_command::DirectionCommand), // [GameCommand(7)]
            (2, &fire_command::FireCommand), // [GameCommand(2)]
            (96, &fire_tag_command::FireTagCommand), // [GameCommand(96)]
            (40, &fly_command::FlyCommand), // [GameCommand(40)]
            (149, &game_trusteeship_command::GameTrusteeshipCommand), // [GameCommand(149)]
            (99, &general_command::GeneralCommand), // [GameCommand(99)]
            (ETankCmdType::LOAD.0, &load_command::LoadCommand), // [GameCommand((byte)eTankCmdType.LOAD)]
            (23, &mission_event_command::MissionEventCommand), // [GameCommand(23)]
            (116, &mission_prepare_command::MissionPrepareCommand), // [GameCommand(116)]
            // MissionStartCommand: no [GameCommand] attribute in C#, never registered
            (ETankCmdType::MOVESTART.0, &move_start_command::MoveStartCommand), // [GameCommand((byte)eTankCmdType.MOVESTART)]
            (10, &move_stop_command::MoveStopCommand), // [GameCommand(10)]
            (133, &pass_drama_command::PassDramaCommand), // [GameCommand(133)]
            (114, &payment_take_card_command::PaymentTakeCardCommand), // [GameCommand(114)]
            (144, &pet_kill_command::PetKillCommand), // [GameCommand(144)]
            (49, &pick_command::PickCommand), // [GameCommand(49)]
            (32, &prop_use_command::PropUseCommand), // [GameCommand(32)]
            (84, &second_weapon_command::SecondWeaponCommand), // [GameCommand(84)]
            (138, &select_object_command::SelectObjectCommand), // [GameCommand(138)]
            (54, &set_ghost_target_command::SetGhostTargetCommand), // [GameCommand(54)]
            (12, &skip_next_command_p::SkipNextCommandP), // [GameCommand(12)]
            (15, &stunt_command::StuntCommand), // [GameCommand(15)]
            (17, &suicide_command::SuicideCommand), // [GameCommand(17)]
            (98, &take_card_command::TakeCardCommand), // [GameCommand(98)]
            (137, &transmission_gate_command::TransmissionGateCommand), // [GameCommand(137)]
            (ETankCmdType::GAME_MISSION_TRY_AGAIN.0, &try_again_command::TryAgainCommand), // [GameCommand((byte)eTankCmdType.GAME_MISSION_TRY_AGAIN)]
            (25, &update_play_step::UpdatePlayStep), // [GameCommand(25)]
            (97, &wanna_lead_command::WannaLeadCommand), // [GameCommand(97)]
        ];
        HANDLERS
    }
    /// C#: Cmd/CommandMgr.cs:15 `LoadCommandHandler(int code)` (null + error log when missing)
    pub fn load_command_handler(code: i32) -> Option<&'static dyn ICommandHandler> {
        Self::handlers().iter().find(|(c, _)| *c == code).map(|(_, h)| *h)
    }
}
