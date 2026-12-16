<%@ Page Title="" Language="C#" MasterPageFile="~/Site.Master" AutoEventWireup="true" %>
<asp:Content ID="Content1" ContentPlaceHolderID="HeadContent" runat="server">
    <style type="text/css">
        #itemTools { margin: 12px 0; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
        #itemSearch { width: 260px; }
        #itemCategories { margin: 8px 0; display: flex; flex-wrap: wrap; gap: 4px; }
        #itemCategories button { border: 1px solid #C4C4C4; background: #F5F5F5; padding: 3px 8px; cursor: pointer; border-radius: 3px; }
        #itemCategories button.current { background: #15222E; color: #B0D551; border-color: #15222E; }
        #itemPager { margin: 8px 0; }
        #itemMessage { min-height: 20px; margin: 8px 0; font-weight: bold; }
        #itemMessage.ok { color: #006600; }
        #itemMessage.error { color: #CC0000; }
        #itemTable { width: 100%; border-collapse: collapse; }
        #itemTable th, #itemTable td { border: 1px solid #C4C4C4; padding: 5px; text-align: left; vertical-align: middle; }
        #itemTable th { background: #15222E; color: #B0D551; }
        #itemTable tr:nth-child(even) { background: #F2F2F2; }
        .itemInfo { display: flex; align-items: center; gap: 8px; min-width: 200px; }
        .itemIcon { width: 40px; height: 40px; object-fit: contain; }
        .itemDesc { color: #777; font-size: 11px; max-width: 320px; }
        .saleOn { color: #006600; font-weight: bold; }
        .saleShop { color: #886600; }
        .saleNone { color: #999; }
        .itemActions { white-space: nowrap; }
        .panel { border: 1px solid #C4C4C4; margin: 12px 0; padding: 10px; background: #FAFAFA; }
        .panel label { display: inline-block; margin: 4px 10px 4px 0; white-space: nowrap; }
        .panel input[type=number] { width: 90px; }
        .panel h3 { margin-top: 0; }
        #mailItems span { display: inline-block; border: 1px solid #C4C4C4; padding: 2px 6px; margin: 2px; background: #FFF; }
        #mailItems a { color: #CC0000; margin-left: 4px; cursor: pointer; }
    </style>
</asp:Content>
<asp:Content ID="Content2" ContentPlaceHolderID="MainContent" runat="server">
    <h2>Danh sách item</h2>
    <p>Toàn bộ item của game (bảng Shop_Goods). Chọn item để thêm nhanh vào shop hoặc gửi thư cho người chơi.
        Sau khi sửa shop, bấm “Nạp lại shop” để client và game server nhận dữ liệu mới.</p>
    <div id="itemTools">
        <input type="search" id="itemSearch" placeholder="Tên (không cần dấu) hoặc TemplateID" />
        <label>Giới tính:
            <select id="itemSex">
                <option value="-1">Tất cả</option>
                <option value="0">Chung</option>
                <option value="1">Nam</option>
                <option value="2">Nữ</option>
            </select>
        </label>
        <label>Shop:
            <select id="itemSale">
                <option value="0">Tất cả</option>
                <option value="1">Đang bán</option>
                <option value="2">Có trong bảng shop, không bán</option>
                <option value="3">Chưa có trong shop</option>
            </select>
        </label>
        <label>Số dòng/trang:
            <select id="itemPageSize">
                <option value="25">25</option>
                <option value="50" selected="selected">50</option>
                <option value="100">100</option>
                <option value="200">200</option>
            </select>
        </label>
        <input type="button" id="reloadShop" value="Nạp lại shop" />
    </div>
    <div id="itemCategories"></div>
    <div id="itemMessage"></div>

    <section id="shopPanel" class="panel" style="display:none">
        <h3 id="shopPanelTitle"></h3>
        <label>ID dòng shop <input type="number" id="qs_ID" /></label>
        <label>ShopID <input type="number" id="qs_ShopID" value="1" /></label>
        <label>Tab
            <select id="qs_Tab"></select>
        </label>
        <label>Loại tiền
            <select id="qs_Currency">
                <option value="-1">Xu (-1)</option>
                <option value="-2">Vàng (-2)</option>
                <option value="-3">Công trạng (-3)</option>
                <option value="-4">Lễ kim (-4)</option>
                <option value="11408">Huân chương (item 11408)</option>
            </select>
        </label>
        <br />
        <label>Gói A: hạn/số lượng <input type="number" id="qs_AUnit" value="7" /></label>
        <label>giá <input type="number" id="qs_AValue1" value="100" /></label>
        <label>Gói B: hạn/số lượng <input type="number" id="qs_BUnit" value="30" /></label>
        <label>giá <input type="number" id="qs_BValue1" value="0" /></label>
        <label>Gói C: hạn/số lượng <input type="number" id="qs_CUnit" value="0" /></label>
        <label>giá <input type="number" id="qs_CValue1" value="0" /></label>
        <br />
        <label><input type="checkbox" id="qs_IsBind" /> Khoá khi mua</label>
        <label><input type="checkbox" id="qs_IsContinue" checked="checked" /> Cho gia hạn</label>
        <label>Kết thúc <input type="datetime-local" id="qs_EndDate" step="1" /></label>
        <label>Tính theo
            <select id="qs_BuyType">
                <option value="0">Ngày dùng (trang bị, thời trang)</option>
                <option value="1">Số lượng (đạo cụ)</option>
            </select>
        </label>
        <p style="color:#777">Mỗi gói A/B/C là một lựa chọn khi mua: thời hạn (số ngày, 0 = vĩnh viễn) hoặc số lượng nhận được, và giá. Giá 0 = không bán gói đó.
            Muốn chỉnh chi tiết (nhiều loại tiền trong một gói, nhãn, giới hạn…) thì sửa dòng ở trang Shop.</p>
        <input type="button" id="qs_Save" value="Thêm vào shop" />
        <input type="button" id="qs_Cancel" value="Đóng" />
        <span id="qs_Message"></span>
    </section>

    <section id="mailPanel" class="panel" style="display:none">
        <h3>Gửi thư kèm item</h3>
        <div id="mailItems"></div>
        <label>Người nhận (tài khoản, nickname hoặc ID) <input type="text" id="mail_User" style="width:200px" /></label>
        <label>Số lượng <input type="number" id="mail_Count" value="1" /></label>
        <label>Hạn (ngày, 0 = vĩnh viễn) <input type="number" id="mail_Days" value="0" /></label>
        <label>Cường hoá <input type="number" id="mail_Strengthen" value="0" /></label>
        <label><input type="checkbox" id="mail_Bind" checked="checked" /> Khoá</label>
        <br />
        <label>Tiêu đề <input type="text" id="mail_Title" style="width:300px" value="Quà từ Admin" /></label>
        <label>Nội dung <input type="text" id="mail_Content" style="width:400px" value="Bạn nhận được vật phẩm từ Admin." /></label>
        <br />
        <input type="button" id="mail_Send" value="Gửi thư" />
        <input type="button" id="mail_Clear" value="Bỏ hết item" />
        <input type="button" id="mail_Close" value="Đóng" />
        <span id="mail_Message"></span>
    </section>

    <div id="itemPager">
        <input type="button" id="itemPrev" value="Trang trước" />
        <span id="itemPageInfo"></span>
        <input type="button" id="itemNext" value="Trang sau" />
        <span id="itemCount" style="margin-left:12px"></span>
    </div>
    <div style="overflow-x:auto">
        <table id="itemTable">
            <thead>
                <tr><th>TemplateID</th><th>Item</th><th>Danh mục</th><th>Giới tính</th><th>Cấp / Phẩm</th><th>Công / Thủ / Nhanh / May</th><th>Shop</th><th></th></tr>
            </thead>
            <tbody></tbody>
        </table>
    </div>

    <script type="text/javascript">
        $(function () {
            var $j = jQuery;
            var state = { page: 1, category: 0 };
            var lastResult = null;
            var mailList = [];
            var quickItem = null;
            var searchTimer = null;
            var sexNames = { 0: "Chung", 1: "Nam", 2: "Nữ" };
            // ShopType.as: the tabs players see (then the hidden quick-buy tab).
            var tabs = [
                [5, "Vũ khí (Nam)"], [6, "Vũ khí (Nữ)"], [7, "Quần áo (Nam)"], [8, "Quần áo (Nữ)"], [9, "Nón (Nam)"], [10, "Nón (Nữ)"],
                [11, "Kính (Nam)"], [12, "Kính (Nữ)"], [13, "Trang sức (Nam)"], [14, "Trang sức (Nữ)"], [15, "Set (Nam)"], [16, "Set (Nữ)"],
                [17, "Tóc (Nam)"], [18, "Tóc (Nữ)"], [19, "Cánh (Nam)"], [20, "Cánh (Nữ)"], [21, "Mắt (Nam)"], [22, "Mắt (Nữ)"],
                [23, "Trang điểm (Nam)"], [24, "Trang điểm (Nữ)"], [25, "Đạo cụ (Nam)"], [26, "Đạo cụ (Nữ)"], [27, "Bong bóng (Nam)"], [28, "Bong bóng (Nữ)"],
                [1, "Đề xuất (Nam)"], [2, "Đề xuất (Nữ)"], [3, "Giảm giá (Nam)"], [4, "Giảm giá (Nữ)"], [63, "Bán chạy (Nam)"], [64, "Bán chạy (Nữ)"],
                [29, "Quà - Tất cả (Nam)"], [30, "Quà - Tất cả (Nữ)"], [39, "Huân chương - Tất cả (Nam)"], [40, "Huân chương - Tất cả (Nữ)"],
                [50, "Guild cấp 1"], [51, "Guild cấp 2"], [52, "Guild cấp 3"], [53, "Guild cấp 4"], [54, "Guild cấp 5"],
                [56, "Đạo cụ phòng (vàng)"], [200, "Ẩn — chỉ mua nhanh"]
            ];
            // Category -> the male / female tab it normally goes in.
            var tabByCategory = { 7: [5, 6], 27: [5, 6], 5: [7, 8], 1: [9, 10], 2: [11, 12], 8: [13, 14], 9: [13, 14], 14: [13, 14], 13: [15, 16], 3: [17, 18], 15: [19, 20], 6: [21, 22], 4: [23, 24], 16: [27, 28], 10: [25, 26], 11: [25, 26], 18: [25, 26], 19: [25, 26], 20: [25, 26] };

            $j.each(tabs, function (_, t) { $j("#qs_Tab").append($j("<option></option>").val(t[0]).text(t[1] + " (" + t[0] + ")")); });

            function call(method, data, done, fail) {
                $j.ajax({
                    type: "POST",
                    url: "mainRequest.ashx/" + method,
                    data: JSON.stringify(data),
                    contentType: "application/json; charset=utf-8",
                    dataType: "json",
                    success: function (result) { done(result.d); },
                    error: fail || function () { setMessage("Lỗi gọi " + method + ".", false); }
                });
            }

            function setMessage(text, ok) {
                $j("#itemMessage").text(text).attr("class", ok ? "ok" : "error");
            }

            function load() {
                call("GetItemTemplates", {
                    Keyword: $j("#itemSearch").val(),
                    CategoryID: state.category,
                    Sex: parseInt($j("#itemSex").val(), 10),
                    Sale: parseInt($j("#itemSale").val(), 10),
                    Page: state.page,
                    PageSize: parseInt($j("#itemPageSize").val(), 10)
                }, function (r) {
                    lastResult = r;
                    state.page = r.Page;
                    renderCategories(r.Categories);
                    renderRows(r.Items);
                    $j("#itemPageInfo").text("Trang " + r.Page + " / " + r.PageCount);
                    $j("#itemCount").text(r.Total + " item");
                    $j("#itemPrev").prop("disabled", r.Page <= 1);
                    $j("#itemNext").prop("disabled", r.Page >= r.PageCount);
                });
            }

            function renderCategories(list) {
                var box = $j("#itemCategories").empty();
                var total = 0;
                $j.each(list, function (_, c) { total += c.Count; });
                var all = $j("<button type=\"button\"></button>").text("Tất cả (" + total + ")").toggleClass("current", state.category === 0);
                all.click(function () { state.category = 0; state.page = 1; load(); });
                box.append(all);
                $j.each(list, function (_, c) {
                    var b = $j("<button type=\"button\"></button>").text(c.Name + " (" + c.Count + ")").toggleClass("current", state.category === c.ID);
                    b.click(function () { state.category = c.ID; state.page = 1; load(); });
                    box.append(b);
                });
            }

            function renderRows(items) {
                var body = $j("#itemTable tbody").empty();
                $j.each(items, function (_, item) {
                    var row = $j("<tr></tr>");
                    row.append($j("<td></td>").text(item.TemplateID));
                    var info = $j("<div class=\"itemInfo\"></div>");
                    var icon = $j("<img class=\"itemIcon\" />").attr({ src: item.IconUrl || "../Images/7road.png", alt: item.Name, title: item.Name })
                        .on("error", function () { $j(this).off("error").attr("src", "../Images/7road.png"); });
                    var text = $j("<div></div>").append($j("<div></div>").text(item.Name));
                    if (item.Description) { text.append($j("<div class=\"itemDesc\"></div>").text(item.Description)); }
                    info.append(icon).append(text);
                    row.append($j("<td></td>").append(info));
                    row.append($j("<td></td>").text(item.CategoryName || ("Danh mục " + item.CategoryID)));
                    row.append($j("<td></td>").text(sexNames[item.NeedSex] || item.NeedSex));
                    row.append($j("<td></td>").text(item.Level + " / " + item.Quality));
                    row.append($j("<td></td>").text(item.Attack + " / " + item.Defence + " / " + item.Agility + " / " + item.Luck));
                    var sale = item.OnSale ? ["saleOn", "Đang bán"] : (item.ShopIDs.length ? ["saleShop", "Có " + item.ShopIDs.length + " dòng, không bán"] : ["saleNone", "Chưa có"]);
                    var saleCell = $j("<td></td>").addClass(sale[0]).text(sale[1]);
                    if (item.ShopIDs.length) { saleCell.attr("title", "ID dòng shop: " + item.ShopIDs.join(", ")); }
                    row.append(saleCell);
                    var actions = $j("<td class=\"itemActions\"></td>");
                    $j("<input type=\"button\" value=\"+ Shop\" />").click(function () { openShop(item); }).appendTo(actions);
                    $j("<input type=\"button\" value=\"+ Thư\" />").click(function () { addMail(item); }).appendTo(actions);
                    row.append(actions);
                    body.append(row);
                });
                if (!items.length) { body.append($j("<tr><td colspan=\"8\">Không có item nào.</td></tr>")); }
            }

            function nextShopId(item, shopId) {
                // The usual shape is TemplateID * 100 + ShopID; when taken, TemplateID * 1000 + n.
                var id = item.TemplateID * 100 + shopId;
                for (var n = 1; item.ShopIDs.indexOf(id) >= 0 && n < 1000; n++) { id = item.TemplateID * 1000 + n; }
                return id;
            }

            function openShop(item) {
                quickItem = item;
                var shopId = parseInt($j("#qs_ShopID").val(), 10) || 1;
                $j("#shopPanelTitle").text("Thêm vào shop: " + item.Name + " (" + item.TemplateID + ")");
                $j("#qs_ID").val(nextShopId(item, shopId));
                var pair = tabByCategory[item.CategoryID];
                if (pair) { $j("#qs_Tab").val(item.NeedSex === 2 ? pair[1] : pair[0]); }
                var consumable = [10, 11, 18, 19, 20, 23, 30].indexOf(item.CategoryID) >= 0;
                $j("#qs_AUnit").val(consumable ? 1 : 7);
                $j("#qs_BUnit").val(consumable ? 10 : 30);
                $j("#qs_BValue1").val(0);
                $j("#qs_CUnit").val(0);
                $j("#qs_CValue1").val(0);
                $j("#qs_IsContinue").prop("checked", !consumable);
                $j("#qs_BuyType").val(consumable ? 1 : 0);
                if (!$j("#qs_EndDate").val()) { $j("#qs_EndDate").val("2050-01-01T00:00:00"); }
                $j("#qs_Message").text("");
                $j("#shopPanel").show();
                window.scrollTo(0, $j("#shopPanel").offset().top - 10);
            }

            function num(id) { return parseInt($j(id).val(), 10) || 0; }

            $j("#qs_Save").click(function () {
                if (!quickItem) { return; }
                var currency = num("#qs_Currency");
                var now = new Date();
                var start = new Date(now.getTime() - now.getTimezoneOffset() * 60000).toISOString().substring(0, 19);
                // Unit -1 turns a pack off (ShopItemInfo.as getItemPrice).
                function pack(unit, value) { return value > 0 ? [unit, currency, value] : [-1, -1, 0]; }
                var a = pack(num("#qs_AUnit"), num("#qs_AValue1")), b = pack(num("#qs_BUnit"), num("#qs_BValue1")), c = pack(num("#qs_CUnit"), num("#qs_CValue1"));
                if (num("#qs_AValue1") <= 0) { $j("#qs_Message").text("Gói A phải có giá."); return; }
                var data = {
                    ID: num("#qs_ID"), ShopID: num("#qs_ShopID"), GroupID: 0, TemplateID: quickItem.TemplateID, BuyType: num("#qs_BuyType"),
                    IsContinue: $j("#qs_IsContinue").prop("checked"), IsBind: $j("#qs_IsBind").prop("checked") ? 1 : 0, IsVouch: 0,
                    Label: 0, Beat: 1,
                    AUnit: a[0], APrice1: a[1], AValue1: a[2], APrice2: -1, AValue2: 0, APrice3: -1, AValue3: 0,
                    BUnit: b[0], BPrice1: b[1], BValue1: b[2], BPrice2: -1, BValue2: 0, BPrice3: -1, BValue3: 0,
                    CUnit: c[0], CPrice1: c[1], CValue1: c[2], CPrice2: -1, CValue2: 0, CPrice3: -1, CValue3: 0,
                    IsCheap: false, LimitCount: -1, StartDate: start, EndDate: $j("#qs_EndDate").val() || "2050-01-01T00:00:00",
                    Sort: 0, ShowInShop: true, ShowType: num("#qs_Tab")
                };
                call("SaveShopItem", { Data: JSON.stringify(data), IsUpdate: false }, function (r) {
                    $j("#qs_Message").text(r.Saved ? "Đã thêm. Bấm “Nạp lại shop” khi xong." : r.Message);
                    if (r.Saved) { load(); }
                });
            });
            $j("#qs_Cancel").click(function () { $j("#shopPanel").hide(); quickItem = null; });

            function renderMail() {
                var box = $j("#mailItems").empty();
                if (!mailList.length) { box.text("Chưa chọn item. Bấm “+ Thư” ở các dòng để thêm."); return; }
                $j.each(mailList, function (i, item) {
                    var tag = $j("<span></span>").text(item.Name + " (" + item.TemplateID + ")");
                    $j("<a>✕</a>").click(function () { mailList.splice(i, 1); renderMail(); }).appendTo(tag);
                    box.append(tag);
                });
            }

            function addMail(item) {
                if (!mailList.some(function (m) { return m.TemplateID === item.TemplateID; })) { mailList.push(item); }
                renderMail();
                $j("#mailPanel").show();
            }

            $j("#mail_Send").click(function () {
                var user = $j.trim($j("#mail_User").val());
                if (!user) { $j("#mail_Message").text("Nhập người nhận."); return; }
                if (!mailList.length) { $j("#mail_Message").text("Chưa chọn item."); return; }
                var param = $j.map(mailList, function (m) {
                    return [m.TemplateID, Math.max(1, num("#mail_Count")), num("#mail_Days"), num("#mail_Strengthen"), 0, 0, 0, 0, $j("#mail_Bind").prop("checked") ? "true" : "false"].join(",");
                }).join("|");
                $j("#mail_Message").text("Đang gửi...");
                call("SendMailByAdmin", { title: $j("#mail_Title").val(), content: $j("#mail_Content").val(), UserName: user, param: param }, function (r) {
                    $j("#mail_Message").html(r);
                });
            });
            $j("#mail_Clear").click(function () { mailList = []; renderMail(); });
            $j("#mail_Close").click(function () { $j("#mailPanel").hide(); });

            $j("#reloadShop").click(function () {
                setMessage("Đang nạp lại shop...", true);
                call("ReloadShop", {}, function (r) {
                    setMessage("File shop cho client: " + (r.Xml ? "đã tạo lại" : "LỖI") + " — game server: " + (r.Servers ? "đã nạp lại" : "LỖI"), r.Xml && r.Servers);
                });
            });

            $j("#itemSearch").on("input", function () {
                clearTimeout(searchTimer);
                searchTimer = setTimeout(function () { state.page = 1; load(); }, 300);
            });
            $j("#itemSex, #itemSale, #itemPageSize").change(function () { state.page = 1; load(); });
            $j("#itemPrev").click(function () { if (state.page > 1) { state.page--; load(); } });
            $j("#itemNext").click(function () { state.page++; load(); });
            renderMail();
            load();
        });
    </script>
</asp:Content>
