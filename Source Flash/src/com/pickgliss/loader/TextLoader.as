package com.pickgliss.loader
{
   import flash.events.Event;
   import flash.net.URLLoaderDataFormat;
   import flash.net.URLVariables;
   import flash.utils.ByteArray;
   import flash.utils.setTimeout;
   
   public class TextLoader extends BaseLoader
   {
      
      public static var TextLoaderKey:String;
       
      
      public function TextLoader(param1:int, param2:String, param3:URLVariables = null, param4:String = "GET")
      {
         super(param1,param2,param3,param4);
      }
      
      /** The text read from the AIR app's copy (loadFromBytes), else null: the download's data is the content. */
      private var _cachedText:String;
      
      override public function get content() : *
      {
         return this._cachedText != null ? this._cachedText : _loader.data;
      }
      
      /** From the AIR app's copy (LoaderManager.startLoad): no request at all. */
      override public function loadFromBytes(param1:ByteArray) : void
      {
         super.loadFromBytes(param1);
         param1.position = 0;
         this._cachedText = param1.readUTFBytes(param1.bytesAvailable);
         // after the caller's own listeners, as a download would be
         setTimeout(this.analyzeText,1,this._cachedText);
      }
      
      private function analyzeText(param1:String) : void
      {
         if(analyzer)
         {
            analyzer.analyzeCompleteCall = fireCompleteEvent;
            analyzer.analyzeErrorCall = fireErrorEvent;
            analyzer.analyze(param1);
         }
         else
         {
            fireCompleteEvent();
         }
      }
      
      override protected function __onDataLoadComplete(param1:Event) : void
      {
         removeEvent();
         _loader.close();
         // the Android AIR app keeps it when the URL has ?h= (listed in config.xml)
         LoaderSavingManager.keepHashedText(_url,_loader.data as String);
         this.analyzeText(_loader.data);
      }
      
      override protected function getLoadDataFormat() : String
      {
         return URLLoaderDataFormat.TEXT;
      }
      
      override public function get type() : int
      {
         return BaseLoader.TEXT_LOADER;
      }
   }
}
