package game.view
{
   import ddt.data.BallInfo;
   import ddt.manager.BallManager;
   import flash.geom.Point;
   import game.GameManager;
   import phy.maps.Map;
   import phy.object.PhysicalObj;
   
   public class RouteComputer
   {
      
      private static var DELAY_TIME:Number = 0.04;
       
      
      private var _map:Map;
      
      public function RouteComputer(param1:Map)
      {
         super();
         this._map = param1;
      }
      
      public function getPath(param1:int, param2:int, param3:Point = null) : Array
      {
         var _loc3_:PhysicalObj = null;
         var _loc4_:Array = [];
         var _loc5_:int = 0;
         var _loc6_:BallInfo = BallManager.findBall(GameManager.Instance.Current.selfGamePlayer.currentBomb);
         _loc3_ = new PhysicalObj(0,1,_loc6_.Mass,_loc6_.Weight,_loc6_.Wind,_loc6_.DragIndex);
         _loc3_.x = param3 ? param3.x : GameManager.Instance.Current.selfGamePlayer.pos.x;
         _loc3_.y = param3 ? param3.y : GameManager.Instance.Current.selfGamePlayer.pos.y;
         _loc3_.setSpeedXY(new Point(this.getVx(param1,param2),this.getVy(param1,param2)));
         _loc3_.setCollideRect(-3,-3,6,6);
         try
         {
            this._map.addPhysical(_loc3_);
            _loc3_.startMoving();
            while(_loc3_.isMoving() && _loc5_ < 500)
            {
               _loc4_.push(new Point(_loc3_.x,_loc3_.y));
               _loc3_.update(DELAY_TIME);
               _loc5_++;
            }
         }
         finally
         {
            _loc3_.dispose();
         }
         return _loc4_;
      }
      
      private function getVx(param1:int, param2:int) : Number
      {
         return Number(param2 * Math.cos(param1 / 180 * Math.PI));
      }
      
      private function getVy(param1:int, param2:int) : Number
      {
         return Number(param2 * Math.sin(param1 / 180 * Math.PI));
      }
   }
}
