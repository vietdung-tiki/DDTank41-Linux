package com.pickgliss.loader
{
   import com.pickgliss.ui.ComponentSetting;
   import flash.events.Event;
   import flash.external.ExternalInterface;
   import flash.system.ApplicationDomain;
   import flash.system.LoaderContext;
   import flash.utils.ByteArray;
   import flash.utils.getDefinitionByName;
   import flash.utils.getTimer;
   
   public class ModuleLoader extends DisplayLoader
   {
      
      private var _isEqual:Boolean;
      
      private var _name:String;
      
      private var _isSecondLoad:Boolean = false;
      
      public function ModuleLoader(id:int, url:String, domain:ApplicationDomain)
      {
         this.domain = domain;
         super(id,url);
      }
      
      public static function decry(src:ByteArray) : ByteArray
      {
         var bytes:ByteArray = new ByteArray();
         bytes.writeByte(67);
         bytes.writeByte(87);
         bytes.writeByte(83);
         src.position = 21;
         src.readBytes(bytes,124,src.bytesAvailable - 121);
         src.readBytes(bytes,3);
         return bytes;
      }
      
      public static function getDefinition(classname:String) : *
      {
         return getDefinitionByName(classname);
      }
      
      public static function hasDefinition(classname:String) : Boolean
      {
         return DisplayLoader.Context.applicationDomain.hasDefinition(classname);
      }
      
      override public function loadFromBytes(data:ByteArray) : void
      {
         _starTime = getTimer();
         _displayLoader.contentLoaderInfo.addEventListener(Event.COMPLETE,__onContentLoadComplete);
         this.analyMd5(data);
      }
      
      override protected function __onDataLoadComplete(event:Event) : void
      {
         trace("load useTime : " + String(getTimer() - _starTime));
         trace("===",url);
         _loader.close();
         _displayLoader.contentLoaderInfo.addEventListener(Event.COMPLETE,__onContentLoadComplete);
         if(_loader.data.length == 0)
         {
            return;
         }
         var temp:ByteArray = _loader.data;
         LoaderSavingManager.cacheFile(_url,temp,false);
         this.analyMd5(temp);
      }
      
      public function analyMd5(content:ByteArray) : void
      {
         var temp:ByteArray = null;
         var name:String = this.getName();
         if(Boolean(ComponentSetting.md5Dic[name]) || this.hasHead(content))
         {
            if(this.compareMD5(content,name))
            {
               temp = new ByteArray();
               content.position = 37;
               content.readBytes(temp);
               this.handleModule(temp);
            }
            else
            {
               if(this._isSecondLoad)
               {
                  if(ExternalInterface.available)
                  {
                     ExternalInterface.call("alert",_currentLoadPath + ":is old");
                  }
               }
               else
               {
                  _url = _url.replace(ComponentSetting.FLASHSITE,ComponentSetting.BACKUP_FLASHSITE);
                  _isLoading = false;
                  startLoad(_url);
               }
               this._isSecondLoad = true;
            }
         }
         else
         {
            this.handleModule(content);
         }
      }
      
      private function getName() : String
      {
         var name:String = "";
         for(var i:int = 0; i < ComponentSetting.MD5_OBJECT.length; i++)
         {
            if(_url.indexOf(ComponentSetting.MD5_OBJECT[i]) != -1)
            {
               name = _url.substring(_url.lastIndexOf("/") + 1,_url.indexOf(ComponentSetting.MD5_OBJECT[i]) + ComponentSetting.MD5_OBJECT[i].length);
            }
         }
         return name.toLowerCase();
      }
      
      private function compareMD5(temp:ByteArray, fileName:String) : Boolean
      {
         var source:int = 0;
         var target:int = 0;
         var md5Bytes:ByteArray = new ByteArray();
         md5Bytes.writeUTFBytes(ComponentSetting.md5Dic[fileName]);
         md5Bytes.position = 0;
         temp.position = 5;
         while(md5Bytes.bytesAvailable > 0)
         {
            source = md5Bytes.readByte();
            target = temp.readByte();
            if(source != target)
            {
               return false;
            }
         }
         return true;
      }
      
      private function hasHead(temp:ByteArray) : Boolean
      {
         var source:int = 0;
         var target:int = 0;
         var road7Byte:ByteArray = new ByteArray();
         road7Byte.writeUTFBytes(ComponentSetting.swf_head);
         road7Byte.position = 0;
         temp.position = 0;
         while(road7Byte.bytesAvailable > 0)
         {
            source = road7Byte.readByte();
            target = temp.readByte();
            if(source != target)
            {
               return false;
            }
         }
         return true;
      }
      
      private function handleModule(temp:ByteArray) : void
      {
         temp.position = 0;
         if(temp[0] != 67 || temp[1] != 87 || temp[2] != 83)
         {
            temp = decry(temp);
         }
         if(domain != null)
         {
            _displayLoader.loadBytes(temp,allowCode(new LoaderContext(false,domain)));
         }
         else
         {
            _displayLoader.loadBytes(temp,Context);
         }
      }
      
      override public function get type() : int
      {
         return BaseLoader.MODULE_LOADER;
      }
   }
}

