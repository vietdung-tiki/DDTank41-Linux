| File | Lines | Class |
|---|---:|---|
| `AI/ABrain.cs` | 116 | PVE |
| `AI/AMissionControl.cs` | 116 | PVE |
| `AI/APVEGameControl.cs` | 40 | PVE |
| `AI/Game/SimplePVEGameControl.cs` | 7 | PVE |
| `AI/Mission/SimpleMissionControl.cs` | 7 | PVE |
| `AI/Npc/SimpleBrain.cs` | 7 | PVE |
| `AbstractGame.cs` | 150 | PVP |
| `Actions/BaseAction.cs` | 46 | PVP |
| `Actions/BotBuffItemsAction.cs` | 28 | unused |
| `Actions/BotShootAction.cs` | 49 | unused |
| `Actions/CallFunctionAction.cs` | 31 | both |
| `Actions/CheckPVEGameStateAction.cs` | 148 | PVE |
| `Actions/CheckPVPGameStateAction.cs` | 72 | PVP |
| `Actions/FightAchievementAction.cs` | 28 | PVP |
| `Actions/FocusAction.cs` | 24 | PVE |
| `Actions/FocusFreeAction.cs` | 25 | PVE |
| `Actions/GameShowCardAction.cs` | 33 | unused |
| `Actions/GhostMoveAction.cs` | 43 | PVP |
| `Actions/IAction.cs` | 9 | PVP |
| `Actions/LivingAddBloodAction .cs` | 24 | both |
| `Actions/LivingAfterHealAction.cs` | 24 | PVP |
| `Actions/LivingAfterShootedAction.cs` | 23 | PVP |
| `Actions/LivingAfterShootedFrozen.cs` | 19 | PVP |
| `Actions/LivingBeatAction.cs` | 50 | PVE |
| `Actions/LivingBeatDirectAction.cs` | 90 | PVE |
| `Actions/LivingBeforeShootedAction.cs` | 22 | PVP |
| `Actions/LivingBoltMoveAction.cs` | 26 | both |
| `Actions/LivingCallFunctionAction.cs` | 30 | both (BotCommand uses CallFuction) |
| `Actions/LivingChangeDirectionAction.cs` | 22 | both |
| `Actions/LivingCreateChildAction.cs` | 21 | unused |
| `Actions/LivingDelayEffectAction.cs` | 24 | PVP |
| `Actions/LivingDelayPetEffectAction.cs` | 24 | PVP-cond (pets) |
| `Actions/LivingDieAction.cs` | 23 | PVP |
| `Actions/LivingDieByBombAction.cs` | 22 | PVP |
| `Actions/LivingDirectSetXYAction.cs` | 25 | unused |
| `Actions/LivingFallingAction.cs` | 61 | PVP |
| `Actions/LivingFlyToAction.cs` | 63 | PVE |
| `Actions/LivingJumpAction.cs` | 56 | PVE |
| `Actions/LivingMoveToAction.cs` | 71 | PVE |
| `Actions/LivingMoveToAction2.cs` | 72 | unused |
| `Actions/LivingOffSealAction.cs` | 24 | both |
| `Actions/LivingPlayeMovieAction.cs` | 22 | both |
| `Actions/LivingRangeAttackingAction.cs` | 159 | PVE |
| `Actions/LivingRotateTurnAction.cs` | 28 | unused |
| `Actions/LivingSayAction.cs` | 25 | PVP (gem-effect chat bubble) |
| `Actions/LivingSealAction.cs` | 27 | both |
| `Actions/LivingShootAction.cs` | 79 | PVP-cond (Living.ShootPoint: BotCommand / pet skills; NPC shots in PVE) |
| `Actions/LivingUpdatePropertyAction.cs` | 25 | unused |
| `Actions/LivingWalkToAction.cs` | 62 | unused |
| `Actions/LockFocusAction.cs` | 19 | unused |
| `Actions/PhysicalObjDoAction.cs` | 25 | both |
| `Actions/PlayBackgroundSoundAction.cs` | 19 | unused |
| `Actions/PlaySoundAction.cs` | 19 | unused |
| `Actions/PlayerMoveAction.cs` | 43 | unused (only commented/unused ref) |
| `Actions/PlayerSpeedMultAction.cs` | 43 | PVP |
| `Actions/ProcessPacketAction.cs` | 57 | PVP |
| `Actions/RemovePlayerAction.cs` | 28 | PVP |
| `Actions/ShowBloodItem.cs` | 19 | unused |
| `Actions/WaitLivingAttackingAction.cs` | 35 | PVP |
| `Actions/WaitPlayerLoadingAction.cs` | 51 | PVP |
| `AddMoneyType.cs` | 51 | infra (rewards enum) |
| `BallConfigMgr.cs` | 82 | PVP (data: weapon->ball ids) |
| `BallMgr.cs` | 138 | PVP (data: BallInfo + bomb/*.bomb crater tiles) |
| `BaseGame.cs` | 3453 | PVP (~60%; FindRandom*/FindBombPlayerX/Shuffer/ClearAllNpc/m_tempBall/loading files are PVE) |
| `CardBuffMgr.cs` | 163 | PVP-cond (card sets) |
| `CardEffect/AbstractCardEffect.cs` | 72 | PVP |
| `CardEffect/BaseCardEffect.cs` | 59 | PVP |
| `CardEffect/CardEffectInfo.cs` | 7 | PVP |
| `CardEffect/CardEffectList.cs` | 181 | PVP |
| `CardEffect/Effects/AntCaveEffect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/AresEffect.cs` | 60 | PVP |
| `CardEffect/Effects/DivineEffect.cs` | 60 | PVP |
| `CardEffect/Effects/EvilTribe3Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/EvilTribe5Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/FiveGodSoldier2Effect.cs` | 71 | PVP |
| `CardEffect/Effects/FiveGodSoldier5Effect.cs` | 82 | PVP |
| `CardEffect/Effects/FourArtifacts2Effect.cs` | 60 | PVP |
| `CardEffect/Effects/FourArtifacts4Effect.cs` | 66 | PVP |
| `CardEffect/Effects/Goblin2Effect.cs` | 55 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/Goblin4Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/Goblin5Effect.cs` | 66 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluKingdom2Effect.cs` | 52 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluKingdom4Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluSportsMeeting2Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluSportsMeeting4Effect.cs` | 66 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluSportsMeeting5Effect.cs` | 67 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/HappinessEffect.cs` | 60 | PVP |
| `CardEffect/Effects/LegendaryWeaponEffect.cs` | 66 | PVP |
| `CardEffect/Effects/LuckyEffect.cs` | 66 | PVP |
| `CardEffect/Effects/PioneerEffect.cs` | 60 | PVP |
| `CardEffect/Effects/RunRunChicken2Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/RunRunChicken4Effect.cs` | 56 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/ShadowDevil2Effect.cs` | 67 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/ShadowDevil4Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/TimeVortex3Effect.cs` | 66 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/TimeVortex5Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/WarriorsArena3Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/WarriorsArena5Effect.cs` | 67 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/WeaponMasterEffect.cs` | 66 | PVP |
| `CardEffect/eCardEffectType.cs` | 36 | PVP |
| `Cmd/BossTakeCardCommand.cs` | 25 | PVE (130) |
| `Cmd/BotCommand.cs` | 277 | PVP-cond (143 AutoBot) |
| `Cmd/CommandMgr.cs` | 56 | PVP |
| `Cmd/DirectionCommand.cs` | 15 | PVP (7) |
| `Cmd/FireCommand.cs` | 85 | PVP (2) |
| `Cmd/FireTagCommand.cs` | 24 | PVP (96) |
| `Cmd/FlyCommand.cs` | 17 | PVP (40) |
| `Cmd/GameCommandAttribute.cs` | 21 | PVP |
| `Cmd/GameTrusteeshipCommand.cs` | 25 | PVP (149) |
| `Cmd/GeneralCommand.cs` | 14 | both (99) |
| `Cmd/ICommandHandler.cs` | 10 | PVP |
| `Cmd/LoadCommand.cs` | 27 | PVP |
| `Cmd/MissionEventCommand.cs` | 17 | PVE |
| `Cmd/MissionPrepareCommand.cs` | 22 | PVE |
| `Cmd/MissionStartCommand.cs` | 17 | PVE (no [GameCommand] attr: never registered) |
| `Cmd/MoveStartCommand.cs` | 40 | PVP |
| `Cmd/MoveStopCommand.cs` | 13 | PVP (10) |
| `Cmd/PassDramaCommand.cs` | 19 | PVE |
| `Cmd/PaymentTakeCardCommand.cs` | 47 | PVP (114 post-game) |
| `Cmd/PetKillCommand.cs` | 19 | PVP-cond (144 pets) |
| `Cmd/PickCommand.cs` | 14 | PVP (49 box pick) |
| `Cmd/PropUseCommand.cs` | 141 | PVP (32) |
| `Cmd/SecondWeaponCommand.cs` | 18 | PVP (84) |
| `Cmd/SelectObjectCommand.cs` | 15 | PVE (138; BaseGame.SelectObject is empty) |
| `Cmd/SetGhostTargetCommand.cs` | 18 | PVP (54) |
| `Cmd/SkipNextCommandP.cs` | 18 | PVP (12) |
| `Cmd/StuntCommand.cs` | 18 | PVP (15) |
| `Cmd/SuicideCommand.cs` | 20 | PVP (17) |
| `Cmd/TakeCardCommand.cs` | 25 | PVP (98 post-game) |
| `Cmd/TransmissionGateCommand.cs` | 18 | PVE |
| `Cmd/TryAgainCommand.cs` | 98 | PVE |
| `Cmd/UpdatePlayStep.cs` | 19 | PVE (25) |
| `Cmd/WannaLeadCommand.cs` | 13 | PVE (97) |
| `DropInfoMgr.cs` | 50 | PVP-cond (box drops) |
| `DropInventory.cs` | 504 | PVP-cond (BoxDrop L51 + CardDrop L67 + helpers; rest PVE/quests) |
| `Effects/AbstractEffect.cs` | 57 | PVP |
| `Effects/AddAgilityEffect.cs` | 57 | PVP |
| `Effects/AddAttackEffect.cs` | 68 | PVP |
| `Effects/AddBloodEffect.cs` | 54 | PVP |
| `Effects/AddBloodTurnEffect.cs` | 52 | PVP |
| `Effects/AddBombEquipEffect.cs` | 68 | PVP |
| `Effects/AddDamageEffect.cs` | 72 | PVP |
| `Effects/AddDamageTurnEffect.cs` | 67 | PVP |
| `Effects/AddDanderEquipEffect.cs` | 58 | PVP |
| `Effects/AddDefenceEffect.cs` | 61 | PVP |
| `Effects/AddGuardEquipEffect.cs` | 66 | PVP |
| `Effects/AddGuardTurnEffect.cs` | 66 | PVP |
| `Effects/AddLuckyEffect.cs` | 69 | PVP |
| `Effects/AddTargetEffect.cs` | 32 | PVP |
| `Effects/AddTurnEquipEffect.cs` | 116 | PVP |
| `Effects/ArmorPiercerEquipEffect.cs` | 63 | PVP |
| `Effects/AssimilateBloodEffect.cs` | 66 | PVP |
| `Effects/AssimilateDamageEffect.cs` | 67 | PVP |
| `Effects/AtomBombEquipEffect.cs` | 51 | PVP |
| `Effects/AvoidDamageEffect.cs` | 55 | PVP |
| `Effects/BasePlayerEffect.cs` | 45 | PVP |
| `Effects/ContinueReduceBlood.cs` | 63 | PVP |
| `Effects/ContinueReduceBloodEffect.cs` | 66 | PVP |
| `Effects/ContinueReduceBloodEquipEffect.cs` | 64 | PVP |
| `Effects/ContinueReduceDamageEffect.cs` | 55 | PVP |
| `Effects/ContinueReduceDamageEquipEffect.cs` | 64 | PVP |
| `Effects/ContinueReduceGreenBloodEffect.cs` | 69 | PVP |
| `Effects/DamageEffect.cs` | 45 | PVP |
| `Effects/EffectList.cs` | 169 | PVP |
| `Effects/FatalEffect.cs` | 111 | PVP |
| `Effects/GuardEffect.cs` | 45 | PVP |
| `Effects/HideEffect.cs` | 45 | PVP |
| `Effects/IceFronzeEffect.cs` | 45 | PVP |
| `Effects/IceFronzeEquipEffect.cs` | 54 | PVP |
| `Effects/InvinciblyEffect.cs` | 43 | PVP |
| `Effects/LockDirectionEffect.cs` | 45 | PVP |
| `Effects/LockDirectionEquipEffect.cs` | 64 | PVP |
| `Effects/MakeCriticalEffect.cs` | 63 | PVP |
| `Effects/NoHoleEffect.cs` | 47 | PVP |
| `Effects/NoHoleEquipEffect.cs` | 70 | PVP |
| `Effects/Phongan.cs` | 61 | PVP |
| `Effects/RecoverBloodEffect.cs` | 60 | PVP |
| `Effects/ReduceDamageEffect.cs` | 59 | PVP |
| `Effects/ReduceStrengthEffect.cs` | 58 | PVP |
| `Effects/ReduceStrengthEquipEffect.cs` | 64 | PVP |
| `Effects/ReflexDamageEquipEffect.cs` | 61 | PVP |
| `Effects/SealEffect.cs` | 45 | PVP |
| `Effects/SealEquipEffect.cs` | 64 | PVP |
| `ExerciseMgr.cs` | 335 | unused |
| `FightBufferInfo.cs` | 271 | PVP |
| `GameEventHandle.cs` | 4 | PVP |
| `IGamePlayer.cs` | 177 | PVP |
| `Living.cs` | 2296 | PVP (Beat/RangeAttack/MoveTo/Jump/Fly/PVEGame branches are PVE) |
| `LivingConfig.cs` | 352 | PVE |
| `LoadingFileInfo.cs` | 18 | PVE |
| `LuaMgr.cs` | 45 | unused |
| `MacroDropInfo.cs` | 17 | PVP-cond |
| `MapMgr.cs` | 351 | PVP (map load, GetMapIndex, GetMapRandomPos) |
| `MapPoint.cs` | 36 | PVP |
| `MissionInfoMgr.cs` | 69 | PVE |
| `NPCInfoMgr.cs` | 69 | PVE |
| `NpcStatementsMgr.cs` | 90 | PVE |
| `PVEGame.cs` | 2304 | PVE |
| `PVPGame.cs` | 902 | PVP |
| `PetEffects/AbstractPetEffect.cs` | 79 | PVP-cond (pets) |
| `PetEffects/BasePetEffect.cs` | 45 | PVP-cond (pets) |
| `PetEffects/PetEffectInfo.cs` | 359 | PVP-cond (pets) |
| `PetEffects/PetEffectList.cs` | 188 | PVP-cond (pets) |
| `PetMgr.cs` | 666 | PVP-cond (FindPetSkill/Element/Config/FightProperty; adopt/create pet = unused) |
| `Phy/Actions/ActionType.cs` | 26 | PVP |
| `Phy/Actions/BombAction.cs` | 31 | PVP |
| `Phy/Actions/PetAction.cs` | 31 | unused |
| `Phy/Actions/PetActionType.cs` | 20 | PVP |
| `Phy/Maps/Map.cs` | 604 | PVP |
| `Phy/Maps/Tile.cs` | 329 | PVP |
| `Phy/Maths/EulerVector.cs` | 43 | PVP |
| `Phy/Maths/PointHelper.cs` | 44 | PVP |
| `Phy/Object/Ball.cs` | 28 | PVE |
| `Phy/Object/Board.cs` | 112 | unused |
| `Phy/Object/BombObject.cs` | 183 | PVP |
| `Phy/Object/BombType.cs` | 11 | PVP |
| `Phy/Object/Box.cs` | 67 | PVP |
| `Phy/Object/CanShootInfo.cs` | 24 | unused |
| `Phy/Object/Layer.cs` | 20 | PVE |
| `Phy/Object/LayerTop.cs` | 12 | PVE |
| `Phy/Object/LivingCallBack.cs` | 4 | PVP |
| `Phy/Object/LivingCallBackHandle.cs` | 5 | PVP |
| `Phy/Object/LivingEventHandle.cs` | 4 | PVP |
| `Phy/Object/LivingTakedDamageEventHandle.cs` | 4 | PVP |
| `Phy/Object/PhysicalObj.cs` | 204 | PVP |
| `Phy/Object/Physics.cs` | 200 | PVP |
| `Phy/Object/Player.cs` | 2971 | PVP |
| `Phy/Object/PlayerEventHandle.cs` | 4 | PVP |
| `Phy/Object/PlayerMissionEventHandle.cs` | 6 | PVE |
| `Phy/Object/PlayerSecondWeaponEventHandle.cs` | 4 | PVP |
| `Phy/Object/SimpleBomb.cs` | 598 | PVP |
| `Phy/Object/SimpleBoss.cs` | 449 | PVE |
| `Phy/Object/SimpleNpc.cs` | 267 | PVE |
| `Phy/Object/SimpleWingBoss.cs` | 21 | PVE |
| `Phy/Object/TransmissionGate.cs` | 12 | PVE |
| `Phy/Object/TurnedLiving.cs` | 196 | PVP |
| `Phy/Object/TurnedLivingEventHandle.cs` | 4 | PVP |
| `PlayerConfig.cs` | 32 | PVP |
| `PropItemMgr.cs` | 182 | PVP (prop bag for PropUseCommand) |
| `Protocol/eFightPackageType.cs` | 55 | PVP |
| `PveInfoMgr.cs` | 125 | PVE |
| `Spells/FightingSpell/ABombSpell.cs` | 21 | PVP |
| `Spells/FightingSpell/AddAttackSpell.cs` | 55 | PVP |
| `Spells/FightingSpell/AddBallSpell.cs` | 37 | PVP |
| `Spells/FightingSpell/AddWoudSpell.cs` | 14 | PVP |
| `Spells/FightingSpell/AttackUpSpell.cs` | 14 | PVP |
| `Spells/FightingSpell/BreachDefenceSpell.cs` | 24 | PVP |
| `Spells/FightingSpell/NoHoleSpell.cs` | 22 | PVP |
| `Spells/FightingSpell/SealSpell.cs` | 22 | PVP |
| `Spells/FightingSpell/ShootStraightSpell.cs` | 23 | PVP |
| `Spells/ISpellHandler.cs` | 10 | PVP |
| `Spells/NormalSpell/AddLifeSpell.cs` | 43 | PVP |
| `Spells/NormalSpell/BeckonSpell.cs` | 13 | PVP |
| `Spells/NormalSpell/CarrySpell.cs` | 21 | PVP |
| `Spells/NormalSpell/FrostSpell.cs` | 21 | PVP |
| `Spells/NormalSpell/HideSpell.cs` | 39 | PVP |
| `Spells/NormalSpell/VaneSpell.cs` | 14 | PVP |
| `Spells/SpellAttibute.cs` | 14 | PVP |
| `Spells/SpellMgr.cs` | 70 | PVP |
| `Spells/eSpellType.cs` | 23 | PVP |
| `TickHelper.cs` | 14 | PVP |
| `WindMgr.cs` | 331 | PVP (wind id/pic table; vane PNGs cosmetic) |
| `eBattleRemoveMoneyType.cs` | 9 | PVP (enum) |
| `eEffectType.cs` | 54 | PVP (enum) |
| `eFightAchievementType.cs` | 13 | PVP (enum) |
| `eGameState.cs` | 20 | PVP (enum) |
| `eGameType.cs` | 33 | PVP (enum) |
| `eHardLevel.cs` | 11 | PVE |
| `eLevelLimits.cs` | 9 | PVE |
| `eLivingPictureType.cs` | 27 | unused |
| `eLivingType.cs` | 13 | PVP (enum) |
| `eMap.cs` | 9 | unused |
| `eMapType.cs` | 9 | PVP (enum) |
| `eMirariType.cs` | 24 | PVP (enum) |
| `ePackageType.cs` | 12 | PVP (enum) |
| `ePackageTypeLogic.cs` | 11 | PVP (enum) |
| `ePetEffectType.cs` | 408 | PVP (enum) |
| `eRoomType.cs` | 34 | PVP (enum) |
| `eTankCmdType.cs` | 129 | PVP (enum) |
| `eTeamType.cs` | 6 | PVP (enum) |
| `eWeaponType.cs` | 10 | PVP (enum) |
| `PetEffects/ContinueElement/*` (137 files) | 10449 | PVP-cond (pets) -- per-file list below |
| `PetEffects/Element/Actives/*` (176 files) | 12032 | PVP-cond (pets) -- per-file list below |
| `PetEffects/Element/Passives/*` (78 files) | 5153 | PVP-cond (pets) -- per-file list below |

**`PetEffects/ContinueElement/`** (137 files, 10449 lines): CE 56, CE1017 74, CE1021 72, CE1022 75, CE1023 75, CE1024 75, CE1025 76, CE1038 71, CE1040 75, CE1041 75, CE1042 74, CE1067 90, CE1068 90, CE1092 75, CE1093 75, CE1094 74, CE1095 74, CE1096 74, CE1097 74, CE1098 75, CE1099 74, CE1100 74, CE1101 75, CE1117 76, CE1136 68, CE1150 86, CE1151 86, CE1152 86, CE1153 76, CE1154 77, CE1155 79, CE1156 79, CE1161 64, CE1162 64, CE1170 86, CE1171 86, CE1172 81, CE1173 81, CE1174 69, CE1175 69, CE1176 86, CE1177 86, CE1178 75, CE1179 75, CE1180 75, CE1181 78, CE1182 79, CE1183 78, CE1184 69, CE1185 69, CE1186 71, CE1187 70, CE1194 75, CE1195 75, CE1196 75, CE1197 76, CE1198 76, CE1199 76, CE1201 86, CE1202 85, CE1203 85, CE1204 85, CE1205 85, CE1206 85, CE1207 85, CE1208 64, CE1209 64, CE1210 83, CE1211 82, CE1212 69, CE1213 69, CE1220 75, CE1221 74, CE1222 74, CE1228 84, CE1229 84, CE1230 68, CE1231 79, CE1235 68, CE1238 77, CE1239 78, CE1240 78, CE1243 81, CE1244 81, CE1246 80, CE1247 80, CE1248 79, CE1249 80, CE1250 80, CE1254 86, CE1255 86, CE1256 86, CE1257 75, CE1258 75, CE1259 73, CE1260 73, CE1266 65, CE1270 80, CE1271 80, CE1281 74, CE1282 75, CE1283 75, CE1287 72, CE1300 70, CE1301 70, CE1304 65, CE1305 65, CE1310 78, CE1331 75, CE1332 75, CE1333 75, CE1334 76, CE1335 75, CE1336 68, CE1337 68, CE1358 76, CE1359 75, CE1360 76, CE1361 84, CE1362 84, CE1363 84, CE1366 75, CE1367 76, CE1368 64, CE1369 71, CE1426 83, CE1432 74, CE1433 74, CE1439 76, CE1440 76, CE1441 75, CE1445 77, CE1446 77, CE1455 87, CE1456 87, CE1459 68, CE1460 69

**`PetEffects/Element/Actives/`** (176 files, 12032 lines): AE 62, AE1017 62, AE1021 62, AE1022 80, AE1023 80, AE1024 80, AE1025 80, AE1036 73, AE1038 63, AE1039 73, AE1040 62, AE1041 62, AE1042 62, AE1056 68, AE1057 68, AE1067 62, AE1068 62, AE1082 63, AE1092 67, AE1093 67, AE1094 67, AE1095 67, AE1096 67, AE1097 67, AE1098 67, AE1099 67, AE1100 68, AE1101 68, AE1117 62, AE1125 73, AE1126 73, AE1127 73, AE1133 73, AE1134 73, AE1136 62, AE1138 73, AE1150 71, AE1151 71, AE1152 71, AE1153 61, AE1154 61, AE1155 61, AE1156 61, AE1161 74, AE1162 74, AE1170 66, AE1171 66, AE1172 61, AE1173 61, AE1174 61, AE1175 61, AE1176 66, AE1177 66, AE1178 62, AE1179 62, AE1180 62, AE1181 89, AE1182 88, AE1183 88, AE1184 62, AE1185 62, AE1186 61, AE1187 61, AE1189 89, AE1194 61, AE1195 61, AE1196 61, AE1197 61, AE1198 62, AE1199 62, AE1201 70, AE1202 70, AE1203 70, AE1204 67, AE1205 67, AE1206 67, AE1207 67, AE1208 68, AE1209 68, AE1210 61, AE1211 61, AE1212 63, AE1213 63, AE1220 67, AE1221 67, AE1222 96, AE1224 69, AE1225 69, AE1226 69, AE1227 69, AE1228 61, AE1229 61, AE1230 62, AE1231 62, AE1238 62, AE1239 62, AE1240 62, AE1243 61, AE1244 61, AE1246 62, AE1247 62, AE1248 62, AE1249 62, AE1250 61, AE1254 70, AE1255 70, AE1256 70, AE1257 67, AE1258 68, AE1259 67, AE1260 66, AE1266 78, AE1267 79, AE1268 81, AE1269 81, AE1270 79, AE1271 79, AE1280 62, AE1281 61, AE1282 61, AE1283 61, AE1288 64, AE1310 62, AE1311 62, AE1323 72, AE1324 72, AE1328 73, AE1329 73, AE1330 73, AE1331 63, AE1332 63, AE1333 63, AE1334 63, AE1335 63, AE1336 63, AE1337 63, AE1339 81, AE1342 66, AE1343 66, AE1344 66, AE1345 66, AE1346 66, AE1347 66, AE1349 89, AE1350 87, AE1358 62, AE1359 62, AE1360 62, AE1361 62, AE1362 62, AE1363 62, AE1364 72, AE1365 72, AE1366 69, AE1367 68, AE1374 69, AE1375 69, AE1418 73, AE1419 73, AE1420 73, AE1421 77, AE1426 66, AE1427 66, AE1432 69, AE1433 66, AE1436 225, AE1439 62, AE1440 62, AE1441 62, AE1442 72, AE1443 74, AE1444 74, AE1445 62, AE1446 62, AE1455 61, AE1456 61

**`PetEffects/Element/Passives/`** (78 files, 5153 lines): PE 57, PE1074 64, PE1075 64, PE1078 65, PE1079 65, PE1107 64, PE1110 62, PE1122 66, PE1123 65, PE1124 65, PE1137 68, PE1139 65, PE1149 65, PE1163 65, PE1164 65, PE1165 64, PE1166 64, PE1190 64, PE1191 64, PE1192 69, PE1193 69, PE1200 61, PE1214 63, PE1215 63, PE1216 56, PE1217 57, PE1223 57, PE1236 70, PE1237 70, PE1241 63, PE1242 63, PE1253 57, PE1261 61, PE1262 61, PE1263 57, PE1264 69, PE1265 69, PE1278 70, PE1279 70, PE1300 70, PE1301 70, PE1304 70, PE1305 70, PE1306 64, PE1307 66, PE1322 62, PE1325 65, PE1326 65, PE1327 65, PE1340 79, PE1341 79, PE1351 58, PE1352 65, PE1355 81, PE1357 80, PE1368 68, PE1369 68, PE1372 77, PE1373 77, PE1376 64, PE1422 68, PE1423 68, PE1424 68, PE1425 68, PE1428 58, PE1429 58, PE1430 61, PE1431 61, PE1435 83, PE1438 66, PE1449 64, PE1450 64, PE1451 64, PE1452 64, PE1457 57, PE1459 78, PE1460 78, PE2438 66

**Totals by class (lines / files):** PVE: 6242 / 61; PVP: 20703 / 175; PVP-cond: 30104 / 404; both: 245 / 10; infra: 51 / 1; unused: 1045 / 21

Grand total: 58390 lines, 672 files.
