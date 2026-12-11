using System.Collections.Generic;
using Bussiness;
using Game.Base.Packets;
using Game.Logic;
using Game.Logic.Phy.Object;
using SqlDataProvider.Data;

namespace Game.Server.RingStation
{
    /// <summary>
    /// An ally bot in a dungeon (PvE) game: the room owner's "Đồng đội: N bot" button. It plays on the players' side
    /// in the Road's PVEGame (PlayerCharacter.IsAutoBot; PVEGame.NextTurn has it shoot at the NPCs, see
    /// BotCommand.PlayPveTurn). It is not a GamePlayer: nothing is sent to it, and every reward, quest, achievement,
    /// permission or database call on it does nothing.
    /// </summary>
    public class PveBotPlayer : IGamePlayer
    {
        private readonly PlayerInfo m_character;
        private readonly ItemInfo m_weapon;
        private readonly double m_baseAttack;
        private readonly double m_baseDefence;
        private readonly double m_baseBlood;

        public PveBotPlayer(PlayerInfo character, ItemInfo weapon, double baseAttack, double baseDefence, double baseBlood, int zoneId, string zoneName)
        {
            m_character = character;
            m_weapon = weapon;
            m_baseAttack = baseAttack;
            m_baseDefence = baseDefence;
            m_baseBlood = baseBlood;
            ZoneId = zoneId;
            ZoneName = zoneName;
        }

        public bool IsViewer { get; set; }
        public long AllWorldDameBoss => 0L;
        public bool CanUseProp { get; set; } = true;
        public bool CanX2Exp { get; set; }
        public bool CanX3Exp { get; set; }
        public List<int> EquipEffect { get; } = new List<int>();
        public List<BufferInfo> FightBuffs { get; } = new List<BufferInfo>();
        public List<int> CardBuff { get; } = new List<int>();
        public int GamePlayerId { get; set; }
        public ItemInfo Healstone => null;
        public ItemInfo MainWeapon => m_weapon;
        public UserMatchInfo MatchInfo { get; } = new UserMatchInfo();
        public UsersPetInfo Pet => null;
        public PlayerInfo PlayerCharacter => m_character;
        public string ProcessLabyrinthAward { get; set; } = "";
        public ItemInfo SecondWeapon => null;
        public int ServerID { get; set; }
        public long WorldbossBood => 0L;
        public int ZoneId { get; }
        public string ZoneName { get; }
        public double GPAddPlus { get; set; } = 1.0;
        public double OfferAddPlus { get; set; } = 1.0;
        public double GPApprenticeOnline { get; set; }
        public double GPApprenticeTeam { get; set; }
        public double GPSpouseTeam { get; set; }
        public bool IsAccountLimit { get; set; }
        public int CurrentEnemyId { get; set; }
        public int GameId { get; set; }

        public double GetBaseAttack() => m_baseAttack;
        public double GetBaseBlood() => m_baseBlood;
        public double GetBaseDefence() => m_baseDefence;

        // no rewards: gold, GP, items, offer ... are dropped
        public int AddGold(int value) => 0;
        public int AddGP(int gp) => 0;
        public int AddGiftToken(int value) => 0;
        public int AddMoney(int value) => 0;
        public int AddMoney(int value, bool igroneAll) => 0;
        public int AddOffer(int value) => 0;
        public int AddRichesOffer(int value) => 0;
        public int AddRobRiches(int value) => 0;
        public bool AddTemplate(ItemInfo cloneItem, eBageType bagType, int count, eGameView gameView) => true;
        public int AddEliteScore(int value) => 0;
        public int RemoveEliteScore(int value) => 0;
        public int AddDamageScores(int value) => 0;
        public int AddHonor(int value) => 0;
        public void AddPrestige(bool isWin, eRoomType roomType) { }
        public int RemoveGold(int value) => 0;
        public int RemoveGP(int gp) => 0;
        public int RemoveGiftToken(int value) => 0;
        public bool RemoveHealstone() => false;
        public int RemoveMedal(int value) => 0;
        public int RemoveMoney(int value) => 0;
        public int RemoveOffer(int value) => 0;

        public bool ClearFightBag() => true;
        public void ClearFightBuffOneMatch() { }
        public bool ClearTempBag() => true;
        public int ConsortiaFight(int consortiaWin, int consortiaLose, Dictionary<int, Player> players, eRoomType roomType, eGameType gameClass, int totalKillHealth, int count) => 0;
        public void Disconnect() { }
        public void UpdateRestCount() { }
        public void LogAddMoney(AddMoneyType masterType, AddMoneyType sonType, int userId, int moneys, int SpareMoney) { }

        // no quests, achievements or saves
        public void OnGameOver(AbstractGame game, bool isWin, int gainGP, bool isSpanArea, bool IsCouple, int blood, int playerCount) { }
        public void OnKillingBoss(AbstractGame game, NpcInfo npc, int damage) { }
        public void OnKillingLiving(AbstractGame game, int type, int id, bool isLiving, int demage) { }
        public void OnMissionOver(AbstractGame game, bool isWin, int MissionID, int TurnNum) { }
        public void SendConsortiaFight(int consortiaID, int riches, string msg) { }
        public bool SetPvePermission(int missionId, eHardLevel hardLevel) => true;
        public bool IsPvePermission(int missionId, eHardLevel hardLevel) => true;
        public bool SetFightLabPermission(int copyId, eHardLevel hardLevel, int missionId) => true;
        public bool IsFightLabPermission(int missionId, eHardLevel hardLevel) => true;
        public void UpdateBarrier(int barrier, string pic) { }
        public void UpdatePveResult(string type, int value, bool isWin) { }
        public void PVERewardNotice(string msg, int itemID, int templateID) { }
        public void AddLog(string type, string content) { }
        public bool UsePayBuff(BuffType type) => false;
        public void UpdateLabyrinth(int currentFloor, int m_missionInfoId, bool bigAward) { }
        public void OutLabyrinth(bool isWin) { }
        public void SendWinEliteChampion() { }
        public void ResetRoom(bool isWin, string parram) { }
        public void UpdatePublicPlayer(string tempStyle = "") { }

        // in-game items are used through Player.UseItem (the fight bag of a real player is not there)
        public bool UsePropItem(AbstractGame game, int bag, int place, int templateId, bool isLiving) => false;

        // nobody to send to
        public void SendHideMessage(string msg) { }
        public void SendInsufficientMoney(int type) { }
        public void SendMessage(string msg) { }
        public void SendTCP(GSPacketIn pkg) { }
    }
}
