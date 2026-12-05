using System;
using System.Collections.Generic;
using System.Linq;
using System.Numerics;
using System.Security.Cryptography;
using System.Text;
using Bussiness.Managers;
using Game.Base.Packets;
using Game.Logic;
using SqlDataProvider.Data;

namespace FightHarness
{
    /// <summary>
    /// Plays Road's side of the Road <-> Fighting protocol: logs in, creates the rooms, answers Fighting's requests
    /// and plays the battle like the Flash clients behind Road would. It only reads the packets Fighting sent and its
    /// own RNG (seeded from the script seed, never the shared Det.SharedRandom). Its inputs are recorded in the trace,
    /// so a replayer does not need the bot at all.
    /// </summary>
    public sealed class RoadBot
    {
        public const string LoginKey = "1,7road";

        private sealed class BotPlayer
        {
            public int UserId;
            public string Nick;
            public int Grade;
            public bool IsAutoBot;
            public int Conn;
            public BotRoom Room;
            public int GamePlayerId = -1;
            public bool HasSecondWeapon;
            public bool Left;
            public bool LoadSent;
            public bool TakeCardPlanned;
            public int TurnSerial;
            public int FightPowerShare;
            public string Describe;
        }

        private sealed class BotRoom
        {
            public int Orient;
            public int Conn;
            public bool IsAutoBot;
            public int NpcId;
            public int BotCount;
            public readonly List<BotPlayer> Players = new List<BotPlayer>();
            public int GameId = -1;
            public bool Started;
            public bool Stopped;
        }

        private sealed class LivingState
        {
            public int Id;
            public int Team;
            public int X;
            public int Y;
            public bool Living = true;
        }

        private readonly Harness m_h;
        private readonly Random m_rnd;
        private readonly int m_botSeed;
        private readonly int m_players;
        private readonly List<BotRoom> m_rooms = new List<BotRoom>();
        private readonly List<BotPlayer> m_all = new List<BotPlayer>();
        private readonly Dictionary<int, LivingState> m_livings = new Dictionary<int, LivingState>();
        private readonly SortedDictionary<int, List<Action>> m_timers = new SortedDictionary<int, List<Action>>();
        private readonly List<int> m_weapons;
        private readonly List<int> m_gems;
        private readonly List<int> m_secondWeapons;
        private readonly List<int> m_propsBag1;
        private int m_turnIndex;
        private int m_currentTurnLiving = -1;
        private int m_turnSerial;
        private bool m_exitDone;
        private int m_nextUserId = 10001;

        public int EndStep { get; private set; } = -1;
        public string EndReason { get; private set; } = "max_steps";
        public int MapId { get; private set; }
        public int GameId { get; private set; } = -1;
        public bool GameOverSeen { get; private set; }
        public bool GameStoppedSeen { get; private set; }

        public RoadBot(Harness h, int seed, int players)
        {
            m_h = h;
            m_players = players;
            m_botSeed = unchecked(seed * 7919 + 104729);
            m_rnd = new Random(m_botSeed);
            List<ItemTemplateInfo> all = ItemMgr.GetAllTemplates().OrderBy(t => t.TemplateID).ToList();
            m_weapons = all.Where(t => t.CategoryID == 7 && UsableWeapon(t.TemplateID)).Select(t => t.TemplateID).ToList();
            m_gems = all.Where(t => t.CategoryID == 11 && t.Property3 >= 1 && t.Property3 <= 26).Select(t => t.TemplateID).ToList();
            m_secondWeapons = all.Where(t => t.CategoryID == 17).Select(t => t.TemplateID).ToList();
            m_propsBag1 = all.Where(t => t.TemplateID >= 10001 && t.TemplateID <= 10008).Select(t => t.TemplateID).ToList();
            BuildRooms();
        }

        private static bool UsableWeapon(int templateId)
        {
            BallConfigInfo cfg = BallConfigMgr.FindBall(templateId);
            return cfg != null && BallMgr.FindBall(cfg.Common) != null && BallMgr.FindBall(cfg.Special) != null
                && BallMgr.FindBall(cfg.CommonAddWound) != null && BallMgr.FindBall(cfg.CommonMultiBall) != null;
        }

        private int R(int min, int max) => m_rnd.Next(min, max);

        private bool Chance(double p) => m_rnd.NextDouble() < p;

        private T Pick<T>(List<T> list) => list[m_rnd.Next(list.Count)];

        // ------------------------------------------------------------------ setup

        private void BuildRooms()
        {
            // players 2: 1 v 1; 4: 2 v 2 (two Road rooms matched by ProxyRoomMgr.PickUpRooms);
            // 3: a Road room of 2 asking for 1 AutoBot (NpcId > 0, BotCount 1), the bot room arrives on conn 1 after 88.
            int fightPower = R(3000, 30000);
            if (m_players == 3)
            {
                BotRoom red = NewRoom(1, 0, false, npcId: R(1, 10), botCount: 1);
                AddPlayers(red, 2, fightPower);
            }
            else
            {
                int perRoom = m_players / 2;
                BotRoom red = NewRoom(1, 0, false, 0, 0);
                AddPlayers(red, perRoom, fightPower);
                BotRoom blue = NewRoom(2, 0, false, 0, 0);
                AddPlayers(blue, perRoom, fightPower + fightPower * R(-4, 5) / 100);
            }
        }

        private BotRoom NewRoom(int orient, int conn, bool autoBot, int npcId, int botCount)
        {
            BotRoom r = new BotRoom { Orient = orient, Conn = conn, IsAutoBot = autoBot, NpcId = npcId, BotCount = botCount };
            m_rooms.Add(r);
            return r;
        }

        private void AddPlayers(BotRoom room, int count, int roomFightPower)
        {
            for (int i = 0; i < count; i++)
            {
                BotPlayer p = new BotPlayer
                {
                    UserId = m_nextUserId++,
                    IsAutoBot = room.IsAutoBot,
                    Conn = room.Conn,
                    Room = room,
                    Grade = Chance(0.15) ? R(3, 10) : R(10, 61),
                };
                p.Nick = (room.IsAutoBot ? "AutoBot" : "Bot") + p.UserId;
                p.Describe = "";
                room.Players.Add(p);
                m_all.Add(p);
                p.FightPowerShare = roomFightPower / count;
            }
        }

        /// <summary>Body of code 64 (ROOM_CREATE), field order of ServerClient.HandleGameRoomCreate.</summary>
        private GSPacketIn BuildRoomCreate(BotRoom room)
        {
            GSPacketIn pkg = new GSPacketIn(64);
            pkg.WriteInt(room.Orient);
            pkg.WriteInt((int)eRoomType.Match);
            pkg.WriteInt((int)eGameType.Free);
            pkg.WriteInt(0); // GuildId
            pkg.WriteInt(room.NpcId); // PickUpNpcId
            pkg.WriteBoolean(false); // StartWithNpc
            pkg.WriteBoolean(room.IsAutoBot);
            pkg.WriteBoolean(false); // isCrosszone
            pkg.WriteInt(room.BotCount);
            pkg.WriteInt(room.Players.Count);
            foreach (BotPlayer p in room.Players)
            {
                WritePlayer(pkg, p);
            }
            return pkg;
        }

        private void WritePlayer(GSPacketIn pkg, BotPlayer p)
        {
            int g = p.Grade;
            int attack = R(50, 100 + g * 40);
            int defence = R(50, 100 + g * 40);
            int agility = R(50, 100 + g * 40);
            int luck = R(50, 100 + g * 40);
            int hp = R(900, 2000) + g * R(40, 120);
            int weapon = Pick(m_weapons);
            int gold = Chance(0.2) ? Pick(m_weapons) : 0;
            int second = Chance(0.5) && m_secondWeapons.Count > 0 ? Pick(m_secondWeapons) : 0;
            p.HasSecondWeapon = second != 0;
            int gems = R(0, 5);
            List<int> effects = new List<int>();
            for (int i = 0; i < gems; i++)
            {
                effects.Add(Pick(m_gems));
            }
            p.Describe = "{\"user_id\":" + p.UserId + ",\"grade\":" + g + ",\"hp\":" + hp + ",\"weapon\":" + weapon + ",\"gold\":" + gold
                + ",\"second\":" + second + ",\"gems\":[" + string.Join(",", effects) + "],\"autobot\":" + Json.Bool(p.IsAutoBot) + "}";

            pkg.WriteInt(p.UserId);
            pkg.WriteString(p.IsAutoBot ? "" : "user" + p.UserId);
            pkg.WriteBoolean(false); // IsViewer
            pkg.WriteInt(4); // ZoneId
            pkg.WriteString("Zone 4");
            pkg.WriteInt(0); // CurrentEnemyId
            pkg.WriteString(p.Nick);
            pkg.WriteBoolean(Chance(0.5)); // Sex
            pkg.WriteInt(1111111111); // Hide
            pkg.WriteString("1101,2101,3101,4101,5101,6101,7001,13101,15001,16000"); // Style
            pkg.WriteString(",,,,,,,,,"); // Colors
            pkg.WriteString(""); // Skin
            pkg.WriteInt(R(0, 5000)); // Offer
            pkg.WriteInt(g * 1000); // GP
            pkg.WriteInt(g); // Grade
            pkg.WriteInt(R(0, 1000)); // Repute
            pkg.WriteInt(0); // ConsortiaID
            pkg.WriteString(""); // ConsortiaName
            pkg.WriteInt(0); // ConsortiaLevel
            pkg.WriteInt(0); // ConsortiaRepute
            pkg.WriteBoolean(false); // IsShowConsortia
            pkg.WriteInt(0); // badgeID
            pkg.WriteString(""); // Honor
            pkg.WriteInt(p.IsAutoBot ? 0 : R(0, 500)); // AchievementPoint
            pkg.WriteString(""); // WeaklessGuildProgressStr
            pkg.WriteInt(0); // MoneyPlus
            pkg.WriteInt(p.IsAutoBot ? 0 : p.FightPowerShare); // FightPower
            pkg.WriteInt(0); // Nimbus
            pkg.WriteInt(0); // apprenticeshipState
            pkg.WriteInt(0); // masterID
            pkg.WriteString(""); // masterOrApprentices
            pkg.WriteInt(R(0, 500)); // Win
            pkg.WriteInt(R(500, 1000)); // Total
            pkg.WriteInt(attack);
            pkg.WriteInt(defence);
            pkg.WriteInt(agility);
            pkg.WriteInt(luck);
            pkg.WriteInt(hp);
            pkg.WriteDouble(100 + g * 8 + m_rnd.NextDouble() * 200); // BaseAttack
            pkg.WriteDouble(100 + g * 8 + m_rnd.NextDouble() * 200); // BaseDefence
            pkg.WriteDouble(1000 + g * 20 + m_rnd.NextDouble() * 500); // BaseAgility
            pkg.WriteDouble(hp); // BaseBlood
            pkg.WriteInt(weapon);
            pkg.WriteInt(R(0, 13)); // StrengthenLevel
            pkg.WriteInt(gold);
            if (gold != 0)
            {
                // Gold upgrade bought some days before epoch0, valid for some days: valid or expired at Det.Now.
                pkg.WriteDateTime(Harness.Epoch0.AddDays(-R(0, 30)).AddHours(-R(0, 24)));
                pkg.WriteInt(R(0, 31));
            }
            pkg.WriteBoolean(true); // CanUseProp
            pkg.WriteInt(second);
            pkg.WriteInt(second != 0 ? R(0, 11) : 0);
            pkg.WriteInt(0); // Healstone
            pkg.WriteInt(0); // HealstoneCount
            pkg.WriteDouble(1.0); // GPAddPlus
            pkg.WriteDouble(1.0); // OfferAddPlus
            pkg.WriteDouble(0.0); // GPApprenticeOnline
            pkg.WriteDouble(0.0); // GPApprenticeTeam
            pkg.WriteDouble(0.0); // GPSpouseTeam
            pkg.WriteInt(4); // ServerID (discarded)
            int buffers = p.IsAutoBot ? 0 : R(0, 3);
            pkg.WriteInt(buffers);
            for (int i = 0; i < buffers; i++)
            {
                pkg.WriteInt(R(1, 16)); // Type
                pkg.WriteBoolean(true); // IsExist
                pkg.WriteDateTime(Harness.Epoch0.AddDays(-1));
                pkg.WriteInt(7); // ValidDate
                pkg.WriteInt(R(1, 100)); // Value
            }
            pkg.WriteInt(effects.Count);
            foreach (int e in effects)
            {
                pkg.WriteInt(e);
            }
            pkg.WriteInt(0); // fight buffs
            pkg.WriteByte((byte)R(0, 3)); // typeVIP
            pkg.WriteInt(R(0, 11)); // VIPLevel
            pkg.WriteDateTime(Harness.Epoch0.AddDays(30));
            pkg.WriteBoolean(false); // DailyLeagueFirst
            pkg.WriteInt(0); // DailyLeagueLastScore
            pkg.WriteBoolean(false); // no pet (a pet makes game creation fail in Fighting)
            pkg.WriteInt(0); // card buffs
        }

        public string DescribeJson()
        {
            StringBuilder sb = new StringBuilder();
            sb.Append("{\"bot_seed\":").Append(m_botSeed).Append(",\"rooms\":[");
            for (int i = 0; i < m_rooms.Count; i++)
            {
                BotRoom r = m_rooms[i];
                if (i > 0)
                {
                    sb.Append(',');
                }
                sb.Append("{\"orient\":").Append(r.Orient).Append(",\"conn\":").Append(r.Conn).Append(",\"autobot\":").Append(Json.Bool(r.IsAutoBot))
                    .Append(",\"npc_id\":").Append(r.NpcId).Append(",\"game_id\":").Append(r.GameId).Append(",\"players\":[")
                    .Append(string.Join(",", r.Players.Select(p => p.Describe))).Append("]}");
            }
            sb.Append("]}");
            return sb.ToString();
        }

        // ------------------------------------------------------------------ sending

        private void Send(int step, int conn, GSPacketIn pkg)
        {
            pkg.WriteHeader();
            byte[] bytes = new byte[pkg.Length];
            Array.Copy(pkg.Buffer, bytes, pkg.Length);
            m_h.Schedule(step, conn, bytes);
        }

        /// <summary>A Flash client game command (code 91), wrapped like Road's FightServerConnector.SendToGame (code 2).</summary>
        private void SendGameCmd(int step, BotPlayer p, GSPacketIn inner)
        {
            if (p.Room.GameId < 0)
            {
                return;
            }
            inner.ClientID = p.UserId;
            inner.Parameter1 = p.GamePlayerId; // Road overwrites Parameter1 with the player's GamePlayerId
            GSPacketIn outer = new GSPacketIn(2, p.Room.GameId);
            outer.WritePacket(inner);
            Send(step, p.Conn, outer);
        }

        private static GSPacketIn Cmd(eTankCmdType type)
        {
            GSPacketIn pkg = new GSPacketIn(91);
            pkg.WriteByte((byte)type);
            return pkg;
        }

        private void At(int step, Action a)
        {
            if (!m_timers.TryGetValue(step, out List<Action> list))
            {
                list = new List<Action>();
                m_timers.Add(step, list);
            }
            list.Add(a);
        }

        /// <summary>RSA PKCS#1 v1.5 encryption of the login key with bot-RNG padding (Road uses random padding).</summary>
        private byte[] EncryptLogin(byte[] modulus, byte[] exponent)
        {
            byte[] msg = Encoding.UTF8.GetBytes(LoginKey);
            int k = modulus.Length;
            byte[] em = new byte[k];
            em[0] = 0;
            em[1] = 2;
            int psLen = k - 3 - msg.Length;
            for (int i = 0; i < psLen; i++)
            {
                em[2 + i] = (byte)R(1, 256);
            }
            em[2 + psLen] = 0;
            Array.Copy(msg, 0, em, 3 + psLen, msg.Length);
            BigInteger m = new BigInteger(em, isUnsigned: true, isBigEndian: true);
            BigInteger n = new BigInteger(modulus, isUnsigned: true, isBigEndian: true);
            BigInteger e = new BigInteger(exponent, isUnsigned: true, isBigEndian: true);
            byte[] c = BigInteger.ModPow(m, e, n).ToByteArray(isUnsigned: true, isBigEndian: true);
            byte[] result = new byte[k];
            Array.Copy(c, 0, result, k - c.Length, c.Length);
            return result;
        }

        // ------------------------------------------------------------------ reacting to Fighting's output

        public void OnStepEnd(int step, List<(int conn, byte[] bytes)> outputs)
        {
            foreach ((int conn, byte[] bytes) in outputs)
            {
                OnOutput(step, conn, PacketView.Parse(bytes));
            }
            if (m_timers.TryGetValue(step, out List<Action> due))
            {
                m_timers.Remove(step);
                foreach (Action a in due)
                {
                    a();
                }
            }
            if (EndStep < 0)
            {
                List<BotRoom> playing = m_rooms.Where(r => r.Started).ToList();
                if (playing.Count > 0 && playing.All(r => r.Stopped))
                {
                    // 68 seen for every room: let ClearRooms (every 250 ms) send its 65s, then stop.
                    EndStep = step + 100;
                    EndReason = "game_stopped";
                }
            }
        }

        private BotRoom RoomOf(int conn, int orient) => m_rooms.FirstOrDefault(r => r.Conn == conn && r.Orient == orient);

        private BotPlayer PlayerByUser(int userId) => m_all.FirstOrDefault(p => p.UserId == userId);

        private void OnOutput(int step, int conn, PacketView v)
        {
            switch (v.Code)
            {
                case 0: // RSA key: log in on the next step; Road then creates its rooms.
                {
                    GSPacketIn p = v.Packet;
                    byte[] modulus = p.ReadBytes(128);
                    byte[] exponent = p.ReadBytes();
                    GSPacketIn login = new GSPacketIn(1);
                    login.Write(EncryptLogin(modulus, exponent));
                    Send(step + 1, conn, login);
                    if (conn == 0)
                    {
                        int at = step + 2;
                        foreach (BotRoom r in m_rooms.Where(r => r.Conn == 0))
                        {
                            Send(at++, 0, BuildRoomCreate(r));
                        }
                    }
                    break;
                }
                case 33: // SEND_GAME_PLAYER_ID: P1 user id, P2 GamePlayerId
                {
                    BotPlayer p = PlayerByUser(v.P1);
                    if (p != null)
                    {
                        p.GamePlayerId = v.P2;
                    }
                    break;
                }
                case 66: // ROOM_START_GAME: P1 orient room, P2 game id
                {
                    BotRoom r = RoomOf(conn, v.P1);
                    if (r != null)
                    {
                        r.GameId = v.P2;
                        r.Started = true;
                        GameId = v.P2;
                    }
                    break;
                }
                case 68: // ROOM_STOP_GAME
                {
                    BotRoom r = RoomOf(conn, v.P1);
                    if (r != null)
                    {
                        r.Stopped = true;
                        GameStoppedSeen = true;
                    }
                    break;
                }
                case 88: // FIGHT_NPC: Road's RingStationMgr creates the AutoBot room on its own connection.
                {
                    GSPacketIn p = v.Packet;
                    p.ReadInt(); // RoomType
                    p.ReadInt(); // GameType
                    int npcId = p.ReadInt();
                    int count = p.ReadInt();
                    BotRoom bot = NewRoom(101 + m_rooms.Count(r => r.IsAutoBot), 1, true, npcId, 0);
                    AddPlayers(bot, count, 0);
                    Send(step + R(2, 10), 1, BuildRoomCreate(bot));
                    break;
                }
                case 36: // PLAYER_USE_PROP_INGAME: Road checks the bag and answers (the RingStation connector does not).
                {
                    if (conn != 0)
                    {
                        break;
                    }
                    BotPlayer p = PlayerByUser(v.ClientId);
                    if (p == null || p.Room.GameId < 0)
                    {
                        break;
                    }
                    int templateId = v.Packet.ReadInt();
                    GSPacketIn reply = new GSPacketIn(36, p.Room.GameId);
                    reply.Parameter1 = p.GamePlayerId;
                    reply.Parameter2 = templateId;
                    reply.WriteBoolean(Chance(0.8));
                    Send(step + R(1, 4), 0, reply);
                    break;
                }
                case 67: // SEND_TO_ROOM: deliver to the room's players like BattleServer.SendToRoom
                {
                    BotRoom r = RoomOf(conn, v.ClientId);
                    if (r == null || v.Inner == null)
                    {
                        break;
                    }
                    foreach (BotPlayer p in r.Players.ToList())
                    {
                        if (v.P1 != 0 && p.UserId == v.P1 && p.GamePlayerId == v.P2)
                        {
                            continue;
                        }
                        OnClientPacket(step, p, v.Inner);
                    }
                    break;
                }
                case 32: // SEND_TO_USER
                {
                    BotPlayer p = PlayerByUser(v.ClientId);
                    if (p != null && v.Inner != null)
                    {
                        OnClientPacket(step, p, v.Inner);
                    }
                    break;
                }
            }
        }

        /// <summary>A packet that reaches one Flash client (or RingStation virtual player).</summary>
        private void OnClientPacket(int step, BotPlayer p, PacketView v)
        {
            if (v.Code != 91 || v.Sub < 0 || p.Left)
            {
                return;
            }
            GSPacketIn pkg = v.Packet;
            pkg.Offset = 21;
            switch (v.Sub)
            {
                case 103: // GAME_LOAD (start loading): report progress
                {
                    pkg.ReadInt(); // max time
                    MapId = pkg.ReadInt();
                    if (p.LoadSent)
                    {
                        break;
                    }
                    p.LoadSent = true;
                    int t = step + R(5, 60);
                    if (!p.IsAutoBot && Chance(0.5))
                    {
                        GSPacketIn half = Cmd(eTankCmdType.LOAD);
                        half.WriteInt(R(10, 90));
                        SendGameCmd(t, p, half);
                        t += R(5, 60);
                    }
                    GSPacketIn done = Cmd(eTankCmdType.LOAD);
                    done.WriteInt(100);
                    SendGameCmd(t, p, done);
                    break;
                }
                case 99: // START_GAME: positions and teams
                {
                    int n = pkg.ReadInt();
                    for (int i = 0; i < n; i++)
                    {
                        LivingState s = Living(pkg.ReadInt());
                        s.X = pkg.ReadInt();
                        s.Y = pkg.ReadInt();
                        pkg.ReadInt(); // direction
                        pkg.ReadInt(); // blood
                        pkg.ReadInt(); // max blood
                        s.Team = pkg.ReadInt();
                        pkg.ReadInt(); // refinery
                        pkg.ReadInt(); // 50
                        pkg.ReadInt(); // dander
                        int buffs = pkg.ReadInt();
                        for (int b = 0; b < buffs; b++)
                        {
                            pkg.ReadInt();
                            pkg.ReadInt();
                        }
                        pkg.ReadInt();
                        pkg.ReadBoolean();
                        pkg.ReadBoolean();
                        pkg.ReadBoolean();
                        pkg.ReadBoolean();
                        pkg.ReadInt();
                    }
                    break;
                }
                case 6: // TURN
                {
                    int livingId = v.P1;
                    pkg.ReadBoolean();
                    pkg.ReadByte();
                    pkg.ReadByte();
                    pkg.ReadByte();
                    pkg.ReadBoolean();
                    pkg.ReadInt(); // turn time
                    int boxes = pkg.ReadInt();
                    for (int i = 0; i < boxes; i++)
                    {
                        pkg.ReadInt();
                        pkg.ReadInt();
                        pkg.ReadInt();
                        pkg.ReadInt();
                    }
                    int n = pkg.ReadInt();
                    for (int i = 0; i < n; i++)
                    {
                        LivingState s = Living(pkg.ReadInt());
                        s.Living = pkg.ReadBoolean();
                        s.X = pkg.ReadInt();
                        s.Y = pkg.ReadInt();
                        pkg.ReadInt(); // blood
                        pkg.ReadBoolean();
                        pkg.ReadInt(); // energy
                        pkg.ReadInt(); // psychic
                        pkg.ReadInt(); // dander
                        pkg.ReadInt();
                        pkg.ReadInt();
                        pkg.ReadInt(); // shoot count
                        pkg.ReadInt(); // fly count
                    }
                    int turnIndex = pkg.ReadInt();
                    if (turnIndex != m_turnIndex || livingId != m_currentTurnLiving)
                    {
                        m_turnIndex = turnIndex;
                        m_currentTurnLiving = livingId;
                        m_turnSerial++;
                    }
                    if (livingId == p.GamePlayerId)
                    {
                        if (p.IsAutoBot)
                        {
                            PlanAutoBotTurn(step, p);
                        }
                        else
                        {
                            PlanTurn(step, p);
                        }
                    }
                    break;
                }
                case 100: // GAME_OVER
                {
                    GameOverSeen = true;
                    if (!p.IsAutoBot && !p.TakeCardPlanned && Chance(0.6))
                    {
                        p.TakeCardPlanned = true;
                        GSPacketIn take = Cmd(eTankCmdType.TAKE_CARD);
                        take.WriteByte((byte)R(0, 9));
                        SendGameCmd(step + R(10, 300), p, take);
                    }
                    break;
                }
            }
        }

        private LivingState Living(int id)
        {
            if (!m_livings.TryGetValue(id, out LivingState s))
            {
                s = new LivingState { Id = id };
                m_livings.Add(id, s);
            }
            return s;
        }

        private void PlanAutoBotTurn(int step, BotPlayer p)
        {
            // RingStation's VirtualGamePlayer answers its turn with BOT_COMMAND; the engine aims and fires.
            SendGameCmd(step + R(10, 60), p, Cmd(eTankCmdType.BOT_COMMAND));
        }

        private void PlanTurn(int step, BotPlayer p)
        {
            int serial = m_turnSerial;
            p.TurnSerial = serial;
            LivingState me = Living(p.GamePlayerId);
            int t = step + R(5, 50);
            int humansLeft = m_all.Count(x => !x.IsAutoBot && !x.Left);
            if (!m_exitDone && humansLeft > 1 && Chance(0.03))
            {
                // The player closes the client mid-game: Road's BaseRoom.RemovePlayer sends 83.
                m_exitDone = true;
                p.Left = true;
                GSPacketIn exit = new GSPacketIn(83, p.Room.GameId);
                exit.Parameter1 = p.GamePlayerId;
                Send(t, p.Conn, exit);
                return;
            }
            if (Chance(0.05))
            {
                // In-game chat goes through Road's SceneChatHandler -> code 19.
                GSPacketIn chat = new GSPacketIn(19, p.Room.GameId);
                chat.WriteInt(p.GamePlayerId);
                chat.WriteBoolean(Chance(0.3));
                chat.WriteString("gg " + R(0, 1000));
                Send(t, p.Conn, chat);
                t += R(1, 10);
            }
            if (Chance(0.05))
            {
                return; // idle: the turn times out (WaitLivingAttackingAction)
            }
            if (Chance(0.08))
            {
                GSPacketIn skip = Cmd(eTankCmdType.SKIPNEXT);
                skip.WriteByte(100);
                SendGameCmd(t, p, skip);
                return;
            }
            int enemyX = EnemyX(me);
            int dir = enemyX >= me.X ? 1 : -1;
            if (Chance(0.3))
            {
                GSPacketIn d = Cmd(eTankCmdType.DIRECTION);
                d.WriteInt(Chance(0.8) ? dir : -dir);
                SendGameCmd(t, p, d);
                t += R(2, 15);
            }
            int x = me.X;
            int y = me.Y;
            if (Chance(0.4))
            {
                x = me.X + R(-80, 81);
                GSPacketIn move = Cmd(eTankCmdType.MOVESTART);
                move.WriteBoolean(false); // recording
                move.WriteByte(0); // type: walk
                move.WriteInt(x);
                move.WriteInt(y);
                move.WriteByte((byte)(x >= me.X ? 1 : 255));
                move.WriteBoolean(true); // isLiving
                move.WriteShort((short)m_turnIndex);
                SendGameCmd(t, p, move);
                t += R(10, 60);
                SendGameCmd(t, p, Cmd(eTankCmdType.MOVESTOP));
                t += R(2, 10);
            }
            if (Chance(0.4) && m_propsBag1.Count > 0)
            {
                int props = R(1, 4);
                for (int i = 0; i < props; i++)
                {
                    GSPacketIn prop = Cmd(eTankCmdType.PROP);
                    prop.WriteByte(1); // bag: fight props
                    prop.WriteInt(R(0, 8)); // place
                    prop.WriteInt(Pick(m_propsBag1));
                    SendGameCmd(t, p, prop);
                    t += R(5, 40);
                }
            }
            if (Chance(0.15))
            {
                GSPacketIn stunt = Cmd(eTankCmdType.STUNT);
                stunt.WriteInt(0);
                SendGameCmd(t, p, stunt);
                t += R(2, 20);
            }
            if (Chance(0.05))
            {
                SendGameCmd(t, p, Cmd(eTankCmdType.AIRPLANE));
                t += R(2, 20);
            }
            if (p.HasSecondWeapon && Chance(0.1))
            {
                SendGameCmd(t, p, Cmd(eTankCmdType.USE_DEPUTY_WEAPON));
                t += R(2, 20);
            }
            Fire(t, p, x, y, dir);
            // More shots (e.g. after "+2 attack") while the turn is still ours: fire again later.
            int again = t + R(120, 250);
            At(again, () => RefireIfStillTurn(again, p, serial, 2));
        }

        private void RefireIfStillTurn(int step, BotPlayer p, int serial, int left)
        {
            if (left <= 0 || p.Left || m_turnSerial != serial || m_currentTurnLiving != p.GamePlayerId || GameOverSeen)
            {
                return;
            }
            LivingState me = Living(p.GamePlayerId);
            int dir = EnemyX(me) >= me.X ? 1 : -1;
            Fire(step + 1, p, me.X, me.Y, dir);
            int again = step + R(120, 250);
            At(again, () => RefireIfStillTurn(again, p, serial, left - 1));
        }

        private void Fire(int t, BotPlayer p, int x, int y, int dir)
        {
            GSPacketIn tag = Cmd(eTankCmdType.FIRE_TAG);
            tag.WriteBoolean(true);
            tag.WriteByte((byte)R(1, 21)); // aim time
            SendGameCmd(t, p, tag);
            t += R(10, 80);
            int angle = Chance(0.1) ? R(0, 360) : (dir > 0 ? R(15, 80) : 180 - R(15, 80));
            GSPacketIn fire = Cmd(eTankCmdType.FIRE);
            fire.WriteInt(x);
            fire.WriteInt(y);
            fire.WriteInt(R(200, 2001)); // force
            fire.WriteInt(angle);
            SendGameCmd(t, p, fire);
        }

        private int EnemyX(LivingState me)
        {
            int best = me.X;
            int bestDist = int.MaxValue;
            foreach (LivingState s in m_livings.Values.OrderBy(s => s.Id))
            {
                if (s.Team != me.Team && s.Living && Math.Abs(s.X - me.X) < bestDist)
                {
                    bestDist = Math.Abs(s.X - me.X);
                    best = s.X;
                }
            }
            return best;
        }
    }
}
