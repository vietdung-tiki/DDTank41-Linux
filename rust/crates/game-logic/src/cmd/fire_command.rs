//! C#: Game.Logic/Cmd/FireCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/FireCommand.cs:9 `class FireCommand : ICommandHandler` [GameCommand(2, "用户开炮")]
pub struct FireCommand;

impl ICommandHandler for FireCommand {
    /// C#: Cmd/FireCommand.cs:19
    #[allow(unused_assignments)] // the C# dead stores are kept literally
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if player.is_attacking() {
            let mut x = packet.read_int().expect("ReadInt past the packet end");
            let mut y = packet.read_int().expect("ReadInt past the packet end");
            if player.check_shoot_point(x, y) {
                let force = packet.read_int().expect("ReadInt past the packet end");
                let angle = packet.read_int().expect("ReadInt past the packet end");

                let mut time_s: f32 = 1.0;

                let living: Rc<dyn LivingObj> = player.clone();
                let players = game.get_all_enemy_players(&living);
                let mut real_angle = angle.abs();

                real_angle = if real_angle > 90 && real_angle < 180 { 180 - real_angle } else { real_angle };
                real_angle = if real_angle > 180 && real_angle < 270 { -real_angle + 180 } else { real_angle };
                real_angle = if real_angle > 270 { real_angle - 360 } else { real_angle };

                if real_angle < 35 && {
                    let user_name = player.player_detail().player_character().user_name.borrow().clone();
                    AIM_USERS.with(|a| a.borrow().contains(&user_name))
                } {
                    for p1 in players.iter() {
                        x = p1.x();
                        y = p1.y();
                    }

                    if (player.x() - x).abs() < 200 {
                        time_s = 1.0;
                    } else if (player.x() - x).abs() < 400 {
                        time_s = 1.5;
                    } else if (player.x() - x).abs() < 700 {
                        time_s = 2.0;
                    } else if (player.x() - x).abs() < 1000 {
                        time_s = 2.5;
                    } else if (player.x() - x).abs() < 1100 {
                        time_s = 3.0;
                    } else {
                        time_s = 3.5;
                    }
                    if (player.x() - x).abs() < 60 {
                        time_s = 4.0;
                    }
                    let ball_id = player.current_ball().expect("null: CurrentBall").id;
                    player.shoot_point(x, y, ball_id, 1001, 10001, 1, time_s, 3000);
                } else {
                    player.shoot(x, y, force, angle);
                }
            }
        }
    }
}

// C#: Cmd/FireCommand.cs:11 `public static List<string> aimUsers` (= an empty list: every entry is commented out)
thread_local! {
    pub static AIM_USERS: RefCell<Vec<String>> = RefCell::new(Vec::new());
}
