//! C#: Game.Logic/Cmd/BotCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/BotCommand.cs:14 `class BotCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.BOT_COMMAND, "战胜关卡中Boss翻牌")]
pub struct BotCommand;

impl ICommandHandler for BotCommand {
    /// C#: Cmd/BotCommand.cs:16
    #[allow(unused_assignments)] // the C# dead stores are kept literally
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, _packet: &mut Packet) {
        // `if (game is PVPGame)`
        if !game.is_pvp_game() {
            return;
        }
        let pvp = game;
        let players = pvp.get_all_living_players();
        let mut enemies: Vec<Rc<Player>> = Vec::new();
        for child in players.iter() {
            if child.team() != player.team() {
                enemies.push(child.clone());
            }
        }

        let random_text1: Vec<&str> = vec![
            "Nhớ nyc quá ta~",
            "Xin game nhé!",
            "Đào nhẹ cái nè",
            "Bắn như vậy mà đòi thắng à?",
            "T1 vô địch",
            "Nhìn ta mà học hỏi nè!",
            "Chơi ăn gian quá điiii",
            "Hụt rồi bạn à",
            "Mạnh vậy ta",
            "Thua nè",
            "Non quá đi thoy",
        ];

        let random_text2: Vec<&str> = vec![
            "Thoát game đi tôi không muốn hành hạ bạn đâu",
            "Chấp vậy rồi mà...",
            "Kết thúc trận này đi thoy",
            "CYRUS muôn năm!!!",
            "Ax Bruh",
            "Bình tĩnh người anh em, chúng ta có thể giảng hoà không",
            "Chán thế bạn ơi",
            "Phía bên kia đã có người iu chưa 😘",
            "Adu vjp",
            "Sợ quá cơ",
        ];

        // Random rand = Det.NewRandom(): every draw comes from crate::rnd
        let next = rnd::next_range(0, enemies.len() as i32);
        let target = enemies.get(next as usize).cloned().expect("ArgumentOutOfRangeException: ElementAt");

        // Random randchat = Det.NewRandom()
        let chat_i = rnd::next_range(0, 3);
        if chat_i == 1 {
            let b1 = target.total_shoot_count.get();
            if b1 < random_text1.len() as i32 {
                game.send_chat(&player.player_detail(), random_text1[b1 as usize]);
            }
        } else if chat_i == 2 {
            let b2 = target.total_shoot_count.get();
            if b2 < random_text2.len() as i32 {
                game.send_chat(&player.player_detail(), random_text2[b2 as usize]);
            }
        }

        let t: Rc<dyn LivingObj> = target.clone();
        BotCommand::shoot(game, player, &t);

        let mut pkg = Packet::with_client(EPackageTypeLogic::GAME_CMD.0 as u8 as i16, player.id());
        pkg.write_byte(ETankCmdType::BOT_COMMAND.0 as u8);
        game.send_to_all(&mut pkg);
    }
}

impl BotCommand {
    /// C#: Cmd/BotCommand.cs:86 (static) `Shoot`: the bot's shot at the target, items by distance, then
    /// ShootPoint at it (PvP and PvE bots).
    #[allow(unused_assignments)] // the C# dead stores are kept literally
    pub fn shoot(game: &Rc<BaseGame>, player: &Rc<Player>, target: &Rc<dyn LivingObj>) {
        if target.x() > player.x() {
            player.change_direction_to(1, 500);
        } else {
            player.change_direction_to(-1, 500);
        }

        // Random rd = Det.NewRandom()
        let nt = rnd::next_range(0, 3);
        let mut a = 10001;
        let mut b = 10004;
        let mut c = 10008;
        let mut d = 0; // x
        let mut e = 0; // y
        let mut k = 1;
        let mut time_s: f32 = 1.0;
        let mut boomcount = 1;
        let delayy = 1000;
        if (player.x() - target.x()).abs() > 60 {
            if nt == 0 {
                let ngu = rnd::next_range(0, 2);
                if ngu == 0 {
                    boomcount = 1;
                    a = 0;
                    b = 0;
                    c = 0;
                    d = target.x();
                    e = target.y();
                    k = 1;
                } else {
                    boomcount = 1;
                    a = 0;
                    b = 0;
                    c = 0;
                    let r1 = rnd::next_range(1, 3);
                    let r2 = rnd::next_range(-10, 20);
                    d = target.x() + r1 * r2;
                    e = target.y();
                    k = 1;
                }
            } else {
                let ngu2 = rnd::next_range(0, 6);
                if target.x() < player.x() && (player.x() - target.x()) > 200 && (player.x() - target.x()) < 800 {
                    if ngu2 < 3 {
                        boomcount = 1;
                        a = 0;
                        b = 0;
                        c = 0;
                        let r1 = rnd::next_range(1, 5);
                        let r2 = rnd::next_range(-10, 20);
                        d = target.x() + r1 * r2;
                        e = target.y();
                        k = 1;
                    } else {
                        boomcount = 3;
                        a = 10001;
                        b = 10003;
                        c = 10004;
                        let r1 = rnd::next_range(1, 2);
                        let r2 = rnd::next_range(-10, 20);
                        d = target.x() + r1 * r2;
                        e = target.y();
                        k = 3;
                    }
                } else if (player.x() - target.x()).abs() > 900 && player.turn_num.get() >= 2 {
                    if player.x() > target.x() {
                        d = target.x() + 300;
                    } else {
                        d = target.x() - 300;
                    }
                    boomcount = 1;
                    a = 0;
                    b = 10016;
                    c = 10010;
                    e = target.y() - 100;
                    k = 1;
                } else {
                    boomcount = 1;
                    a = 10001;
                    b = 10004;
                    c = 10004;
                    let r1 = rnd::next_range(1, 3);
                    let r2 = rnd::next_range(-10, 20);
                    d = target.x() + r1 * r2;
                    e = target.y();
                    k = 3;
                }
            }

            if a != 0 {
                let item_template = ItemMgr::find_item_template(a);
                let p = player.clone();
                player.call_fuction(
                    Rc::new(move || {
                        p.use_item(item_template.expect("null: itemTemplate"));
                    }),
                    delayy,
                );
            }
            if b != 0 {
                let item_template1 = ItemMgr::find_item_template(b);
                let p = player.clone();
                player.call_fuction(
                    Rc::new(move || {
                        p.use_item(item_template1.expect("null: itemTemplate1"));
                    }),
                    delayy + 500,
                );
            }
            if c != 0 {
                let item_template2 = ItemMgr::find_item_template(c);
                let p = player.clone();
                player.call_fuction(
                    Rc::new(move || {
                        p.use_item(item_template2.expect("null: itemTemplate2"));
                    }),
                    delayy + 1000,
                );
            }

            if (player.x() - target.x()).abs() < 200 {
                time_s = 1.0;
            } else if (player.x() - target.x()).abs() < 400 {
                time_s = 1.5;
            } else if (player.x() - target.x()).abs() < 700 {
                time_s = 2.0;
            } else if (player.x() - target.x()).abs() < 1000 {
                time_s = 2.5;
            } else if (player.x() - target.x()).abs() < 1100 {
                time_s = 3.0;
            } else {
                time_s = 3.5;
            }
        } else {
            // rd = Det.NewRandom()
            let nt2 = rnd::next_range(0, 4);
            if nt2 == 0 && player.turn_num.get() >= 2 {
                boomcount = 1;
                b = 10010;
                c = 10016;
                let r = rnd::next_range(-10, 10);
                e = player.y() + r * 20;
                k = 1;
                time_s = 4.0;
                if player.x() > 700 {
                    d = player.x() - 600;
                } else {
                    d = player.x() + 600;
                }
                let item_template1 = ItemMgr::find_item_template(b);
                let item_template2 = ItemMgr::find_item_template(c);
                let p = player.clone();
                player.call_fuction(
                    Rc::new(move || {
                        p.use_item(item_template2.expect("null: itemTemplate2"));
                    }),
                    delayy,
                );
                let p = player.clone();
                player.call_fuction(
                    Rc::new(move || {
                        p.use_item(item_template1.expect("null: itemTemplate1"));
                    }),
                    delayy + 500,
                );
            } else {
                boomcount = 1;
                a = 0;
                b = 0;
                c = 0;
                let r1 = rnd::next_range(1, 3);
                let r2 = rnd::next_range(-10, 20);
                d = target.x() + r1 * r2;
                e = target.y();
                k = 1;
            }
        }
        let _ = (a, b, c);

        let _delay_dis_x = game.get_delay_distance(player.x(), target.x(), 6) + 1200;
        let p = player.clone();
        player.call_fuction(
            Rc::new(move || {
                for _i in 0..k {
                    let ball_id = p.current_ball().expect("null: CurrentBall").id;
                    p.shoot_point(d, e, ball_id, 1001, 10001, boomcount, time_s, 3000);
                }
            }),
            delayy + 1500,
        );

        let p = player.clone();
        player.call_fuction(
            Rc::new(move || {
                if p.is_attacking() {
                    p.stop_attacking();
                }
            }),
            delayy + 2000,
        );
    }

    /// C#: Cmd/BotCommand.cs:288 (static) `PlayPveTurn`: a dungeon ally bot's turn (PVEGame.NextTurn): shoot at a
    /// living NPC of another camp, a hittable one if there is one; never at a player. With nothing to shoot at,
    /// the turn is skipped.
    pub fn play_pve_turn(game: &Rc<BaseGame>, bot: &Rc<Player>) {
        let mut enemies: Vec<Rc<dyn LivingObj>> = game
            .get_lived_livings()
            .into_iter()
            .filter(|l| l.as_player().is_none() && l.living().team() != bot.team() && !l.living().config().is_helper.get())
            .collect();
        let hittable: Vec<Rc<dyn LivingObj>> = enemies.iter().filter(|l| l.living().config().can_take_damage.get()).cloned().collect();
        if !hittable.is_empty() {
            enemies = hittable;
        }
        if enemies.is_empty() {
            let b = bot.clone();
            bot.call_fuction(
                Rc::new(move || {
                    if b.is_attacking() {
                        b.stop_attacking();
                    }
                }),
                1500,
            );
            return;
        }
        // C#: s_random (a static `new Random()`, not the seeded stream): crate::rnd here
        let target = enemies[rnd::next_max(enemies.len() as i32) as usize].clone();
        BotCommand::shoot(game, bot, &target);
    }
}
