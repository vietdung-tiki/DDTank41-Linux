<%@ Page Language="C#" AutoEventWireup="true" CodeBehind="playgame.aspx.cs" Inherits="Tank.Flash.playgame" %>

<html>

<head id="Head1" runat="server">
<title>Gunny</title>
    <script type="text/javascript" src="script/jquery-1.7.2.min.js"></script>
    <script type="text/javascript" src="script/dandantang.js"></script>
    <script type="text/javascript" src="script/rightClick.js"></script>
    <script type="text/javascript" src="script/swfobject.js"></script>
    <script type="text/javascript" src="script/isSafeFlash.js"></script>
<style type="text/css"> 
    html, body	{ height:100%; }
      body
        {
            margin: 0px auto;
            padding: 0px;
            background-image: url(images/bg_all.jpg);
	     background-repeat: no-repeat;
        background-position: center center;
       
    </style>
    <meta name="viewport" content="width=device-width, initial-scale=1, user-scalable=no" />
    <script type="text/javascript">
        // Phones: shrink the 1000x600 game (and Ruffle's element that replaces it) to fit the window.
        // The Android app sets its own viewport width, which keeps the window at least 1000x600.
        (function () {
            function fit() {
                var s = Math.min(1, window.innerWidth / 1000, window.innerHeight / 600);
                var w = Math.floor(1000 * s) + 'px', h = Math.floor(600 * s) + 'px';
                var els = document.querySelectorAll('object, embed, ruffle-object, ruffle-embed');
                for (var i = 0; i < els.length; i++) { els[i].style.width = w; els[i].style.height = h; }
                var divs = document.querySelectorAll('body > div');
                for (var j = 0; j < divs.length; j++) {
                    if (/Standalone Flash Player/.test(divs[j].textContent)) divs[j].style.display = s < 1 ? 'none' : '';
                }
            }
            window.addEventListener('resize', fit);
            window.addEventListener('orientationchange', fit);
            document.addEventListener('DOMContentLoaded', fit);
            setInterval(fit, 1000);
        })();
    </script>
</head>
<body scroll="no">
<table width="100%" height="100%" border="0" cellspacing="0" cellpadding="0">
        <tr>
            <td valign="middle">
                <table border="0" align="center" cellpadding="0" cellspacing="0">
                    <tr>
                        <td align="center">
                            <object classid="clsid:d27cdb6e-ae6d-11cf-96b8-444553540000" id="7road-ddt-game"
                                codebase="http://fpdownload.macromedia.com/pub/shockwave/cabs/flash/swflash.cab#version=8,0,0,0"
                                name="Main" width="1000" height="600" align="middle" id="Main">
                                <param name="allowScriptAccess" value="always" />
                                <param name="movie" value="<%=Flash %>Loading.swf?<%=Content %>&config=<%=Config %>" />
                                <param name="quality" value="high" />
                                <param name="menu" value="false">
                                <param name="bgcolor" value="#000000" />
                                <param name="FlashVars" value="<%=AutoParam %>" />
                                <param name="allowScriptAccess" value="always" />
                                <embed flashvars="<%=AutoParam %>" src="<%=Flash %>Loading.swf?<%=Content %>&config=<%=Config %>"
                                    width="1000" height="600" align="middle" quality="high" name="Main" allowscriptaccess="always"
                                    type="application/x-shockwave-flash" pluginspage="http://www.macromedia.com/go/getflashplayer" wmode="direct"/>
                            </object>
                        </td>
                    </tr>
                </table>
            </td>
        </tr>
    </table>
</body>
</html>
