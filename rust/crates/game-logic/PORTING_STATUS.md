# game-logic porting status

Phase 2 (this commit) is a compiling skeleton: every type, field, enum value and method of the
in-scope C# is declared; bodies are `todo!("C#: File.cs:LINE")` except trivial ones (accessors,
constructors of plain data, effect lists, BaseAction, registries). Read DESIGN.md before porting.

"C# lines" = length of the C# source file(s) (whole file, including usings/blank lines);
"todo" = `todo!` bodies left in the Rust module. Line counts of SqlDataProvider/Bussiness sources
are the whole C# file even though only the members the battle code uses are declared.

## Work packages

| WP | Scope | Game.Logic C# lines (+ partial SqlDataProvider/Bussiness files) | todo | modules |
|---|---|---:|---:|---:|
| WP0 | Done in phase 2 (infrastructure, enums, value types): nothing to port | 1088 (+131) | 1 | 33 |
| WP1 | Physics, bombs, map + the map/ball/wind managers | 3156 (+172) | 98 | 19 |
| WP2 | Living, TurnedLiving, event delegates, effect/card/pet effect plumbing | 4365 (+0) | 142 | 15 |
| WP3 | Player, IGamePlayer, PlayerConfig, battle data types | 3180 (+5543) | 111 | 20 |
| WP4 | BaseGame, AbstractGame, PVPGame, BattleGame hook | 4505 (+0) | 248 | 4 |
| WP5 | Actions, commands (incl. BotCommand), spells, drops and the remaining managers | 4278 (+10205) | 163 | 89 |
| WP6 | Concrete effects (Effects/) and card effects (CardEffect/Effects/) | 4593 (+0) | 401 | 75 |

Suggested order: WP1 and WP2 first (everything else calls into them), then WP3/WP4, then WP5/WP6.
Packages touch disjoint files; cross-package calls go through the declared signatures, so they can
proceed in parallel. Change a declared signature only together with its callers.

## WP0: Done in phase 2 (infrastructure, enums, value types): nothing to port

| Rust module | C# source(s) | C# lines | todo |
|---|---|---:|---:|
| `src/add_money_type.rs` | Game.Logic/AddMoneyType.cs | 51 | 0 |
| `src/card_effect/e_card_effect_type.rs` | Game.Logic/CardEffect/eCardEffectType.cs | 36 | 0 |
| `src/cast.rs` | (new) | 0 | 0 |
| `src/clock.rs` | (new) | 0 | 0 |
| `src/data/buff_type.rs` | Bussiness/BuffType.cs | 80 | 0 |
| `src/data/e_bage_type.rs` | SqlDataProvider/eBageType.cs | 20 | 0 |
| `src/data/e_drop_type.rs` | Bussiness/Protocol/eDropType.cs | 19 | 0 |
| `src/data/e_game_view.rs` | SqlDataProvider/eGameView.cs | 12 | 0 |
| `src/drawing.rs` | (new) | 0 | 0 |
| `src/e_battle_remove_money_type.rs` | Game.Logic/eBattleRemoveMoneyType.cs | 9 | 0 |
| `src/e_effect_type.rs` | Game.Logic/eEffectType.cs | 54 | 0 |
| `src/e_fight_achievement_type.rs` | Game.Logic/eFightAchievementType.cs | 13 | 0 |
| `src/e_game_state.rs` | Game.Logic/eGameState.cs | 20 | 0 |
| `src/e_game_type.rs` | Game.Logic/eGameType.cs | 33 | 0 |
| `src/e_hard_level.rs` | Game.Logic/eHardLevel.cs | 11 | 0 |
| `src/e_living_type.rs` | Game.Logic/eLivingType.cs | 13 | 0 |
| `src/e_map_type.rs` | Game.Logic/eMapType.cs | 9 | 0 |
| `src/e_mirari_type.rs` | Game.Logic/eMirariType.cs | 24 | 0 |
| `src/e_package_type_logic.rs` | Game.Logic/ePackageTypeLogic.cs | 11 | 0 |
| `src/e_pet_effect_type.rs` | Game.Logic/ePetEffectType.cs | 409 | 0 |
| `src/e_room_type.rs` | Game.Logic/eRoomType.cs | 34 | 0 |
| `src/e_tank_cmd_type.rs` | Game.Logic/eTankCmdType.cs | 129 | 0 |
| `src/e_weapon_type.rs` | Game.Logic/eWeaponType.cs | 10 | 0 |
| `src/event.rs` | (new) | 0 | 0 |
| `src/lib.rs` | Game.Logic/File.cs | 0 | 1 |
| `src/phy/actions/action_type.rs` | Game.Logic/Phy/Actions/ActionType.cs | 26 | 0 |
| `src/phy/actions/pet_action_type.rs` | Game.Logic/Phy/Actions/PetActionType.cs | 20 | 0 |
| `src/phy/maths/euler_vector.rs` | Game.Logic/Phy/Maths/EulerVector.cs | 43 | 0 |
| `src/phy/maths/point_helper.rs` | Game.Logic/Phy/Maths/PointHelper.cs | 44 | 0 |
| `src/phy/object/bomb_type.rs` | Game.Logic/Phy/Object/BombType.cs | 11 | 0 |
| `src/protocol/e_fight_package_type.rs` | Game.Logic/Protocol/eFightPackageType.cs | 55 | 0 |
| `src/rnd.rs` | (new) | 0 | 0 |
| `src/spells/e_spell_type.rs` | Game.Logic/Spells/eSpellType.cs | 23 | 0 |

## WP1: Physics, bombs, map + the map/ball/wind managers

| Rust module | C# source(s) | C# lines | todo |
|---|---|---:|---:|
| `src/data/ball_config_info.rs` | SqlDataProvider/Data/BallConfigInfo.cs | 15 | 0 |
| `src/data/ball_info.rs` | SqlDataProvider/Data/BallInfo.cs | 92 | 1 |
| `src/data/map_info.rs` | SqlDataProvider/Data/MapInfo.cs | 45 | 0 |
| `src/data/server_map_info.rs` | SqlDataProvider/Data/ServerMapInfo.cs | 11 | 0 |
| `src/data/wind_info.rs` | SqlDataProvider/Data/WindInfo.cs | 9 | 0 |
| `src/map_point.rs` | Game.Logic/MapPoint.cs | 36 | 0 |
| `src/mgr/ball_config_mgr.rs` | Game.Logic/BallConfigMgr.cs | 82 | 4 |
| `src/mgr/ball_mgr.rs` | Game.Logic/BallMgr.cs | 138 | 7 |
| `src/mgr/map_mgr.rs` | Game.Logic/MapMgr.cs | 351 | 11 |
| `src/mgr/mod.rs` | (new) | 0 | 0 |
| `src/mgr/wind_mgr.rs` | Game.Logic/WindMgr.cs | 331 | 9 |
| `src/phy/actions/bomb_action.rs` | Game.Logic/Phy/Actions/BombAction.cs | 31 | 0 |
| `src/phy/maps/map.rs` | Game.Logic/Phy/Maps/Map.cs | 604 | 30 |
| `src/phy/maps/tile.rs` | Game.Logic/Phy/Maps/Tile.cs | 330 | 8 |
| `src/phy/object/bomb_object.rs` | Game.Logic/Phy/Object/BombObject.cs | 183 | 11 |
| `src/phy/object/box.rs` | Game.Logic/Phy/Object/Box.cs | 67 | 2 |
| `src/phy/object/physical_obj.rs` | Game.Logic/Phy/Object/PhysicalObj.cs | 204 | 5 |
| `src/phy/object/physics.rs` | Game.Logic/Phy/Object/Physics.cs | 200 | 0 |
| `src/phy/object/simple_bomb.rs` | Game.Logic/Phy/Object/SimpleBomb.cs | 599 | 10 |

## WP2: Living, TurnedLiving, event delegates, effect/card/pet effect plumbing

| Rust module | C# source(s) | C# lines | todo |
|---|---|---:|---:|
| `src/card_effect/abstract_card_effect.rs` | Game.Logic/CardEffect/AbstractCardEffect.cs | 72 | 0 |
| `src/card_effect/base_card_effect.rs` | Game.Logic/CardEffect/BaseCardEffect.cs | 59 | 0 |
| `src/card_effect/card_effect_info.rs` | Game.Logic/CardEffect/CardEffectInfo.cs | 7 | 0 |
| `src/card_effect/card_effect_list.rs` | Game.Logic/CardEffect/CardEffectList.cs | 181 | 0 |
| `src/effects/abstract_effect.rs` | Game.Logic/Effects/AbstractEffect.cs | 58 | 0 |
| `src/effects/base_player_effect.rs` | Game.Logic/Effects/BasePlayerEffect.cs | 45 | 0 |
| `src/effects/effect_list.rs` | Game.Logic/Effects/EffectList.cs | 169 | 0 |
| `src/fight_buffer_info.rs` | Game.Logic/FightBufferInfo.cs | 271 | 0 |
| `src/living_config.rs` | Game.Logic/LivingConfig.cs | 352 | 1 |
| `src/pet_effects/abstract_pet_effect.rs` | Game.Logic/PetEffects/AbstractPetEffect.cs | 79 | 1 |
| `src/pet_effects/pet_effect_info.rs` | Game.Logic/PetEffects/PetEffectInfo.cs | 359 | 0 |
| `src/pet_effects/pet_effect_list.rs` | Game.Logic/PetEffects/PetEffectList.cs | 188 | 0 |
| `src/phy/object/delegates.rs` | Game.Logic/Phy/Object/LivingCallBack.cs, Game.Logic/Phy/Object/LivingCallBackHandle.cs, Game.Logic/Phy/Object/LivingEventHandle.cs, Game.Logic/Phy/Object/LivingTakedDamageEventHandle.cs, Game.Logic/Phy/Object/PlayerEventHandle.cs, Game.Logic/Phy/Object/PlayerSecondWeaponEventHandle.cs, Game.Logic/Phy/Object/TurnedLivingEventHandle.cs, Game.Logic/GameEventHandle.cs | 33 | 0 |
| `src/phy/object/living.rs` | Game.Logic/Living.cs | 2296 | 130 |
| `src/phy/object/turned_living.rs` | Game.Logic/Phy/Object/TurnedLiving.cs | 196 | 10 |

## WP3: Player, IGamePlayer, PlayerConfig, battle data types

| Rust module | C# source(s) | C# lines | todo |
|---|---|---:|---:|
| `src/data/buffer_info.rs` | SqlDataProvider/Data/BufferInfo.cs | 152 | 2 |
| `src/data/card_buff_info.rs` | SqlDataProvider/Data/CardBuffInfo.cs | 17 | 0 |
| `src/data/card_group_info.rs` | SqlDataProvider/Data/CardGroupInfo.cs | 11 | 0 |
| `src/data/card_info.rs` | SqlDataProvider/Data/CardInfo.cs | 13 | 0 |
| `src/data/drop_condiction.rs` | SqlDataProvider/Data/DropCondiction.cs | 13 | 0 |
| `src/data/drop_item.rs` | SqlDataProvider/Data/DropItem.cs | 25 | 0 |
| `src/data/game_need_pet_skill_info.rs` | SqlDataProvider/Data/GameNeedPetSkillInfo.cs | 9 | 0 |
| `src/data/item_info.rs` | SqlDataProvider/Data/ItemInfo.cs | 1375 | 16 |
| `src/data/item_template_info.rs` | SqlDataProvider/Data/ItemTemplateInfo.cs | 179 | 1 |
| `src/data/pet_fight_property_info.rs` | SqlDataProvider/Data/PetFightPropertyInfo.cs | 103 | 0 |
| `src/data/pet_skill_element_info.rs` | SqlDataProvider/Data/PetSkillElementInfo.cs | 17 | 0 |
| `src/data/pet_skill_info.rs` | SqlDataProvider/Data/PetSkillInfo.cs | 58 | 1 |
| `src/data/pet_template_info.rs` | SqlDataProvider/Data/PetTemplateInfo.cs | 57 | 0 |
| `src/data/player_info.rs` | SqlDataProvider/Data/PlayerInfo.cs | 2565 | 0 |
| `src/data/suit_manager.rs` | SqlDataProvider/Data/Suit_Manager.cs | 9 | 0 |
| `src/data/user_match_info.rs` | SqlDataProvider/Data/UserMatchInfo.cs | 275 | 0 |
| `src/data/users_pet_info.rs` | SqlDataProvider/Data/UsersPetInfo.cs | 665 | 0 |
| `src/igame_player.rs` | Game.Logic/IGamePlayer.cs | 177 | 0 |
| `src/phy/object/player.rs` | Game.Logic/Phy/Object/Player.cs | 2971 | 91 |
| `src/player_config.rs` | Game.Logic/PlayerConfig.cs | 32 | 0 |

## WP4: BaseGame, AbstractGame, PVPGame, BattleGame hook

| Rust module | C# source(s) | C# lines | todo |
|---|---|---:|---:|
| `src/abstract_game.rs` | Game.Logic/AbstractGame.cs | 150 | 16 |
| `src/base_game.rs` | Game.Logic/BaseGame.cs | 3453 | 213 |
| `src/battle_game.rs` | (new) | 0 | 0 |
| `src/pvp_game.rs` | Game.Logic/PVPGame.cs | 902 | 19 |

## WP5: Actions, commands (incl. BotCommand), spells, drops and the remaining managers

| Rust module | C# source(s) | C# lines | todo |
|---|---|---:|---:|
| `src/actions/base_action.rs` | Game.Logic/Actions/BaseAction.cs | 46 | 0 |
| `src/actions/call_function_action.rs` | Game.Logic/Actions/CallFunctionAction.cs | 31 | 2 |
| `src/actions/check_pvp_game_state_action.rs` | Game.Logic/Actions/CheckPVPGameStateAction.cs | 72 | 3 |
| `src/actions/fight_achievement_action.rs` | Game.Logic/Actions/FightAchievementAction.cs | 28 | 2 |
| `src/actions/ghost_move_action.rs` | Game.Logic/Actions/GhostMoveAction.cs | 43 | 2 |
| `src/actions/i_action.rs` | Game.Logic/Actions/IAction.cs | 9 | 0 |
| `src/actions/living_add_blood_action.rs` | Game.Logic/Actions/LivingAddBloodAction .cs | 24 | 2 |
| `src/actions/living_after_heal_action.rs` | Game.Logic/Actions/LivingAfterHealAction.cs | 24 | 2 |
| `src/actions/living_after_shooted_action.rs` | Game.Logic/Actions/LivingAfterShootedAction.cs | 23 | 2 |
| `src/actions/living_after_shooted_frozen.rs` | Game.Logic/Actions/LivingAfterShootedFrozen.cs | 19 | 2 |
| `src/actions/living_before_shooted_action.rs` | Game.Logic/Actions/LivingBeforeShootedAction.cs | 22 | 2 |
| `src/actions/living_bolt_move_action.rs` | Game.Logic/Actions/LivingBoltMoveAction.cs | 26 | 2 |
| `src/actions/living_call_function_action.rs` | Game.Logic/Actions/LivingCallFunctionAction.cs | 30 | 2 |
| `src/actions/living_change_direction_action.rs` | Game.Logic/Actions/LivingChangeDirectionAction.cs | 22 | 2 |
| `src/actions/living_delay_effect_action.rs` | Game.Logic/Actions/LivingDelayEffectAction.cs | 24 | 2 |
| `src/actions/living_delay_pet_effect_action.rs` | Game.Logic/Actions/LivingDelayPetEffectAction.cs | 24 | 2 |
| `src/actions/living_die_action.rs` | Game.Logic/Actions/LivingDieAction.cs | 23 | 2 |
| `src/actions/living_die_by_bomb_action.rs` | Game.Logic/Actions/LivingDieByBombAction.cs | 22 | 2 |
| `src/actions/living_falling_action.rs` | Game.Logic/Actions/LivingFallingAction.cs | 61 | 2 |
| `src/actions/living_off_seal_action.rs` | Game.Logic/Actions/LivingOffSealAction.cs | 24 | 2 |
| `src/actions/living_playe_movie_action.rs` | Game.Logic/Actions/LivingPlayeMovieAction.cs | 22 | 2 |
| `src/actions/living_say_action.rs` | Game.Logic/Actions/LivingSayAction.cs | 25 | 2 |
| `src/actions/living_seal_action.rs` | Game.Logic/Actions/LivingSealAction.cs | 27 | 2 |
| `src/actions/living_shoot_action.rs` | Game.Logic/Actions/LivingShootAction.cs | 79 | 3 |
| `src/actions/physical_obj_do_action.rs` | Game.Logic/Actions/PhysicalObjDoAction.cs | 25 | 2 |
| `src/actions/player_speed_mult_action.rs` | Game.Logic/Actions/PlayerSpeedMultAction.cs | 44 | 2 |
| `src/actions/process_packet_action.rs` | Game.Logic/Actions/ProcessPacketAction.cs | 57 | 3 |
| `src/actions/remove_player_action.rs` | Game.Logic/Actions/RemovePlayerAction.cs | 28 | 3 |
| `src/actions/wait_living_attacking_action.rs` | Game.Logic/Actions/WaitLivingAttackingAction.cs | 35 | 3 |
| `src/actions/wait_player_loading_action.rs` | Game.Logic/Actions/WaitPlayerLoadingAction.cs | 51 | 4 |
| `src/cmd/boss_take_card_command.rs` | Game.Logic/Cmd/BossTakeCardCommand.cs | 25 | 1 |
| `src/cmd/bot_command.rs` | Game.Logic/Cmd/BotCommand.cs | 278 | 1 |
| `src/cmd/direction_command.rs` | Game.Logic/Cmd/DirectionCommand.cs | 15 | 1 |
| `src/cmd/fire_command.rs` | Game.Logic/Cmd/FireCommand.cs | 85 | 1 |
| `src/cmd/fire_tag_command.rs` | Game.Logic/Cmd/FireTagCommand.cs | 24 | 1 |
| `src/cmd/fly_command.rs` | Game.Logic/Cmd/FlyCommand.cs | 17 | 1 |
| `src/cmd/game_trusteeship_command.rs` | Game.Logic/Cmd/GameTrusteeshipCommand.cs | 25 | 1 |
| `src/cmd/general_command.rs` | Game.Logic/Cmd/GeneralCommand.cs | 14 | 1 |
| `src/cmd/load_command.rs` | Game.Logic/Cmd/LoadCommand.cs | 27 | 1 |
| `src/cmd/mission_event_command.rs` | Game.Logic/Cmd/MissionEventCommand.cs | 17 | 1 |
| `src/cmd/mission_prepare_command.rs` | Game.Logic/Cmd/MissionPrepareCommand.cs | 22 | 1 |
| `src/cmd/mission_start_command.rs` | Game.Logic/Cmd/MissionStartCommand.cs | 17 | 1 |
| `src/cmd/mod.rs` | Game.Logic/Cmd/CommandMgr.cs, Game.Logic/Cmd/ICommandHandler.cs, Game.Logic/Cmd/GameCommandAttribute.cs | 87 | 0 |
| `src/cmd/move_start_command.rs` | Game.Logic/Cmd/MoveStartCommand.cs | 40 | 1 |
| `src/cmd/move_stop_command.rs` | Game.Logic/Cmd/MoveStopCommand.cs | 13 | 1 |
| `src/cmd/pass_drama_command.rs` | Game.Logic/Cmd/PassDramaCommand.cs | 19 | 1 |
| `src/cmd/payment_take_card_command.rs` | Game.Logic/Cmd/PaymentTakeCardCommand.cs | 47 | 1 |
| `src/cmd/pet_kill_command.rs` | Game.Logic/Cmd/PetKillCommand.cs | 19 | 1 |
| `src/cmd/pick_command.rs` | Game.Logic/Cmd/PickCommand.cs | 14 | 1 |
| `src/cmd/prop_use_command.rs` | Game.Logic/Cmd/PropUseCommand.cs | 141 | 1 |
| `src/cmd/second_weapon_command.rs` | Game.Logic/Cmd/SecondWeaponCommand.cs | 18 | 1 |
| `src/cmd/select_object_command.rs` | Game.Logic/Cmd/SelectObjectCommand.cs | 15 | 1 |
| `src/cmd/set_ghost_target_command.rs` | Game.Logic/Cmd/SetGhostTargetCommand.cs | 18 | 1 |
| `src/cmd/skip_next_command_p.rs` | Game.Logic/Cmd/SkipNextCommandP.cs | 18 | 1 |
| `src/cmd/stunt_command.rs` | Game.Logic/Cmd/StuntCommand.cs | 18 | 1 |
| `src/cmd/suicide_command.rs` | Game.Logic/Cmd/SuicideCommand.cs | 20 | 1 |
| `src/cmd/take_card_command.rs` | Game.Logic/Cmd/TakeCardCommand.cs | 25 | 1 |
| `src/cmd/transmission_gate_command.rs` | Game.Logic/Cmd/TransmissionGateCommand.cs | 18 | 1 |
| `src/cmd/try_again_command.rs` | Game.Logic/Cmd/TryAgainCommand.cs | 98 | 1 |
| `src/cmd/update_play_step.rs` | Game.Logic/Cmd/UpdatePlayStep.cs | 19 | 1 |
| `src/cmd/wanna_lead_command.rs` | Game.Logic/Cmd/WannaLeadCommand.cs | 13 | 1 |
| `src/drop_inventory.rs` | Game.Logic/DropInventory.cs | 505 | 22 |
| `src/macro_drop_info.rs` | Game.Logic/MacroDropInfo.cs | 17 | 0 |
| `src/mgr/bussiness.rs` | Bussiness/PlayerBussiness.cs | 8792 | 3 |
| `src/mgr/card_buff_mgr.rs` | Game.Logic/CardBuffMgr.cs | 163 | 11 |
| `src/mgr/drop_info_mgr.rs` | Game.Logic/DropInfoMgr.cs | 51 | 1 |
| `src/mgr/drop_mgr.rs` | Bussiness/Managers/DropMgr.cs | 86 | 3 |
| `src/mgr/game_properties.rs` | Bussiness/GameProperties.cs | 439 | 1 |
| `src/mgr/item_mgr.rs` | Bussiness/Managers/ItemMgr.cs | 270 | 2 |
| `src/mgr/language_mgr.rs` | Bussiness/LanguageMgr.cs | 115 | 0 |
| `src/mgr/pet_mgr.rs` | Game.Logic/PetMgr.cs | 667 | 5 |
| `src/mgr/prop_item_mgr.rs` | Game.Logic/PropItemMgr.cs | 182 | 5 |
| `src/mgr/shop_mgr.rs` | Bussiness/Managers/ShopMgr.cs | 503 | 1 |
| `src/spells/fighting_spell/a_bomb_spell.rs` | Game.Logic/Spells/FightingSpell/ABombSpell.cs | 21 | 1 |
| `src/spells/fighting_spell/add_attack_spell.rs` | Game.Logic/Spells/FightingSpell/AddAttackSpell.cs | 55 | 1 |
| `src/spells/fighting_spell/add_ball_spell.rs` | Game.Logic/Spells/FightingSpell/AddBallSpell.cs | 37 | 1 |
| `src/spells/fighting_spell/add_woud_spell.rs` | Game.Logic/Spells/FightingSpell/AddWoudSpell.cs | 14 | 1 |
| `src/spells/fighting_spell/attack_up_spell.rs` | Game.Logic/Spells/FightingSpell/AttackUpSpell.cs | 14 | 1 |
| `src/spells/fighting_spell/breach_defence_spell.rs` | Game.Logic/Spells/FightingSpell/BreachDefenceSpell.cs | 24 | 1 |
| `src/spells/fighting_spell/no_hole_spell.rs` | Game.Logic/Spells/FightingSpell/NoHoleSpell.cs | 22 | 1 |
| `src/spells/fighting_spell/seal_spell.rs` | Game.Logic/Spells/FightingSpell/SealSpell.cs | 22 | 1 |
| `src/spells/fighting_spell/shoot_straight_spell.rs` | Game.Logic/Spells/FightingSpell/ShootStraightSpell.cs | 23 | 1 |
| `src/spells/mod.rs` | Game.Logic/Spells/SpellMgr.cs, Game.Logic/Spells/ISpellHandler.cs, Game.Logic/Spells/SpellAttibute.cs | 94 | 1 |
| `src/spells/normal_spell/add_life_spell.rs` | Game.Logic/Spells/NormalSpell/AddLifeSpell.cs | 43 | 1 |
| `src/spells/normal_spell/beckon_spell.rs` | Game.Logic/Spells/NormalSpell/BeckonSpell.cs | 13 | 1 |
| `src/spells/normal_spell/carry_spell.rs` | Game.Logic/Spells/NormalSpell/CarrySpell.cs | 21 | 1 |
| `src/spells/normal_spell/frost_spell.rs` | Game.Logic/Spells/NormalSpell/FrostSpell.cs | 21 | 1 |
| `src/spells/normal_spell/hide_spell.rs` | Game.Logic/Spells/NormalSpell/HideSpell.cs | 39 | 1 |
| `src/spells/normal_spell/vane_spell.rs` | Game.Logic/Spells/NormalSpell/VaneSpell.cs | 14 | 1 |

## WP6: Concrete effects (Effects/) and card effects (CardEffect/Effects/)

| Rust module | C# source(s) | C# lines | todo |
|---|---|---:|---:|
| `src/card_effect/effects/ant_cave_effect.rs` | Game.Logic/CardEffect/Effects/AntCaveEffect.cs | 60 | 5 |
| `src/card_effect/effects/ares_effect.rs` | Game.Logic/CardEffect/Effects/AresEffect.cs | 60 | 5 |
| `src/card_effect/effects/divine_effect.rs` | Game.Logic/CardEffect/Effects/DivineEffect.cs | 60 | 5 |
| `src/card_effect/effects/evil_tribe3_effect.rs` | Game.Logic/CardEffect/Effects/EvilTribe3Effect.cs | 54 | 5 |
| `src/card_effect/effects/evil_tribe5_effect.rs` | Game.Logic/CardEffect/Effects/EvilTribe5Effect.cs | 54 | 5 |
| `src/card_effect/effects/five_god_soldier2_effect.rs` | Game.Logic/CardEffect/Effects/FiveGodSoldier2Effect.cs | 71 | 6 |
| `src/card_effect/effects/five_god_soldier5_effect.rs` | Game.Logic/CardEffect/Effects/FiveGodSoldier5Effect.cs | 82 | 6 |
| `src/card_effect/effects/four_artifacts2_effect.rs` | Game.Logic/CardEffect/Effects/FourArtifacts2Effect.cs | 60 | 6 |
| `src/card_effect/effects/four_artifacts4_effect.rs` | Game.Logic/CardEffect/Effects/FourArtifacts4Effect.cs | 66 | 5 |
| `src/card_effect/effects/goblin2_effect.rs` | Game.Logic/CardEffect/Effects/Goblin2Effect.cs | 55 | 5 |
| `src/card_effect/effects/goblin4_effect.rs` | Game.Logic/CardEffect/Effects/Goblin4Effect.cs | 60 | 5 |
| `src/card_effect/effects/goblin5_effect.rs` | Game.Logic/CardEffect/Effects/Goblin5Effect.cs | 66 | 5 |
| `src/card_effect/effects/gulu_kingdom2_effect.rs` | Game.Logic/CardEffect/Effects/GuluKingdom2Effect.cs | 52 | 5 |
| `src/card_effect/effects/gulu_kingdom4_effect.rs` | Game.Logic/CardEffect/Effects/GuluKingdom4Effect.cs | 54 | 5 |
| `src/card_effect/effects/gulu_sports_meeting2_effect.rs` | Game.Logic/CardEffect/Effects/GuluSportsMeeting2Effect.cs | 60 | 5 |
| `src/card_effect/effects/gulu_sports_meeting4_effect.rs` | Game.Logic/CardEffect/Effects/GuluSportsMeeting4Effect.cs | 66 | 5 |
| `src/card_effect/effects/gulu_sports_meeting5_effect.rs` | Game.Logic/CardEffect/Effects/GuluSportsMeeting5Effect.cs | 67 | 5 |
| `src/card_effect/effects/happiness_effect.rs` | Game.Logic/CardEffect/Effects/HappinessEffect.cs | 60 | 5 |
| `src/card_effect/effects/legendary_weapon_effect.rs` | Game.Logic/CardEffect/Effects/LegendaryWeaponEffect.cs | 66 | 5 |
| `src/card_effect/effects/lucky_effect.rs` | Game.Logic/CardEffect/Effects/LuckyEffect.cs | 66 | 5 |
| `src/card_effect/effects/pioneer_effect.rs` | Game.Logic/CardEffect/Effects/PioneerEffect.cs | 60 | 5 |
| `src/card_effect/effects/run_run_chicken2_effect.rs` | Game.Logic/CardEffect/Effects/RunRunChicken2Effect.cs | 60 | 5 |
| `src/card_effect/effects/run_run_chicken4_effect.rs` | Game.Logic/CardEffect/Effects/RunRunChicken4Effect.cs | 56 | 5 |
| `src/card_effect/effects/shadow_devil2_effect.rs` | Game.Logic/CardEffect/Effects/ShadowDevil2Effect.cs | 67 | 5 |
| `src/card_effect/effects/shadow_devil4_effect.rs` | Game.Logic/CardEffect/Effects/ShadowDevil4Effect.cs | 54 | 5 |
| `src/card_effect/effects/time_vortex3_effect.rs` | Game.Logic/CardEffect/Effects/TimeVortex3Effect.cs | 66 | 5 |
| `src/card_effect/effects/time_vortex5_effect.rs` | Game.Logic/CardEffect/Effects/TimeVortex5Effect.cs | 60 | 5 |
| `src/card_effect/effects/warriors_arena3_effect.rs` | Game.Logic/CardEffect/Effects/WarriorsArena3Effect.cs | 60 | 5 |
| `src/card_effect/effects/warriors_arena5_effect.rs` | Game.Logic/CardEffect/Effects/WarriorsArena5Effect.cs | 67 | 5 |
| `src/card_effect/effects/weapon_master_effect.rs` | Game.Logic/CardEffect/Effects/WeaponMasterEffect.cs | 66 | 5 |
| `src/effects/add_agility_effect.rs` | Game.Logic/Effects/AddAgilityEffect.cs | 57 | 5 |
| `src/effects/add_attack_effect.rs` | Game.Logic/Effects/AddAttackEffect.cs | 68 | 6 |
| `src/effects/add_blood_effect.rs` | Game.Logic/Effects/AddBloodEffect.cs | 54 | 5 |
| `src/effects/add_blood_turn_effect.rs` | Game.Logic/Effects/AddBloodTurnEffect.cs | 52 | 5 |
| `src/effects/add_bomb_equip_effect.rs` | Game.Logic/Effects/AddBombEquipEffect.cs | 68 | 6 |
| `src/effects/add_damage_effect.rs` | Game.Logic/Effects/AddDamageEffect.cs | 72 | 7 |
| `src/effects/add_damage_turn_effect.rs` | Game.Logic/Effects/AddDamageTurnEffect.cs | 67 | 7 |
| `src/effects/add_dander_equip_effect.rs` | Game.Logic/Effects/AddDanderEquipEffect.cs | 58 | 5 |
| `src/effects/add_defence_effect.rs` | Game.Logic/Effects/AddDefenceEffect.cs | 61 | 5 |
| `src/effects/add_guard_equip_effect.rs` | Game.Logic/Effects/AddGuardEquipEffect.cs | 66 | 6 |
| `src/effects/add_guard_turn_effect.rs` | Game.Logic/Effects/AddGuardTurnEffect.cs | 66 | 7 |
| `src/effects/add_lucky_effect.rs` | Game.Logic/Effects/AddLuckyEffect.cs | 69 | 6 |
| `src/effects/add_target_effect.rs` | Game.Logic/Effects/AddTargetEffect.cs | 32 | 4 |
| `src/effects/add_turn_equip_effect.rs` | Game.Logic/Effects/AddTurnEquipEffect.cs | 116 | 7 |
| `src/effects/armor_piercer_equip_effect.rs` | Game.Logic/Effects/ArmorPiercerEquipEffect.cs | 63 | 6 |
| `src/effects/assimilate_blood_effect.rs` | Game.Logic/Effects/AssimilateBloodEffect.cs | 66 | 6 |
| `src/effects/assimilate_damage_effect.rs` | Game.Logic/Effects/AssimilateDamageEffect.cs | 67 | 5 |
| `src/effects/atom_bomb_equip_effect.rs` | Game.Logic/Effects/AtomBombEquipEffect.cs | 51 | 5 |
| `src/effects/avoid_damage_effect.rs` | Game.Logic/Effects/AvoidDamageEffect.cs | 55 | 5 |
| `src/effects/continue_reduce_blood.rs` | Game.Logic/Effects/ContinueReduceBlood.cs | 63 | 5 |
| `src/effects/continue_reduce_blood_effect.rs` | Game.Logic/Effects/ContinueReduceBloodEffect.cs | 66 | 5 |
| `src/effects/continue_reduce_blood_equip_effect.rs` | Game.Logic/Effects/ContinueReduceBloodEquipEffect.cs | 64 | 6 |
| `src/effects/continue_reduce_damage_effect.rs` | Game.Logic/Effects/ContinueReduceDamageEffect.cs | 55 | 5 |
| `src/effects/continue_reduce_damage_equip_effect.rs` | Game.Logic/Effects/ContinueReduceDamageEquipEffect.cs | 64 | 6 |
| `src/effects/continue_reduce_green_blood_effect.rs` | Game.Logic/Effects/ContinueReduceGreenBloodEffect.cs | 69 | 5 |
| `src/effects/damage_effect.rs` | Game.Logic/Effects/DamageEffect.cs | 45 | 5 |
| `src/effects/fatal_effect.rs` | Game.Logic/Effects/FatalEffect.cs | 111 | 8 |
| `src/effects/guard_effect.rs` | Game.Logic/Effects/GuardEffect.cs | 45 | 5 |
| `src/effects/hide_effect.rs` | Game.Logic/Effects/HideEffect.cs | 45 | 5 |
| `src/effects/ice_fronze_effect.rs` | Game.Logic/Effects/IceFronzeEffect.cs | 45 | 5 |
| `src/effects/ice_fronze_equip_effect.rs` | Game.Logic/Effects/IceFronzeEquipEffect.cs | 54 | 5 |
| `src/effects/invincibly_effect.rs` | Game.Logic/Effects/InvinciblyEffect.cs | 43 | 5 |
| `src/effects/lock_direction_effect.rs` | Game.Logic/Effects/LockDirectionEffect.cs | 45 | 5 |
| `src/effects/lock_direction_equip_effect.rs` | Game.Logic/Effects/LockDirectionEquipEffect.cs | 64 | 6 |
| `src/effects/make_critical_effect.rs` | Game.Logic/Effects/MakeCriticalEffect.cs | 63 | 6 |
| `src/effects/no_hole_effect.rs` | Game.Logic/Effects/NoHoleEffect.cs | 47 | 5 |
| `src/effects/no_hole_equip_effect.rs` | Game.Logic/Effects/NoHoleEquipEffect.cs | 70 | 5 |
| `src/effects/phongan.rs` | Game.Logic/Effects/Phongan.cs | 61 | 5 |
| `src/effects/recover_blood_effect.rs` | Game.Logic/Effects/RecoverBloodEffect.cs | 60 | 5 |
| `src/effects/reduce_damage_effect.rs` | Game.Logic/Effects/ReduceDamageEffect.cs | 59 | 5 |
| `src/effects/reduce_strength_effect.rs` | Game.Logic/Effects/ReduceStrengthEffect.cs | 58 | 5 |
| `src/effects/reduce_strength_equip_effect.rs` | Game.Logic/Effects/ReduceStrengthEquipEffect.cs | 64 | 6 |
| `src/effects/reflex_damage_equip_effect.rs` | Game.Logic/Effects/ReflexDamageEquipEffect.cs | 61 | 6 |
| `src/effects/seal_effect.rs` | Game.Logic/Effects/SealEffect.cs | 45 | 5 |
| `src/effects/seal_equip_effect.rs` | Game.Logic/Effects/SealEquipEffect.cs | 64 | 6 |

## Phase 6 (PvE, see docs/rust/PVE_PLAN.md)

### 6b-1 data (done)

PveInfo / MissionInfo / NpcInfo + PveInfoMgr / MissionInfoMgr / NPCInfoMgr.

### 6b-2 engine types (done)

| Rust module | C# source(s) | todo |
|---|---|---:|
| `src/pve_game.rs` | Game.Logic/PVEGame.cs (fields, properties, ctor, Create* factories, AddLiving override, living_Died, GetScript, small helpers) | 0 (the rest in 6b-3) |
| `src/loading_file_info.rs` | Game.Logic/LoadingFileInfo.cs | 0 |
| `src/phy/object/simple_npc.rs` | Game.Logic/Phy/Object/SimpleNpc.cs | 0 |
| `src/phy/object/simple_boss.rs` | Game.Logic/Phy/Object/SimpleBoss.cs | 0 |
| `src/phy/object/simple_wing_boss.rs` | Game.Logic/Phy/Object/SimpleWingBoss.cs (a SimpleBoss with `wing`) | 0 |
| `src/phy/object/layer.rs`, `layer_top.rs`, `ball.rs`, `transmission_gate.rs`, `board.rs` | Phy/Object/Layer.cs, LayerTop.cs, Ball.cs, TransmissionGate.cs, Board.cs | 0 |
| `src/phy/object/physical_obj.rs` | concrete `PhysicalObj` (PVEGame.CreatePhysicalObj); `Type`/`phyBringToFront` are now trait virtuals | 0 |
| `src/ai/*` | Game.Logic/AI/ABrain.cs, AMissionControl.cs, APVEGameControl.cs, Npc/SimpleBrain.cs, Game/SimplePVEGameControl.cs, Mission/SimpleMissionControl.cs | 0 |
| `src/ai/script_mgr.rs` | Game.Base/ScriptMgr.cs:122 `CreateInstance` (registry `full name -> factory`) | 0 |
| `src/living_config.rs` | LivingConfig.FriendlyLiving + `FriendlyBoss` | 0 |

Also: `Living.m_npcInfo` (always None: SimpleNpc/SimpleBoss hide it with their own `npc_info`),
`Living.PickBall` (required virtual), `IGamePlayer.OnKillingBoss`,
BaseGame `m_tempBall` / `m_loadingFiles` with AddBall / ClearBall / AddLoadingFile / ClearLoadingFiles and the
loading-file list of SendStartLoading, `is_pve_game()` real, `add_living` dispatching to the PVEGame override.

### 6b-3 PVEGame logic (done)

| Rust module | C# source(s) | todo |
|---|---|---:|
| `src/pve_game.rs` | Game.Logic/PVEGame.cs (complete) | 0 |
| `src/actions/check_pve_game_state_action.rs` | Actions/CheckPVEGameStateAction.cs | 0 |
| `src/actions/focus_action.rs`, `focus_free_action.rs` | Actions/FocusAction.cs, FocusFreeAction.cs | 0 |
| `src/actions/living_beat_action.rs`, `living_beat_direct_action.rs` | Actions/LivingBeatAction.cs, LivingBeatDirectAction.cs | 0 |
| `src/actions/living_fly_to_action.rs`, `living_jump_action.rs`, `living_move_to_action.rs` | Actions/LivingFlyToAction.cs, LivingJumpAction.cs, LivingMoveToAction.cs | 0 |
| `src/actions/living_range_attacking_action.rs` | Actions/LivingRangeAttackingAction.cs | 0 |

Also: Living Beat / BeatDirect / FlyTo / JumpTo / MoveTo (all overloads) / RangeAttacking / PickBall /
PickPhy / GetShootPoint (FireX/FireY) / OnDied (DoOther, method_67) / TakeDamage (helper, boss id 0 and 71009);
BaseGame FindAllBoss* / FindAllNpc* / FindLivingTurnBossWithID / FindNearestAdverseNpc / FindBossWithID /
FindSingleSimpleBossID / FindHealthyHelper / GetNPCLivingWithID / SendGameActionMapping / Shuffer /
method_10-12 (pet skill packet, `method_1x_pet`) / sendShowPicSkil and every SimpleNpc/SimpleBoss branch
(ClearAllChild*, ClearAllNpc, FindAllTurnLiving, GetBossLivings, GetDied*, GetLived*, SendAddLiving);
TurnedLiving.AddDelay / PrepareSelfTurn; Player.CheckCondition / OnAfterKillingLiving; SimpleBomb frozen /
cure / damage / friendly-boss / controlled-ball branches; Map PvE lookups; EffectList.Add,
ContinueReduceBloodEffect; PassDrama / MissionEvent / TryAgain commands; the PvE card effects and the
`is PVPGame` tests of the PvP card effects; LivingShootAction NPC branch; BotCommand PvE ally turn.
PVEGame overrides dispatch from the public BaseGame names when `is_pve_game()` (`prepare`, `start_loading`,
`start_game`, `next_turn`, `can_game_over`, `game_over`, `check_state`, `stop`, `take_card*`,
`add_player`, `remove_player`, `can_add_player`, `mission_start`, `stop_time_out`, `minus_delays`,
`dispose_disposing`). PlaySoundAction / PlayBackgroundSoundAction are not ported (no C# code creates them).

## Not ported (by design)

- SendPetBuff (BaseGame.cs:2644/2649/2654): pet scope.
- PetEffects/** concrete pet effects: pet code paths stay `todo!` stubs (PetMgr lookups included).
- Logging (`ILog`), `ReaderWriterLock`, per-object `Random` (all draws use `crate::rnd`).
- ePackageType.cs (commented out in C#) and eTeamType.cs (empty class).
