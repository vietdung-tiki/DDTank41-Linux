package com.pickgliss.loader
{
   import flash.events.Event;
   import flash.net.URLVariables;
   import flash.utils.ByteArray;
   import flash.utils.setTimeout;
   
   public class CompressTextLoader extends BaseLoader
   {
       
      
      private var _deComressedText:String;
      
      public function CompressTextLoader(param1:int, param2:String, param3:URLVariables = null, param4:String = "GET")
      {
         if(param3 == null)
         {
            param3 = new URLVariables();
         }
         // No ?rnd= (see LoaderManager.fixedVariablesURL): the server's ETag decides whether it changed.
         super(param1,param2,param3,param4);
      }
      
      override protected function __onDataLoadComplete(param1:Event) : void
      {
         removeEvent();
         _loader.close();
         var _loc2_:ByteArray = _loader.data;
         // the Android AIR app keeps it when the URL has ?h= (a /Request template listed in config.xml)
         LoaderSavingManager.keepHashed(_url,_loc2_);
         this.analyzeBytes(_loc2_);
      }
      
      /** From the AIR app's copy (LoaderManager.startLoad): no request at all. */
      override public function loadFromBytes(param1:ByteArray) : void
      {
         super.loadFromBytes(param1);
         var _loc2_:ByteArray = new ByteArray();
         _loc2_.writeBytes(param1);
         // after the caller's own listeners, as a download would be
         setTimeout(this.analyzeBytes,1,_loc2_);
      }
      
      private function analyzeBytes(param1:ByteArray) : void
      {
         param1.uncompress();
         param1.position = 0;
         this._deComressedText = param1.readUTFBytes(param1.bytesAvailable);
         if(analyzer)
         {
            analyzer.analyzeCompleteCall = fireCompleteEvent;
            analyzer.analyzeErrorCall = fireErrorEvent;
            analyzer.analyze(this._deComressedText);
         }
         else
         {
            fireCompleteEvent();
         }
      }
      
      override public function get content() : *
      {
         return this._deComressedText;
      }
      
      override public function get type() : int
      {
         return BaseLoader.COMPRESS_TEXT_LOADER;
      }
   }
}
