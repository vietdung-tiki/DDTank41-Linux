//! C#: Game.Logic/Cmd/StuntCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/StuntCommand.cs:7 `class StuntCommand : ICommandHandler` [GameCommand(15, "使用必杀技能")]
pub struct StuntCommand;

impl ICommandHandler for StuntCommand {
    /// C#: Cmd/StuntCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, player: &Rc<Player>, _packet: &mut Packet) {
        if player.is_attacking() {
            player.use_special_skill();
            let minus = player.current_shoot_minus.get();
            player.current_shoot_minus.set(minus * (player.current_ball().expect("null: CurrentBall").power as f32));
        }
    }
}
