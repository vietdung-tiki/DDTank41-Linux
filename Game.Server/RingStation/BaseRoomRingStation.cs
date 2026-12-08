using System.Collections.Generic;
using System.Timers;
using Game.Base;
using Game.Base.Packets;
using Game.Logic;
using Game.Server.RingStation.Battle;

namespace Game.Server.RingStation
{
    public class BaseRoomRingStation
    {
        private List<VirtualGamePlayer> m_places;
        public RingStationBattleServer BattleServer;
        public int RoomId;
        public int PickUpNpcId;
        public bool IsAutoBot;
        public bool IsFreedom;

        public BaseRoomRingStation(int roomId)
        {
            RoomId = roomId;
            m_places = new List<VirtualGamePlayer>();
        }

        public bool AddPlayer(VirtualGamePlayer player)
        {
            lock (m_places)
            {
                player.CurRoom = this;
                m_places.Add(player);
            }

            return true;
        }

        private AbstractGame m_game;

        public AbstractGame Game
        {
            get { return m_game; }
        }

        public int RoomType { get; set; }
        public int GameType { get; set; }
        public int GuildId { get; set; }

        internal List<VirtualGamePlayer> GetPlayers()
        {
            return m_places;
        }

        public void SendToAll(GSPacketIn pkg)
        {
            SendToAll(pkg, null);
        }

        public void SendToAll(GSPacketIn pkg, VirtualGamePlayer except)
        {
            lock (m_places)
            {
                foreach (VirtualGamePlayer p in m_places)
                {
                    if (p != null && p != except)
                    {
                        p.ProcessPacket(pkg);
                        pkg.ClearOffset();
                    }
                }
            }
        }

        /// <summary>Packets the bots send before the fight server told this room its game (66).</summary>
        private readonly List<GSPacketIn> m_early = new List<GSPacketIn>();

        /// <summary>
        /// The fight server starts loading (GAME_LOAD) before it sends this room its game (66), and the bots
        /// answer GAME_LOAD at once: an answer sent while m_game is still null is kept and sent by StartGame,
        /// or the bot stays at loading 0 and the match ends with no damage.
        /// </summary>
        internal void SendTCP(GSPacketIn pkg)
        {
            AbstractGame game;
            lock (m_early)
            {
                game = m_game;
                if (game == null)
                {
                    m_early.Add(pkg);
                    return;
                }
            }
            BattleServer.Server.SendToGame(game.Id, pkg);
        }

        Timer addrom = new Timer();

        public void RemovePlayer(VirtualGamePlayer player)
        {
            //Console.WriteLine("NickName: {0}", player.NickName);
            if (BattleServer != null)
            {
                if (m_game != null)
                {
                    BattleServer.Server.SendPlayerDisconnet(Game.Id, player.GamePlayerId, RoomId);
                    BattleServer.Server.SendRemoveRoom(this);
                }

                IsPlaying = false;
            }

            if (Game != null)
            {
                Game.Stop();
            }

            RingStationMgr.RemovePlayer(player.ID);
        }

        public void StartGame(AbstractGame game)
        {
            List<GSPacketIn> early;
            lock (m_early)
            {
                m_game = game;
                early = new List<GSPacketIn>(m_early);
                m_early.Clear();
            }
            foreach (GSPacketIn pkg in early)
            {
                BattleServer.Server.SendToGame(game.Id, pkg);
            }
        }

        public bool IsPlaying { get; set; }
    }
}