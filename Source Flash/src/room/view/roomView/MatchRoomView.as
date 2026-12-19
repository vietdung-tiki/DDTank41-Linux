package room.view.roomView
{
   import LimitAward.LimitAwardButton;
   import calendar.CalendarManager;
   import com.pickgliss.events.FrameEvent;
   import com.pickgliss.ui.AlertManager;
   import com.pickgliss.ui.ComponentFactory;
   import com.pickgliss.ui.LayerManager;
   import com.pickgliss.ui.controls.SelectedButton;
   import com.pickgliss.ui.controls.alert.BaseAlerFrame;
   import com.pickgliss.ui.controls.container.SimpleTileList;
   import com.pickgliss.ui.image.Scale9CornerImage;
   import com.pickgliss.ui.vo.AlertInfo;
   import com.pickgliss.utils.ObjectUtils;
   import ddt.events.CrazyTankSocketEvent;
   import ddt.events.RoomEvent;
   import ddt.manager.BossBoxManager;
   import ddt.manager.ChatManager;
   import ddt.manager.GameInSocketOut;
   import ddt.manager.LanguageMgr;
   import ddt.manager.MessageTipManager;
   import ddt.manager.PlayerManager;
   import ddt.manager.QueueManager;
   import ddt.manager.SocketManager;
   import ddt.manager.SoundManager;
   import ddt.utils.PositionUtils;
   import ddt.view.bossbox.SmallBoxButton;
   import ddt.view.chat.ChatData;
   import ddt.view.chat.ChatInputView;
   import eliteGame.EliteGameController;
   import eliteGame.EliteGameEvent;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.events.TimerEvent;
   import flash.display.Sprite;
   import flash.text.TextField;
   import flash.text.TextFieldAutoSize;
   import flash.text.TextFormat;
   import flash.geom.Point;
   import flash.utils.Timer;
   import room.RoomManager;
   import room.model.RoomInfo;
   import room.model.RoomPlayer;
   import room.view.RoomPlayerItem;
   import room.view.bigMapInfoPanel.MatchRoomBigMapInfoPanel;
   import room.view.smallMapInfoPanel.MatchRoomSmallMapInfoPanel;
   import trainer.controller.WeakGuildManager;
   import trainer.data.ArrowType;
   import trainer.data.Step;
   import trainer.view.NewHandContainer;
   import trainer.view.VaneTipView;
   import league.manager.LeagueManager;
   import com.pickgliss.ui.text.FilterFrameText;
   
   public class MatchRoomView extends BaseRoomView
   {
      
      private static const MATCH_NPC:int = 40;
      
      private static const BOTH_MODE_ALERT_TIME:int = 60;
      
      private static const DISABLE_RETURN:int = 20;
      
      private static const MATCH_NPC_ENABLE:Boolean = false;
       
      
      private var _bigMapInfoPanel:MatchRoomBigMapInfoPanel;
      
      private var _smallMapInfoPanel:MatchRoomSmallMapInfoPanel;
      
      private var _rightBg:Scale9CornerImage;
      
      private var _playerItemContainer:SimpleTileList;
      
      private var _crossZoneBtn:SelectedButton;
      
      private var _boxButton:SmallBoxButton;
      
      private var _limitAwardButton:LimitAwardButton;
      
      private var _timerII:Timer;
      
      private var _alert1:BaseAlerFrame;
      
      private var _alert2:BaseAlerFrame;
	  
	  private var _leagueTxt:FilterFrameText;
      
      /** "Đấu với: N bot": how many bots to fight when matchmaking falls back to bots (GameInSocketOut.matchBotCount). */
      private var _botBtn:Sprite;
      
      private var _botTxt:TextField;
      
      /** "Đồng đội: N bot": bots on the room's own side (GameInSocketOut.matchAllyBotCount). */
      private var _allyBtn:Sprite;
      
      private var _allyTxt:TextField;
      
      private var _botBtnEnabled:Boolean;
      
      public function MatchRoomView(param1:RoomInfo)
      {
         this._timerII = new Timer(1000);
         super(param1);
      }
      
      override protected function initEvents() : void
      {
         super.initEvents();
         SocketManager.Instance.removeEventListener(CrazyTankSocketEvent.FIGHT_NPC,this.__onFightNpc);
         _info.addEventListener(RoomEvent.ALLOW_CROSS_CHANGE,this.__crossZoneChangeHandler);
         this._bigMapInfoPanel.addEventListener(RoomEvent.TWEENTY_SEC,this.__onTweentySec);
         this._crossZoneBtn.addEventListener(MouseEvent.CLICK,this.__crossZoneClick);
         this._botBtn.addEventListener(MouseEvent.CLICK,this.__botClick);
         this._allyBtn.addEventListener(MouseEvent.CLICK,this.__allyClick);
         this._timerII.addEventListener(TimerEvent.TIMER,this.__onTimer);
         addEventListener(Event.ADDED_TO_STAGE,this.__loadWeakGuild);
         EliteGameController.Instance.addEventListener(EliteGameEvent.READY_TIME_OVER,this.__eliteTimeHandler);
      }
      
      protected function __eliteTimeHandler(param1:EliteGameEvent) : void
      {
         __startClick(null);
      }
      
      override protected function removeEvents() : void
      {
         super.removeEvents();
         SocketManager.Instance.removeEventListener(CrazyTankSocketEvent.FIGHT_NPC,this.__onFightNpc);
         _info.removeEventListener(RoomEvent.ALLOW_CROSS_CHANGE,this.__crossZoneChangeHandler);
         this._bigMapInfoPanel.removeEventListener(RoomEvent.TWEENTY_SEC,this.__onTweentySec);
         this._crossZoneBtn.removeEventListener(MouseEvent.CLICK,this.__crossZoneClick);
         this._botBtn.removeEventListener(MouseEvent.CLICK,this.__botClick);
         this._allyBtn.removeEventListener(MouseEvent.CLICK,this.__allyClick);
         this._timerII.removeEventListener(TimerEvent.TIMER,this.__onTimer);
         removeEventListener(Event.ADDED_TO_STAGE,this.__loadWeakGuild);
         EliteGameController.Instance.removeEventListener(EliteGameEvent.READY_TIME_OVER,this.__eliteTimeHandler);
         if(this._alert1)
         {
            this._alert1.removeEventListener(FrameEvent.RESPONSE,this.__onResponse);
         }
         if(this._alert2)
         {
            this._alert2.removeEventListener(FrameEvent.RESPONSE,this.__onResponseII);
         }
      }
      
      private function __loadWeakGuild(param1:Event) : void
      {
         var _loc2_:VaneTipView = null;
         removeEventListener(Event.ADDED_TO_STAGE,this.__loadWeakGuild);
         if(!WeakGuildManager.Instance.switchUserGuide)
         {
            return;
         }
         this.showStart();
         if(!PlayerManager.Instance.Self.IsWeakGuildFinish(Step.VANE_TIP) && PlayerManager.Instance.Self.IsWeakGuildFinish(Step.VANE_OPEN))
         {
            _loc2_ = ComponentFactory.Instance.creat("trainer.vane.mainFrame");
            _loc2_.show();
         }
         if(!PlayerManager.Instance.Self.IsWeakGuildFinish(Step.CHALLENGE_TIP) && PlayerManager.Instance.Self.Grade >= 12)
         {
            this.userGuideAlert(Step.CHALLENGE_TIP,"room.view.roomView.MatchRoomView.challengeTip");
         }
      }
      
      private function showStart() : void
      {
         if(!PlayerManager.Instance.Self.IsWeakGuildFinish(Step.START_GAME_TIP))
         {
            NewHandContainer.Instance.clearArrowByID(-1);
            NewHandContainer.Instance.showArrow(ArrowType.START_GAME,-45,"trainer.startGameArrowPos","asset.trainer.startGameTipAsset","trainer.startGameTipPos",this);
         }
      }
      
      private function showWait() : void
      {
         if(!PlayerManager.Instance.Self.IsWeakGuildFinish(Step.START_GAME_TIP))
         {
            NewHandContainer.Instance.clearArrowByID(-1);
            NewHandContainer.Instance.showArrow(ArrowType.WAIT_GAME,-45,"trainer.startGameArrowPos","asset.trainer.txtWait","trainer.startGameTipPos",this);
         }
      }
      
      private function userGuideAlert(param1:int, param2:String) : void
      {
         var _loc3_:BaseAlerFrame = AlertManager.Instance.simpleAlert(LanguageMgr.GetTranslation("AlertDialog.Info"),LanguageMgr.GetTranslation(param2),"","",false,false,false,LayerManager.ALPHA_BLOCKGOUND);
         _loc3_.addEventListener(FrameEvent.RESPONSE,this.__responseTip);
         SocketManager.Instance.out.syncWeakStep(param1);
      }
      
      private function __responseTip(param1:FrameEvent) : void
      {
         SoundManager.instance.play("008");
         var _loc2_:BaseAlerFrame = param1.currentTarget as BaseAlerFrame;
         _loc2_.removeEventListener(FrameEvent.RESPONSE,this.__responseTip);
         ObjectUtils.disposeObject(_loc2_);
      }
      
      private function __crossZoneChangeHandler(param1:RoomEvent) : void
      {
         this._crossZoneBtn.selected = _info.isCrossZone;
         if(_info.isCrossZone)
         {
            MessageTipManager.getInstance().show(LanguageMgr.GetTranslation("tank.room.RoomIIView.cross.kuaqu"));
         }
         else
         {
            MessageTipManager.getInstance().show(LanguageMgr.GetTranslation("tank.room.RoomIIView.cross.benqu"));
         }
      }
      
      private function __onTweentySec(param1:RoomEvent) : void
      {
         if(RoomManager.Instance.current.selfRoomPlayer.isViewer)
         {
            return;
         }
         _cancelBtn.enable = true;
      }
      
      private function __onTimer(param1:TimerEvent) : void
      {
         if(MATCH_NPC_ENABLE && this._timerII.currentCount == MATCH_NPC && _info.selfRoomPlayer.isHost)
         {
            this.showMatchNpc();
         }
         if((_info.gameMode == RoomInfo.GUILD_MODE || _info.gameMode == RoomInfo.GUILD_LEAGE_MODE) && this._timerII.currentCount == BOTH_MODE_ALERT_TIME && _info.selfRoomPlayer.isHost)
         {
            this.showBothMode();
         }
      }
      
      private function showMatchNpc() : void
      {
         var _loc1_:AlertInfo = new AlertInfo();
         _loc1_.title = LanguageMgr.GetTranslation("AlertDialog.Info");
         _loc1_.data = LanguageMgr.GetTranslation("tank.room.PickupPanel.ChangeStyle");
         this._alert1 = AlertManager.Instance.alert("SimpleAlert",_loc1_,LayerManager.ALPHA_BLOCKGOUND);
         this._alert1.addEventListener(FrameEvent.RESPONSE,this.__onResponse);
      }
      
      private function __onResponse(param1:FrameEvent) : void
      {
         var _loc2_:ChatData = null;
         if(param1.responseCode == FrameEvent.ENTER_CLICK || param1.responseCode == FrameEvent.SUBMIT_CLICK)
         {
            GameInSocketOut.sendGameStyle(2);
            _loc2_ = new ChatData();
            _loc2_.channel = ChatInputView.SYS_TIP;
            _loc2_.msg = LanguageMgr.GetTranslation("tank.room.UpdateGameStyle");
            ChatManager.Instance.chat(_loc2_);
         }
         this._alert1.removeEventListener(FrameEvent.RESPONSE,this.__onResponse);
         this._alert1.dispose();
      }
      
      override protected function __startHandler(param1:RoomEvent) : void
      {
         super.__startHandler(param1);
         NewHandContainer.Instance.clearArrowByID(-1);
         if(_info.started)
         {
            this._timerII.start();
            this.showWait();
         }
         else
         {
            this._timerII.stop();
            this._timerII.reset();
            this.showStart();
         }
      }
      
      private function showBothMode() : void
      {
         this._alert2 = AlertManager.Instance.simpleAlert(LanguageMgr.GetTranslation("AlertDialog.Info"),LanguageMgr.GetTranslation("tank.room.PickupPanel.ChangeStyle"),LanguageMgr.GetTranslation("ok"),LanguageMgr.GetTranslation("cancel"),true,true,true,LayerManager.ALPHA_BLOCKGOUND);
         this._alert2.addEventListener(FrameEvent.RESPONSE,this.__onResponseII);
      }
      
      private function __onResponseII(param1:FrameEvent) : void
      {
         var _loc2_:ChatData = null;
         SoundManager.instance.play("008");
         this._alert2.removeEventListener(FrameEvent.RESPONSE,this.__onResponseII);
         this._alert2.dispose();
         if(param1.responseCode == FrameEvent.ENTER_CLICK || param1.responseCode == FrameEvent.SUBMIT_CLICK)
         {
            GameInSocketOut.sendGameStyle(2);
            _loc2_ = new ChatData();
            _loc2_.channel = ChatInputView.SYS_TIP;
            _loc2_.msg = LanguageMgr.GetTranslation("tank.room.UpdateGameStyle");
            ChatManager.Instance.chat(_loc2_);
         }
      }
      
      private function __crossZoneClick(param1:MouseEvent) : void
      {
         SoundManager.instance.play("008");
         GameInSocketOut.sendGameRoomSetUp(_info.mapId,_info.type,false,_info.roomPass,_info.roomName,3,0,0,!_info.isCrossZone,0);
         this._crossZoneBtn.selected = _info.isCrossZone;
      }
      
      private function roomPlayerCount() : int
      {
         var _loc1_:int = 0;
         var _loc2_:RoomPlayerItem = null;
         for each(_loc2_ in _playerItems)
         {
            if(_loc2_ && _loc2_.info)
            {
               _loc1_++;
            }
         }
         return _loc1_ < 1 ? int(1) : int(_loc1_);
      }
      
      /** The bot count in effect: the chosen one, else one bot per player on the room's side (ally bots too). */
      private function effectiveBotCount() : int
      {
         return GameInSocketOut.matchBotCount > 0 ? int(GameInSocketOut.matchBotCount) : int(Math.min(this.roomPlayerCount() + this.effectiveAllyBotCount(),4));
      }
      
      /** Most ally bots: a side has at most 4 players. */
      private function maxAllyBots() : int
      {
         return Math.max(0,4 - this.roomPlayerCount());
      }
      
      private function effectiveAllyBotCount() : int
      {
         return Math.min(GameInSocketOut.matchAllyBotCount,this.maxAllyBots());
      }
      
      /** Bot buttons: 2-line label (what / how many) next to a drawn icon, in the top corners of the map picture. */
      public static const BOT_BTN_W:int = 112;
      
      public static const BOT_BTN_H:int = 50;
      
      /** Inset of the map picture inside MatchRoomBigMapInfoPanel (its frame), and the gap to the buttons. */
      public static const BOT_PIC_INSET:int = 10;
      
      public static const BOT_PIC_GAP:int = 4;
      
      private function createBotButton() : void
      {
         this._allyBtn = new Sprite();
         this._allyTxt = botButton(this._allyBtn);
         addChild(this._allyBtn);
         this._botBtn = new Sprite();
         this._botTxt = botButton(this._botBtn);
         addChild(this._botBtn);
         // top left / top right of the map picture of the big map panel
         var _loc1_:Number = this._bigMapInfoPanel.x + BOT_PIC_INSET + BOT_PIC_GAP;
         var _loc2_:Number = this._bigMapInfoPanel.y + BOT_PIC_INSET + BOT_PIC_GAP;
         this._allyBtn.x = _loc1_;
         this._allyBtn.y = _loc2_;
         this._botBtn.x = this._bigMapInfoPanel.x + this._bigMapInfoPanel.width - BOT_PIC_INSET - BOT_PIC_GAP - BOT_BTN_W;
         this._botBtn.y = _loc2_;
         this.updateBotButton();
      }
      
      /** Shared with DungeonRoomView: makes param1 a bot button (icon holder + label), returns the label. */
      public static function botButton(param1:Sprite) : TextField
      {
         param1.buttonMode = true;
         param1.useHandCursor = true;
         param1.mouseChildren = false;
         param1.addChild(new Sprite());
         var _loc2_:TextField = new TextField();
         var _loc3_:TextFormat = new TextFormat("Arial",14,16777215,true);
         _loc3_.align = "center";
         _loc3_.leading = -2;
         _loc2_.defaultTextFormat = _loc3_;
         _loc2_.multiline = true;
         _loc2_.selectable = false;
         _loc2_.x = 42;
         _loc2_.width = BOT_BTN_W - 42 - 4;
         _loc2_.height = BOT_BTN_H;
         param1.addChild(_loc2_);
         return _loc2_;
      }
      
      private function updateBotButton() : void
      {
         if(!this._botBtn)
         {
            return;
         }
         drawBotButton(this._allyBtn,this._allyTxt,"Đồng đội\n" + this.effectiveAllyBotCount() + " Bot",true,this._botBtnEnabled);
         drawBotButton(this._botBtn,this._botTxt,"Đấu với\n" + this.effectiveBotCount() + " Bot",false,this._botBtnEnabled);
      }
      
      public static function drawBotButton(param1:Sprite, param2:TextField, param3:String, param4:Boolean, param5:Boolean) : void
      {
         var _loc5_:Boolean = param5;
         param2.text = param3;
         param2.y = (BOT_BTN_H - param2.textHeight) / 2 - 2;
         // body: dark frame, coloured face (green allies, red enemies), lighter top half
         var _loc6_:uint = !_loc5_ ? uint(5263440) : (param4 ? uint(1730098) : uint(10035746));
         var _loc7_:uint = !_loc5_ ? uint(7368816) : (param4 ? uint(4769354) : uint(13780018));
         param1.graphics.clear();
         param1.graphics.lineStyle(2,_loc5_ ? uint(16763955) : uint(10526880));
         param1.graphics.beginFill(_loc6_,0.95);
         param1.graphics.drawRoundRect(0,0,BOT_BTN_W,BOT_BTN_H,14,14);
         param1.graphics.endFill();
         param1.graphics.lineStyle();
         param1.graphics.beginFill(_loc7_,0.6);
         param1.graphics.drawRoundRect(3,3,BOT_BTN_W - 6,BOT_BTN_H / 2 - 3,10,10);
         param1.graphics.endFill();
         var _loc8_:Sprite = param1.getChildAt(0) as Sprite;
         _loc8_.graphics.clear();
         if(param4)
         {
            drawAllyIcon(_loc8_,_loc5_);
         }
         else
         {
            drawVersusIcon(_loc8_,_loc5_);
         }
         param1.alpha = _loc5_ ? Number(1) : Number(0.75);
      }
      
      /** Two people, the front one bigger (icon box 8..40 x 9..41). */
      private static function drawAllyIcon(param1:Sprite, param2:Boolean) : void
      {
         var _loc3_:uint = param2 ? uint(14745599) : uint(12632256);
         var _loc4_:uint = param2 ? uint(16777215) : uint(14737632);
         param1.graphics.lineStyle(1.5,2105376);
         param1.graphics.beginFill(_loc3_);
         param1.graphics.drawCircle(31,18,5.5);
         param1.graphics.endFill();
         param1.graphics.beginFill(_loc3_);
         param1.graphics.drawRoundRect(22,25,18,14,10,10);
         param1.graphics.endFill();
         param1.graphics.beginFill(_loc4_);
         param1.graphics.drawCircle(19,19,7);
         param1.graphics.endFill();
         param1.graphics.beginFill(_loc4_);
         param1.graphics.drawRoundRect(8,28,22,14,12,12);
         param1.graphics.endFill();
      }
      
      /** Two crossed swords (icon box 8..40 x 9..41). */
      private static function drawVersusIcon(param1:Sprite, param2:Boolean) : void
      {
         var _loc3_:uint = param2 ? uint(15790320) : uint(13684944);
         var _loc4_:uint = param2 ? uint(16763955) : uint(10526880);
         drawSword(param1,10,40,38,12,_loc3_,_loc4_);
         drawSword(param1,38,40,10,12,_loc3_,_loc4_);
      }
      
      /** A sword from the pommel (x1,y1) to the tip (x2,y2): blade, cross guard and grip. */
      private static function drawSword(param1:Sprite, param2:Number, param3:Number, param4:Number, param5:Number, param6:uint, param7:uint) : void
      {
         var _loc8_:Number = param4 - param2;
         var _loc9_:Number = param5 - param3;
         var _loc10_:Number = Math.sqrt(_loc8_ * _loc8_ + _loc9_ * _loc9_);
         var _loc11_:Number = _loc8_ / _loc10_;
         var _loc12_:Number = _loc9_ / _loc10_;
         var _loc13_:Number = param2 + _loc11_ * 8;
         var _loc14_:Number = param3 + _loc12_ * 8;
         // blade
         param1.graphics.lineStyle(5,2105376);
         param1.graphics.moveTo(_loc13_,_loc14_);
         param1.graphics.lineTo(param4,param5);
         param1.graphics.lineStyle(3,param6);
         param1.graphics.moveTo(_loc13_,_loc14_);
         param1.graphics.lineTo(param4,param5);
         // grip
         param1.graphics.lineStyle(4,param7);
         param1.graphics.moveTo(param2,param3);
         param1.graphics.lineTo(_loc13_,_loc14_);
         // cross guard
         param1.graphics.lineStyle(3,param7);
         param1.graphics.moveTo(_loc13_ - _loc12_ * 6,_loc14_ + _loc11_ * 6);
         param1.graphics.lineTo(_loc13_ + _loc12_ * 6,_loc14_ - _loc11_ * 6);
         param1.graphics.lineStyle();
      }
      
      private function __botClick(param1:MouseEvent) : void
      {
         if(!this._botBtnEnabled)
         {
            return;
         }
         SoundManager.instance.play("008");
         GameInSocketOut.matchBotCount = this.effectiveBotCount() % 4 + 1;
         this.updateBotButton();
      }
      
      private function __allyClick(param1:MouseEvent) : void
      {
         if(!this._botBtnEnabled)
         {
            return;
         }
         SoundManager.instance.play("008");
         GameInSocketOut.matchAllyBotCount = this.effectiveAllyBotCount() >= this.maxAllyBots() ? 0 : this.effectiveAllyBotCount() + 1;
         this.updateBotButton();
      }
      
      private function __onFightNpc(param1:CrazyTankSocketEvent) : void
      {
         this.showMatchNpc();
      }
      
      override protected function updateButtons() : void
      {
         super.updateButtons();
         this._crossZoneBtn.enable = _info.selfRoomPlayer.isHost && !_info.started;
         this._botBtnEnabled = _info.selfRoomPlayer.isHost && !_info.started && _info.type != RoomInfo.SCORE_ROOM && _info.type != RoomInfo.RANK_ROOM;
         this.updateBotButton();
         this._smallMapInfoPanel._actionStatus = _info.selfRoomPlayer.isHost && !_info.started && _info.type != RoomInfo.RANK_ROOM && _info.type != RoomInfo.SCORE_ROOM;
         if(_info.type == RoomInfo.SCORE_ROOM || _info.type == RoomInfo.RANK_ROOM)
         {
            _inviteBtn.enable = false;
            this._crossZoneBtn.enable = false;
         }
         if(_info.type == RoomInfo.RANK_ROOM)
         {
            _startBtn.removeEventListener(MouseEvent.CLICK,__startClick);
            _startBtn.filters = [ComponentFactory.Instance.model.getSet("grayFilter")];
            _startBtn.gotoAndStop(1);
            _startBtn.buttonMode = false;
            _prepareBtn.enabled = false;
            _cancelBtn.enable = false;
         }
      }
      
      override protected function initView() : void
      {
         if(QueueManager.facebookResumeEnable)
         {
            QueueManager.resumeFaceBookFeed();
         }
         this._bigMapInfoPanel = ComponentFactory.Instance.creatCustomObject("room.matchRoomBigMapInfoPanel");
         this._bigMapInfoPanel.info = _info;
         addChild(this._bigMapInfoPanel);
         this._smallMapInfoPanel = ComponentFactory.Instance.creatCustomObject("room.matchRoomSmallMapInfoPanel");
         this._smallMapInfoPanel.info = _info;
         addChild(this._smallMapInfoPanel);
         this._rightBg = ComponentFactory.Instance.creatComponentByStylename("asset.room.roomBg");
         addChild(this._rightBg);
         this._crossZoneBtn = ComponentFactory.Instance.creatComponentByStylename("asset.room.crossZoneButton");
         this._crossZoneBtn.selected = _info.isCrossZone;
         addChild(this._crossZoneBtn);
         this.createBotButton();
         if(BossBoxManager.instance.isShowBoxButton())
         {
            this._boxButton = new SmallBoxButton(SmallBoxButton.PVP_ROOM_POINT);
            addChild(this._boxButton);
         }
		 if(LeagueManager.instance.maxCount != -1 && PlayerManager.Instance.Self.Grade >= 20)
		 {
			 this._leagueTxt = ComponentFactory.Instance.creatComponentByStylename("league.restCount.tipTxt");
			 this._leagueTxt.text = LanguageMgr.GetTranslation("ddt.league.restCountTipTxt",LeagueManager.instance.restCount.toString(),LeagueManager.instance.maxCount.toString());
			 addChild(this._leagueTxt);
		 }
         if(CalendarManager.getInstance().checkEventInfo() && PlayerManager.Instance.Self.Grade >= 8)
         {
            if(!this._limitAwardButton)
            {
               this._limitAwardButton = new LimitAwardButton(LimitAwardButton.PVP_ROOM_POINT);
               addChild(this._limitAwardButton);
            }
         }
         super.initView();
      }
      
      override protected function initTileList() : void
      {
         var _loc2_:Point = null;
         var _loc4_:RoomPlayerItem = null;
         super.initTileList();
         this._playerItemContainer = new SimpleTileList(2);
         var _loc1_:Point = ComponentFactory.Instance.creatCustomObject("room.matchRoom.listSpace");
         this._playerItemContainer.hSpace = _loc1_.x;
         this._playerItemContainer.vSpace = _loc1_.y;
         _loc2_ = ComponentFactory.Instance.creatCustomObject("asset.room.playerListPos");
         this._playerItemContainer.x = this._rightBg.x + _loc2_.x;
         this._playerItemContainer.y = this._rightBg.y + _loc2_.y;
         var _loc3_:int = 0;
         while(_loc3_ < 4)
         {
            _loc4_ = new RoomPlayerItem(_loc3_);
            this._playerItemContainer.addChild(_loc4_);
            _playerItems.push(_loc4_);
            _loc3_++;
         }
         addChild(this._playerItemContainer);
         if(isViewerRoom)
         {
            PositionUtils.setPos(_viewerItems[0],"asset.matchroom.ViewerItemPos");
            addChild(_viewerItems[0]);
         }
      }
      
      override protected function __addPlayer(param1:RoomEvent) : void
      {
         var _loc2_:RoomPlayer = param1.params[0] as RoomPlayer;
         if(_loc2_.isFirstIn)
         {
            SoundManager.instance.play("158");
         }
         if(_loc2_.isViewer)
         {
            _viewerItems[_loc2_.place - 8].info = _loc2_;
         }
         else
         {
            _playerItems[_loc2_.place].info = _loc2_;
         }
         this.updateButtons();
      }
      
      override protected function __removePlayer(param1:RoomEvent) : void
      {
         var _loc2_:RoomPlayer = param1.params[0] as RoomPlayer;
         if(_loc2_.place >= 8)
         {
            _viewerItems[_loc2_.place - 8].info = null;
         }
         else
         {
            _playerItems[_loc2_.place].info = null;
         }
         _loc2_.dispose();
         this.updateButtons();
      }
      
      override public function dispose() : void
      {
         super.dispose();
         if(this._boxButton)
         {
            BossBoxManager.instance.deleteBoxButton();
            ObjectUtils.disposeObject(this._boxButton);
         }
         if(this._limitAwardButton)
         {
            ObjectUtils.disposeObject(this._limitAwardButton);
         }
         this._limitAwardButton = null;
         this._boxButton = null;
         this._bigMapInfoPanel.dispose();
         this._bigMapInfoPanel = null;
         this._smallMapInfoPanel.dispose();
         this._smallMapInfoPanel = null;
         this._rightBg.dispose();
         this._rightBg = null;
         this._playerItemContainer.dispose();
         this._playerItemContainer = null;
         this._crossZoneBtn.dispose();
         this._crossZoneBtn = null;
         if(this._botBtn && this._botBtn.parent)
         {
            this._botBtn.parent.removeChild(this._botBtn);
         }
         if(this._allyBtn && this._allyBtn.parent)
         {
            this._allyBtn.parent.removeChild(this._allyBtn);
         }
         this._botBtn = null;
         this._botTxt = null;
         this._allyBtn = null;
         this._allyTxt = null;
         if(this._alert1)
         {
            this._alert1.dispose();
         }
         this._alert1 = null;
         if(this._alert2)
         {
            this._alert2.dispose();
         }
         this._alert2 = null;
		 if(this._leagueTxt)
		 {
			 ObjectUtils.disposeObject(this._leagueTxt);
		 }
		 this._leagueTxt = null;
      }
   }
}
