<%@ Page Title="" Language="C#" MasterPageFile="~/Site.Master" AutoEventWireup="true" %>
<asp:Content ID="Content1" ContentPlaceHolderID="HeadContent" runat="server">
    <style type="text/css">
        #shopTools { margin: 12px 0; }
        #shopSearch { width: 260px; }
        #shopCategoryFilter { min-width: 180px; }
        #shopMessage { min-height: 20px; margin: 8px 0; font-weight: bold; }
        #shopModal { display: none; position: fixed; left: 0; top: 0; right: 0; bottom: 0; background: rgba(0, 0, 0, 0.45); z-index: 1000; overflow: auto; }
        #shopForm { background: #FFF; max-width: 1150px; margin: 30px auto; padding: 14px 18px; border-radius: 6px; box-shadow: 0 6px 30px rgba(0, 0, 0, 0.4); }
        #shopForm h3 { margin-top: 0; }
        #shopForm fieldset { display: block; margin: 8px 0; padding: 8px 10px; border: 1px solid #C4C4C4; }
        #shopForm legend { font-weight: bold; color: #15222E; }
        #shopForm label { display: inline-block; vertical-align: top; margin: 4px 10px 4px 0; width: 230px; }
        #shopForm label > span.fieldName { display: block; font-weight: bold; }
        .groupHelp { color: #444; font-size: 12px; margin: 0 0 6px 0; line-height: 1.5; }
        .fieldHelp { display: block; color: #777; font-size: 11px; line-height: 1.35; margin-top: 2px; }
        .priceHint { display: block; color: #0055AA; font-size: 11px; font-weight: bold; }
        .packRow { border-top: 1px dashed #DDD; padding-top: 4px; }
        #shopPreview { background: #F4F8EC; border: 1px solid #B0D551; padding: 6px 10px; margin: 8px 0; }
        .shopPrice { white-space: nowrap; font-size: 12px; }
        #shopModeBar { float: right; }
        #shopModeBar input { padding: 3px 10px; border: 1px solid #15222E; background: #FFF; cursor: pointer; }
        #shopModeBar input.current { background: #15222E; color: #B0D551; }
        #shopModeNote { color: #996600; margin: 4px 0; }
        #shopSimple .row { margin: 10px 0; }
        #shopSimple .row > b { display: inline-block; width: 110px; vertical-align: top; }
        #shopSimple .head { display: flex; align-items: center; gap: 10px; font-size: 15px; }
        #shopSimple .head img { width: 48px; height: 48px; object-fit: contain; }
        #shopSimple .muted { color: #777; font-size: 12px; }
        #shopSimple .pack { margin: 4px 0 4px 114px; }
        #shopSimple .pack input[type=number] { width: 80px; }
        #shopSimple .packs { display: inline-block; }
        #shopForm #shopSimple label { display: inline; width: auto; margin: 0; }
        #shopSimple .muted a { color: #0055AA; text-decoration: underline; }
        #shopForm input[type=number] { width: 105px; }
        #shopForm input[type=datetime-local] { width: 205px; }
        #shopPager { margin: 10px 0; }
        #shopTable { width: 100%; border-collapse: collapse; }
        #shopTable th, #shopTable td { border: 1px solid #C4C4C4; padding: 5px; text-align: left; }
        #shopTable th { background: #15222E; color: #B0D551; }
        #shopTable tr:nth-child(even) { background: #F2F2F2; }
        .shopItemInfo { display: flex; align-items: center; gap: 8px; min-width: 180px; }
        .shopItemIcon { width: 40px; height: 40px; object-fit: contain; }
        .shopStatus.ok { color: #006600; }
        .shopStatus.error { color: #CC0000; }
        .shopActions { white-space: nowrap; }
        .saleOn { color: #006600; font-weight: bold; }
        .saleHidden { color: #886600; }
        .saleOff { color: #999999; }
    </style>
</asp:Content>
<asp:Content ID="Content2" ContentPlaceHolderID="MainContent" runat="server">
    <h2>Quản lý shop</h2>
    <p>Chỉnh sửa các dòng hàng bán và giá trong bảng Shop. “Được bán” thêm mục vào danh sách ShopGoodsShowList để game cho phép mua.
        Thay đổi được lưu vào database; game server có thể cần nạp lại shop hoặc khởi động lại để nhận dữ liệu mới.</p>
    <div id="shopTools">
        <input type="button" id="newShopItem" value="Thêm món" />
        <input type="search" id="shopSearch" placeholder="Lọc ID, tên, ShopID hoặc TemplateID" />
        <label for="shopCategoryFilter">Danh mục:</label>
        <select id="shopCategoryFilter"><option value="">Tất cả danh mục</option></select>
        <label for="shopSaleFilter">Đang bán:</label>
        <select id="shopSaleFilter">
            <option value="">Tất cả</option>
            <option value="on">Đang bán</option>
            <option value="hidden">Tab ẩn (hệ thống)</option>
            <option value="off">Không bán</option>
        </select>
        <span id="shopCount"></span>
    </div>
    <div id="shopPager">
        <input type="button" id="shopPreviousPage" value="Trang trước" />
        <span id="shopPageInfo"></span>
        <input type="button" id="shopNextPage" value="Trang sau" />
        <label for="shopPageSize">Số dòng/trang:</label>
        <select id="shopPageSize">
            <option value="25">25</option>
            <option value="50">50</option>
            <option value="100">100</option>
        </select>
    </div>
    <div id="shopMessage"></div>
    <div id="shopModal">
    <section id="shopForm">
        <div id="shopModeBar"><input type="button" data-mode="simple" value="Đơn giản" /><input type="button" data-mode="expert" value="Chuyên sâu" /></div>
        <h3 id="shopFormTitle"></h3>
        <div id="shopModeNote"></div>
        <div id="shopSimple"></div>
        <div id="shopFields"></div>
        <div id="shopPreview"></div>
        <p>
            <input type="button" id="saveShopItem" value="Lưu" />
            <input type="button" id="cancelShopItem" value="Huỷ" />
            <span id="shopFormMessage"></span>
        </p>
    </section>
    </div>
    <div style="overflow-x:auto">
        <table id="shopTable">
            <thead>
                <tr><th>ID</th><th>Item</th><th>Danh mục</th><th>ShopID</th><th>TemplateID</th><th>Sort</th><th>Giá bán</th><th>Được bán</th><th>Đang bán</th><th>Thời hạn</th><th></th></tr>
            </thead>
            <tbody></tbody>
        </table>
    </div>

    <script type="text/javascript">
        $(function () {
            var $j = jQuery;
            var rows = [];
            var current = null;
            var editing = false;
            var currentPage = 1;
            var pageSize = 25;
            // Field help comes from the code that reads these columns: the client (ShopItemInfo.as, ShopGoodItem.as)
            // and the server (UserBuyItemHandler.cs, ItemInfo.GetItemPrice, ShopMgr.CanBuy).
            var packHelp = "Mỗi dòng bán có tối đa 3 gói để người chơi chọn khi mua, ví dụ A = 7 ngày, B = 30 ngày, C = vĩnh viễn. " +
                "<b>Unit</b> = thời hạn của gói: số ngày dùng (BuyType 0) hoặc số lượng nhận được (BuyType 1); 0 = vĩnh viễn; -1 = tắt gói. " +
                "Giá của một gói là tổng của tối đa 3 khoản: <b>Price 1/2/3</b> = loại tiền của khoản đó, <b>Value 1/2/3</b> = số tiền phải trả. " +
                "Thường chỉ dùng khoản 1; khoản 2, 3 để bắt trả thêm loại tiền khác (vd 100 Xu + 2 Huân chương). Khoản có Value 0 không tính. " +
                "Loại tiền: -1 Xu, -2 Vàng, -3 Công trạng, -4 Lễ kim, -6 Điểm tích luỹ, -8 Điểm pet, -9 Điểm sát thương (World Boss); " +
                "số dương = TemplateID của item dùng để trả (11408 = Huân chương), khi đó Value là số cái.";
            function packFields(p) {
                return [
                    [p + "Unit", "Unit (thời hạn / số lượng)", "number", "Ngày hoặc số lượng tuỳ BuyType. 0 = vĩnh viễn, -1 = tắt gói " + p + "."],
                    [p + "Price1", "Price 1 (loại tiền khoản 1)", "price", ""], [p + "Value1", "Value 1 (số tiền khoản 1)", "number", "Số tiền / số item phải trả."],
                    [p + "Price2", "Price 2 (loại tiền khoản 2)", "price", ""], [p + "Value2", "Value 2 (số tiền khoản 2)", "number", "0 = không có khoản 2."],
                    [p + "Price3", "Price 3 (loại tiền khoản 3)", "price", ""], [p + "Value3", "Value 3 (số tiền khoản 3)", "number", "0 = không có khoản 3."]
                ];
            }
            var fieldGroups = [
                ["Thông tin", "Một dòng bán = một món (TemplateID) được bán ở một shop (ShopID), với tối đa 3 gói giá A/B/C.", [
                    ["ID", "ID dòng bán", "number", "Mã duy nhất của dòng. Quy ước: TemplateID × 100 + ShopID. Không đổi được sau khi tạo."],
                    ["TemplateID", "TemplateID (món bán)", "number", "ID món trong Shop_Goods (xem trang Items)."],
                    ["ShopID", "ShopID (nhóm cửa hàng)", "number", "1, 3, 4 = shop thường. 11–15 = shop Guild (cần cấp shop guild và đóng góp). 20 = nhận miễn phí, giới hạn mỗi ngày. 2 = không mua được qua shop (chỉ để tính năng khác đọc giá)."],
                    ["BuyType", "BuyType", "number", "Cách hiểu Unit của các gói: 0 = số ngày dùng, 1 = số lượng."],
                    ["Sort", "Sort (thứ tự)", "number", "Số lớn xếp trước. Hai dòng trùng ID thì dòng Sort lớn được dùng."],
                    ["Label", "Label (nhãn góc ô hàng)", "decimal", "0 = không nhãn. 1, 2, 3… = các nhãn có sẵn trong client (Hot, Mới, Giảm giá…)."],
                    ["Beat", "Beat (hệ số giá)", "decimal", "Mọi Value được nhân với số này. 1 = giá gốc, 0.8 = giảm 20%."],
                    ["GroupID", "GroupID", "number", "Game không dùng. Để 0."]
                ]],
                ["Bán ở đâu, khi nào", "Người chơi chỉ mua được khi dòng nằm trong một tab và đang trong thời gian bán.", [
                    ["ShowInShop", "Có trong tab", "checkbox", "Bỏ chọn = gỡ khỏi mọi tab: người chơi không mua được qua shop."],
                    ["ShowType", "Tab", "tab", "Tab ẩn (Gia hạn, Mua nhanh…) không hiện trong shop nhưng vẫn mua được qua nút mua nhanh / gia hạn."],
                    ["StartDate", "Bắt đầu bán", "datetime-local", ""], ["EndDate", "Ngừng bán", "datetime-local", "Hết thời điểm này thì không mua được nữa."],
                    ["LimitCount", "LimitCount (giới hạn)", "number", "Số lượng giới hạn; -1 = không giới hạn."],
                    ["IsContinue", "Cho gia hạn", "checkbox", "Món hết hạn có thể gia hạn bằng giá của dòng này."],
                    ["IsBind", "IsBind (khoá)", "number", "1 = món mua về bị khoá (không giao dịch được), 0 = không khoá."],
                    ["IsCheap", "IsCheap", "checkbox", "Game không dùng."], ["IsVouch", "IsVouch", "number", "Game không dùng. Để 0."]
                ]],
                ["Gói A", packHelp, packFields("A")],
                ["Gói B", "Giống gói A. Unit = -1 nếu không bán gói này.", packFields("B")],
                ["Gói C", "Giống gói A. Unit = -1 nếu không bán gói này.", packFields("C")]
            ];
            var currencyNames = { "-1": "Xu", "-2": "Vàng", "-3": "Công trạng", "-4": "Lễ kim", "-6": "Điểm tích luỹ", "-8": "Điểm pet", "-9": "Điểm sát thương" };
            var currencyItems = { 11408: "Huân chương" };
            function currencyName(code) {
                code = Number(code);
                if (currencyNames.hasOwnProperty(String(code))) { return currencyNames[String(code)]; }
                if (code > 0) { return currencyItems[code] || ("item " + code); }
                return null;
            }
            // "A: 7 ngày — 100 Xu" lines, as the client shows the packs (Value × Beat; Unit -1 = no pack).
            function priceLines(item) {
                var lines = [];
                var beat = Number(item.Beat) || 1;
                $j.each(["A", "B", "C"], function (_, p) {
                    var unit = Number(item[p + "Unit"]);
                    if (unit === -1) { return; }
                    var parts = [];
                    for (var i = 1; i <= 3; i++) {
                        var value = Number(item[p + "Value" + i]);
                        if (value > 0) {
                            var name = currencyName(item[p + "Price" + i]);
                            parts.push(Math.round(value * beat) + " " + (name || ("(mã " + item[p + "Price" + i] + ": server không trừ)")));
                        }
                    }
                    if (!parts.length) { return; }
                    var time = unit === 0 ? "Vĩnh viễn" : unit + (Number(item.BuyType) === 1 ? " cái" : " ngày");
                    lines.push(p + ": " + time + " — " + parts.join(" + "));
                });
                return lines;
            }

            function call(method, data, done, fail) {
                $j.ajax({
                    type: "POST",
                    url: "mainRequest.ashx/" + method,
                    data: JSON.stringify(data),
                    contentType: "application/json; charset=utf-8",
                    dataType: "json",
                    success: function (result) { done(result.d); },
                    error: fail
                });
            }

            function setMessage(text, ok) {
                $j("#shopMessage").text(text).attr("class", ok ? "shopStatus ok" : "shopStatus error");
            }

            function makeForm() {
                var target = $j("#shopFields").empty();
                $j.each(fieldGroups, function (_, group) {
                    var fieldset = $j("<fieldset></fieldset>").append($j("<legend></legend>").text(group[0]));
                    fieldset.append($j("<div class=\"groupHelp\"></div>").html(group[1]));
                    $j.each(group[2], function (i, field) {
                        var input;
                        if (field[2] === "tab") {
                            input = $j("<select></select>");
                            $j.each(tabNames, function (id, name) { input.append($j("<option></option>").val(id).text(id + " — " + name)); });
                            $j.each(hiddenTabs, function (id, name) { input.append($j("<option></option>").val(id).text(id + " — " + name + " (ẩn)")); });
                        } else {
                            input = $j("<input />");
                            if (field[2] === "checkbox") {
                                input.attr("type", "checkbox");
                            } else if (field[2] === "datetime-local") {
                                input.attr({ type: "datetime-local", step: "1" });
                            } else {
                                input.attr({ type: "number", step: field[2] === "decimal" ? "any" : "1" });
                            }
                        }
                        input.attr({ id: "shop_" + field[0], "data-key": field[0], "data-type": field[2] === "price" || field[2] === "tab" ? "number" : field[2] });
                        var label = $j("<label></label>").append($j("<span class=\"fieldName\"></span>").text(field[1])).append(input);
                        if (field[2] === "price") {
                            label.append($j("<span class=\"priceHint\"></span>").attr("id", "hint_" + field[0]));
                        }
                        if (field[3]) { label.append($j("<span class=\"fieldHelp\"></span>").text(field[3])); }
                        // One row for the pack's Unit, then one row per charge (Price n + Value n).
                        if (/(Unit|Price[123])$/.test(field[0])) { fieldset.append($j("<div class=\"packRow\"></div>")); }
                        fieldset.append(label);
                    });
                    target.append(fieldset);
                });
                $j("#shopFields").off("input change").on("input change", "input, select", updateHints);
            }

            // The meaning of each Price box and what players will see, while editing.
            function updateHints() {
                var data = collectForm();
                $j("#shopFields [id^=hint_]").each(function () {
                    var key = this.id.substring(5);
                    var name = currencyName(data[key]);
                    $j(this).text(name ? "= " + name : "mã " + data[key] + ": server không trừ tiền này");
                });
                var lines = priceLines(data);
                $j("#shopPreview").html("<b>Người chơi sẽ thấy:</b> " + (lines.length ? lines.join(" &nbsp;|&nbsp; ") : "không có gói nào có giá (miễn phí / không mua được)"));
            }

            function collectForm() {
                var data = $j.extend({}, current);
                $j("#shopFields [data-key]").each(function () {
                    var input = $j(this);
                    var key = input.attr("data-key");
                    var type = input.attr("data-type");
                    if (type === "checkbox") {
                        data[key] = input.prop("checked");
                    } else if (type === "number" || type === "decimal") {
                        data[key] = input.val() === "" ? 0 : Number(input.val());
                    } else {
                        data[key] = input.val();
                    }
                });
                return data;
            }

            function closeForm() { $j("#shopModal").hide(); }

            function dateValue(value) {
                return value ? String(value).replace(" ", "T").substring(0, 19) : "";
            }

            function renderCategories() {
                var selected = $j("#shopCategoryFilter").val();
                var categories = {};
                $j.each(rows, function (_, item) {
                    var id = item.CategoryID == null ? "0" : String(item.CategoryID);
                    var name = item.CategoryName || (id === "0" ? "Chưa phân loại" : "Danh mục " + id);
                    categories[id] = name;
                });
                var ids = [];
                for (var id in categories) {
                    if (Object.prototype.hasOwnProperty.call(categories, id)) { ids.push(id); }
                }
                ids.sort(function (a, b) { return Number(a) - Number(b); });
                var select = $j("#shopCategoryFilter").empty().append($j("<option></option>").val("").text("Tất cả danh mục"));
                $j.each(ids, function (_, categoryId) {
                    select.append($j("<option></option>").val(categoryId).text(categories[categoryId]));
                });
                if (selected !== null && Object.prototype.hasOwnProperty.call(categories, selected)) {
                    select.val(selected);
                }
            }

            // ---- Simple mode: tab, sale time, up to 3 packs (one charge each), bind / renew / label / limit.
            // Rows it cannot show (several charges in a pack, Beat other than 1, a free or unknown-currency pack)
            // open in expert mode so that saving never drops a setting.
            var mode = localStorage.getItem("shopEditMode") === "expert" ? "expert" : "simple";
            var simpleCurrencies = [[-1, "Xu"], [-2, "Vàng"], [-3, "Công trạng"], [-4, "Lễ kim"], [11408, "Huân chương"], [-6, "Điểm tích luỹ"], [-8, "Điểm pet"], [-9, "Điểm sát thương"]];
            // ShopGoodItem.as: the label icon's frames (shop.xml shop.GoodLabelIcon).
            var labelNames = [[0, "Không"], [1, "Mới"], [2, "Hot"], [3, "Đề xuất"], [4, "Giảm giá"], [5, "Có thời hạn"], [6, "Giới hạn số lượng"], [7, "Miễn phí"]];
            var NO_TAB = "none";
            var FOREVER = "2050-01-01T00:00:00";

            function isCurrencyListed(code) {
                return simpleCurrencies.some(function (c) { return c[0] === Number(code); });
            }

            function packOn(d, p) {
                return Number(d[p + "Unit"]) !== -1;
            }

            // Why the row cannot be edited in simple mode, or "" when it can.
            function simpleProblem(d) {
                if (Number(d.Beat) !== 1) { return "Beat (hệ số giá) khác 1"; }
                var problem = "";
                $j.each(["A", "B", "C"], function (_, p) {
                    if (problem || !packOn(d, p)) { return; }
                    if (Number(d[p + "Value2"]) > 0 || Number(d[p + "Value3"]) > 0) { problem = "gói " + p + " trả bằng nhiều loại tiền"; return; }
                    if (editing && Number(d[p + "Value1"]) <= 0) { problem = "gói " + p + " không có giá (miễn phí)"; return; }
                    if (!isCurrencyListed(d[p + "Price1"])) { problem = "gói " + p + " dùng loại tiền mã " + d[p + "Price1"]; }
                });
                return problem;
            }

            // ShopID from the tab: guild tabs 50-54 are guild shops 11-15; reward tabs keep their own shop.
            function shopIdForTab(tab, old) {
                tab = Number(tab);
                if (tab >= 50 && tab <= 54) { return tab - 39; }
                if (tab === 72 || tab === 91 || tab === 110) { return tab; }
                return [1, 3, 4].indexOf(Number(old)) >= 0 ? Number(old) : 1;
            }

            function itemTitle(d) {
                var row = null;
                for (var i = 0; i < rows.length; i++) { if (rows[i].TemplateID === Number(d.TemplateID)) { row = rows[i]; break; } }
                return row;
            }

            function packRow(p, d) {
                var unitKind = Number(d[p + "Unit"]) === 0 ? "forever" : (Number(d.BuyType) === 1 ? "count" : "days");
                var row = $j("<div class=\"pack\"></div>").attr("data-pack", p);
                var amount = $j("<input type=\"number\" class=\"pAmount\" min=\"1\" />").val(Number(d[p + "Unit"]) > 0 ? d[p + "Unit"] : 7);
                var kind = $j("<select class=\"pKind\"><option value=\"days\">ngày</option><option value=\"count\">cái</option><option value=\"forever\">vĩnh viễn</option></select>").val(unitKind);
                var price = $j("<input type=\"number\" class=\"pPrice\" min=\"1\" />").val(Number(d[p + "Value1"]) || "");
                var currency = $j("<select class=\"pCurrency\"></select>");
                $j.each(simpleCurrencies, function (_, c) { currency.append($j("<option></option>").val(c[0]).text(c[1])); });
                currency.val(isCurrencyListed(d[p + "Price1"]) ? Number(d[p + "Price1"]) : -1);
                var remove = $j("<input type=\"button\" value=\"✕\" title=\"Bỏ gói này\" />").click(function () { row.remove(); refreshSimple(); });
                function syncAmount() { amount.toggle(kind.val() !== "forever"); }
                kind.change(syncAmount);
                syncAmount();
                return row.append(amount, " ", kind, " &nbsp; giá ", price, " ", currency, " ", remove);
            }

            function renderSimple() {
                var d = current;
                var box = $j("#shopSimple").empty();
                var known = itemTitle(d);
                var head = $j("<div class=\"head\"></div>");
                if (editing) {
                    head.append($j("<img />").attr("src", (known && known.IconUrl) || "../Images/7road.png").on("error", function () { $j(this).off("error").attr("src", "../Images/7road.png"); }));
                    head.append($j("<div></div>").append($j("<b></b>").text(known ? known.ItemName : "Item " + d.TemplateID))
                        .append($j("<div class=\"muted\"></div>").text("TemplateID " + d.TemplateID + (known && known.CategoryName ? " · " + known.CategoryName : "") + " · ID dòng " + d.ID + " · ShopID " + d.ShopID)));
                } else {
                    head.append($j("<b>TemplateID món bán:</b>")).append($j("<input type=\"number\" id=\"s_TemplateID\" />").val(d.TemplateID))
                        .append($j("<span class=\"muted\">ID dòng tự đặt = TemplateID × 100 + ShopID. Tìm TemplateID ở trang Items.</span>"));
                }
                box.append(head);

                var tab = $j("<select id=\"s_Tab\"></select>").append($j("<option></option>").val(NO_TAB).text("— Không bán (gỡ khỏi tab) —"));
                $j.each(tabNames, function (id, name) { tab.append($j("<option></option>").val(id).text(name)); });
                $j.each(hiddenTabs, function (id, name) { tab.append($j("<option></option>").val(id).text(name + " (ẩn)")); });
                tab.val(d.ShowInShop ? String(d.ShowType) : NO_TAB);
                box.append($j("<div class=\"row\"></div>").append("<b>Bán ở tab</b>", tab));

                var always = dateValue(d.EndDate).substring(0, 4) >= "2049";
                var when = $j("<div class=\"row\"></div>").append("<b>Thời gian</b>")
                    .append($j("<label><input type=\"radio\" name=\"s_When\" value=\"always\" /> Luôn bán</label>"))
                    .append(" &nbsp; ")
                    .append($j("<label><input type=\"radio\" name=\"s_When\" value=\"range\" /> Từ </label>"))
                    .append($j("<input type=\"datetime-local\" step=\"1\" id=\"s_Start\" />").val(dateValue(d.StartDate)))
                    .append(" đến ")
                    .append($j("<input type=\"datetime-local\" step=\"1\" id=\"s_End\" />").val(dateValue(d.EndDate)));
                when.find("input[value=" + (always ? "always" : "range") + "]").prop("checked", true);
                box.append(when);

                var packs = $j("<div class=\"packs\" id=\"s_Packs\"></div>");
                $j.each(["A", "B", "C"], function (_, p) { if (packOn(d, p)) { packs.append(packRow(p, d)); } });
                var add = $j("<input type=\"button\" id=\"s_AddPack\" value=\"+ Thêm gói\" />").click(function () {
                    var blank = { BuyType: d.BuyType, AUnit: 30, AValue1: "", APrice1: -1 };
                    $j("#s_Packs").append(packRow("A", blank));
                    refreshSimple();
                });
                var presets = $j("<span class=\"muted\"> nhanh: </span>");
                $j.each([[7, "days", "7 ngày"], [30, "days", "30 ngày"], [0, "forever", "Vĩnh viễn"], [1, "count", "1 cái"], [10, "count", "10 cái"]], function (_, pr) {
                    $j("<a href=\"javascript:void(0)\"></a>").text(pr[2]).css("margin-right", "8px").click(function () {
                        var blank = { BuyType: pr[1] === "count" ? 1 : 0, AUnit: pr[0], AValue1: "", APrice1: -1 };
                        $j("#s_Packs").append(packRow("A", blank));
                        refreshSimple();
                    }).appendTo(presets);
                });
                box.append($j("<div class=\"row\"></div>").append("<b>Gói giá</b>", packs));
                box.append($j("<div class=\"pack\"></div>").append(add, presets, $j("<span class=\"muted\"> (tối đa 3 gói; mỗi gói là một lựa chọn khi mua)</span>")));

                var label = $j("<select id=\"s_Label\"></select>");
                $j.each(labelNames, function (_, l) { label.append($j("<option></option>").val(l[0]).text(l[1])); });
                label.val(Number(d.Label) || 0);
                var limit = $j("<input type=\"number\" id=\"s_Limit\" min=\"1\" placeholder=\"không giới hạn\" style=\"width:110px\" />").val(Number(d.LimitCount) > 0 ? d.LimitCount : "");
                box.append($j("<div class=\"row\"></div>").append("<b>Tuỳ chọn</b>")
                    .append($j("<label><input type=\"checkbox\" id=\"s_Bind\" /> Khoá khi mua</label>")).append(" &nbsp; ")
                    .append($j("<label><input type=\"checkbox\" id=\"s_Continue\" /> Cho gia hạn</label>")).append(" &nbsp; Nhãn ")
                    .append(label).append(" &nbsp; Giới hạn số lượng ").append(limit));
                $j("#s_Bind").prop("checked", Number(d.IsBind) === 1);
                $j("#s_Continue").prop("checked", !!d.IsContinue);
                box.off("input change").on("input change", refreshSimple);
                refreshSimple();
            }

            // Reads the simple form into a full row; a string is an error to show.
            function collectSimple() {
                var d = $j.extend({}, current);
                if (!editing) {
                    d.TemplateID = parseInt($j("#s_TemplateID").val(), 10) || 0;
                    if (d.TemplateID <= 0) { return "Nhập TemplateID của món bán."; }
                }
                var tab = $j("#s_Tab").val();
                d.ShowInShop = tab !== NO_TAB;
                if (d.ShowInShop) { d.ShowType = Number(tab); }
                d.ShopID = shopIdForTab(d.ShowInShop ? d.ShowType : 0, current.ShopID);
                if ($j("input[name=s_When]:checked").val() === "always") {
                    d.EndDate = FOREVER;
                    if (!d.StartDate || dateValue(d.StartDate) > new Date().toISOString().substring(0, 19)) { d.StartDate = "2000-01-01T00:00:00"; }
                } else {
                    d.StartDate = $j("#s_Start").val();
                    d.EndDate = $j("#s_End").val();
                    if (!d.StartDate || !d.EndDate) { return "Nhập ngày bắt đầu và kết thúc."; }
                }
                var packs = $j("#s_Packs .pack");
                if (packs.length === 0) { return "Cần ít nhất một gói giá."; }
                if (packs.length > 3) { return "Tối đa 3 gói."; }
                var kinds = {};
                var error = "";
                $j.each(["A", "B", "C"], function (i, p) {
                    d[p + "Price2"] = -1; d[p + "Value2"] = 0; d[p + "Price3"] = -1; d[p + "Value3"] = 0;
                    var row = packs.eq(i);
                    if (!row.length) { d[p + "Unit"] = -1; d[p + "Price1"] = -1; d[p + "Value1"] = 0; return; }
                    var kind = row.find(".pKind").val();
                    var amount = parseInt(row.find(".pAmount").val(), 10) || 0;
                    var price = parseInt(row.find(".pPrice").val(), 10) || 0;
                    if (kind !== "forever" && amount <= 0) { error = error || "Gói " + (i + 1) + ": nhập số ngày / số lượng."; }
                    if (price <= 0) { error = error || "Gói " + (i + 1) + ": nhập giá."; }
                    if (kind !== "forever") { kinds[kind] = true; }
                    d[p + "Unit"] = kind === "forever" ? 0 : amount;
                    d[p + "Price1"] = Number(row.find(".pCurrency").val());
                    d[p + "Value1"] = price;
                });
                if (error) { return error; }
                if (kinds.days && kinds.count) { return "Một dòng không thể vừa bán theo ngày vừa theo số lượng (BuyType chung cho cả dòng)."; }
                d.BuyType = kinds.count ? 1 : 0;
                d.IsBind = $j("#s_Bind").prop("checked") ? 1 : 0;
                d.IsContinue = $j("#s_Continue").prop("checked");
                d.Label = Number($j("#s_Label").val());
                d.LimitCount = parseInt($j("#s_Limit").val(), 10) > 0 ? parseInt($j("#s_Limit").val(), 10) : -1;
                if (!editing) {
                    d.ID = d.TemplateID * 100 + d.ShopID;
                    for (var n = 1; rows.some(function (r) { return r.ID === d.ID; }) && n < 1000; n++) { d.ID = d.TemplateID * 1000 + n; }
                }
                return d;
            }

            function refreshSimple() {
                $j("#s_AddPack").prop("disabled", $j("#s_Packs .pack").length >= 3);
                var d = collectSimple();
                if (typeof d === "string") {
                    $j("#shopPreview").html("<b>Chưa đủ:</b> ").append(document.createTextNode(d));
                    return;
                }
                var lines = priceLines(d);
                $j("#shopPreview").html("<b>Người chơi sẽ thấy:</b> " + (lines.length ? lines.join(" &nbsp;|&nbsp; ") : "—") +
                    (d.ShowInShop ? " &nbsp;·&nbsp; tab " : " &nbsp;·&nbsp; ") + (d.ShowInShop ? (tabNames[d.ShowType] || hiddenTabs[d.ShowType] || d.ShowType) : "<b>không bán</b>"));
            }

            function fillExpert() {
                makeForm();
                $j.each(fieldGroups, function (_, group) {
                    $j.each(group[2], function (_, field) {
                        var input = $j("#shop_" + field[0]);
                        var value = current[field[0]];
                        if (field[2] === "checkbox") {
                            input.prop("checked", !!value);
                        } else {
                            input.val(field[2] === "datetime-local" ? dateValue(value) : (value == null ? "" : value));
                        }
                    });
                });
                $j("#shop_ID").prop("readonly", editing);
                updateHints();
            }

            // Shows the form in mode m, carrying over what was typed in the other one.
            function showMode(m, fromOpen) {
                if (!fromOpen) {
                    var taken = $j("#shopSimple").is(":visible") ? collectSimple() : collectForm();
                    if (typeof taken === "string") { $j("#shopFormMessage").text(taken); return; }
                    current = taken;
                }
                var note = "";
                if (m === "simple") {
                    var problem = simpleProblem(current);
                    if (problem) { note = "Dòng này có cài đặt nâng cao (" + problem + "), chỉ sửa được ở chế độ Chuyên sâu."; m = "expert"; }
                }
                $j("#shopModeNote").text(note);
                $j("#shopModeBar input").each(function () { $j(this).toggleClass("current", $j(this).attr("data-mode") === m); });
                $j("#shopSimple").toggle(m === "simple");
                $j("#shopFields").toggle(m === "expert");
                $j("#shopFormMessage").text("");
                if (m === "simple") { renderSimple(); } else { fillExpert(); }
            }

            function openForm(item, isUpdate) {
                current = $j.extend({}, item);
                editing = isUpdate;
                $j("#shopFormTitle").text(isUpdate ? "Sửa món ID " + item.ID : "Thêm món mới");
                $j("#shopModal").show().scrollTop(0);
                showMode(mode, true);
            }

            // ShopType.as: the tabs the client shows. Other types are used by the game itself
            // (renew, room props, mini-game/world boss rewards, farm, quick buy) and never listed.
            var tabNames = {
                1: "Đề xuất (Nam)", 2: "Đề xuất (Nữ)", 3: "Giảm giá (Nam)", 4: "Giảm giá (Nữ)",
                5: "Vũ khí (Nam)", 6: "Vũ khí (Nữ)", 7: "Quần áo (Nam)", 8: "Quần áo (Nữ)", 9: "Nón (Nam)", 10: "Nón (Nữ)",
                11: "Kính (Nam)", 12: "Kính (Nữ)", 13: "Trang sức (Nam)", 14: "Trang sức (Nữ)", 15: "Set (Nam)", 16: "Set (Nữ)",
                17: "Tóc (Nam)", 18: "Tóc (Nữ)", 19: "Cánh (Nam)", 20: "Cánh (Nữ)", 21: "Mắt (Nam)", 22: "Mắt (Nữ)",
                23: "Trang điểm (Nam)", 24: "Trang điểm (Nữ)", 25: "Đạo cụ (Nam)", 26: "Đạo cụ (Nữ)", 27: "Bong bóng (Nam)", 28: "Bong bóng (Nữ)",
                29: "Quà - Tất cả (Nam)", 30: "Quà - Tất cả (Nữ)", 31: "Quà - Quần áo (Nam)", 32: "Quà - Quần áo (Nữ)",
                33: "Quà - Vũ khí (Nam)", 34: "Quà - Vũ khí (Nữ)", 35: "Quà - Làm đẹp (Nam)", 36: "Quà - Làm đẹp (Nữ)",
                37: "Quà - Đạo cụ (Nam)", 38: "Quà - Đạo cụ (Nữ)", 39: "Huân chương - Tất cả (Nam)", 40: "Huân chương - Tất cả (Nữ)",
                41: "Huân chương - Quần áo (Nam)", 42: "Huân chương - Quần áo (Nữ)", 43: "Huân chương - Vũ khí (Nam)", 44: "Huân chương - Vũ khí (Nữ)",
                45: "Huân chương - Làm đẹp (Nam)", 46: "Huân chương - Làm đẹp (Nữ)", 47: "Huân chương - Đạo cụ (Nam)", 48: "Huân chương - Đạo cụ (Nữ)",
                50: "Guild cấp 1", 51: "Guild cấp 2", 52: "Guild cấp 3", 53: "Guild cấp 4", 54: "Guild cấp 5", 55: "Khuyến mãi",
                57: "Hàng hot", 58: "Hoa", 59: "Bánh", 60: "Đồ chơi", 61: "Hàng hiếm", 62: "Lễ hội", 63: "Bán chạy (Nam)", 64: "Bán chạy (Nữ)",
                65: "Nhận miễn phí (Nam)", 66: "Nhận miễn phí (Nữ)", 67: "BXH nổi tiếng (Nam)", 68: "BXH nổi tiếng (Nữ)",
                69: "BXH khen (Nam)", 70: "BXH khen (Nữ)", 71: "Cưới"
            };
            var hiddenTabs = {
                49: "Gia hạn", 56: "Đạo cụ phòng", 72: "Thưởng mini game", 88: "Hạt giống", 89: "Phân bón", 91: "Thưởng World Boss",
                92: "Trứng pet", 99: "Ẩn", 110: "Ẩn", 200: "Mua nhanh"
            };

            // "on": in a tab players see and inside its dates; "hidden": only in a tab the game uses itself; "off": neither.
            function saleState(item) {
                if (!item.ShowInShop || item.ShowType == null) { return { key: "off", text: "Không — không có tab" }; }
                var now = new Date();
                var start = item.StartDate ? new Date(dateValue(item.StartDate)) : null;
                var end = item.EndDate ? new Date(dateValue(item.EndDate)) : null;
                if (end && end <= now) { return { key: "off", text: "Không — hết hạn " + dateValue(item.EndDate).substring(0, 10) }; }
                if (start && start > now) { return { key: "off", text: "Chưa mở — từ " + dateValue(item.StartDate).substring(0, 10) }; }
                if (Object.prototype.hasOwnProperty.call(hiddenTabs, item.ShowType)) {
                    return { key: "hidden", text: "Tab ẩn: " + hiddenTabs[item.ShowType] };
                }
                return { key: "on", text: "Có — " + (tabNames[item.ShowType] || "Tab " + item.ShowType) };
            }

            function render() {
                var query = $j("#shopSearch").val().toLowerCase().trim();
                var categoryId = $j("#shopCategoryFilter").val();
                var saleFilter = $j("#shopSaleFilter").val();
                var filtered = $j.grep(rows, function (item) {
                    var itemCategory = item.CategoryID == null ? "0" : String(item.CategoryID);
                    var matchesCategory = !categoryId || itemCategory === categoryId;
                    var searchable = item.ID + " " + item.ShopID + " " + item.TemplateID + " " + (item.ItemName || "") + " " + (item.CategoryName || "");
                    if (saleFilter && saleState(item).key !== saleFilter) { return false; }
                    return matchesCategory && (!query || searchable.toLowerCase().indexOf(query) >= 0);
                });
                var pageCount = Math.max(1, Math.ceil(filtered.length / pageSize));
                currentPage = Math.min(Math.max(currentPage, 1), pageCount);
                var start = (currentPage - 1) * pageSize;
                var body = $j("#shopTable tbody").empty();
                $j.each(filtered.slice(start, start + pageSize), function (_, item) {
                    var row = $j("<tr></tr>");
                    row.append($j("<td></td>").text(item.ID));
                    var name = item.ItemName || "Không tìm thấy item";
                    var info = $j("<div class=\"shopItemInfo\"></div>");
                    var icon = $j("<img class=\"shopItemIcon\" />").attr({
                        src: item.IconUrl || "../Images/7road.png",
                        alt: name,
                        title: name
                    }).on("error", function () {
                        $j(this).off("error").attr("src", "../Images/7road.png");
                    });
                    info.append(icon).append($j("<span></span>").text(name));
                    row.append($j("<td></td>").append(info));
                    var categoryName = item.CategoryName || (item.CategoryID ? "Danh mục " + item.CategoryID : "Chưa phân loại");
                    row.append($j("<td></td>").text(categoryName));
                    row.append($j("<td></td>").text(item.ShopID));
                    row.append($j("<td></td>").text(item.TemplateID));
                    row.append($j("<td></td>").text(item.Sort));
                    var priceCell = $j("<td class=\"shopPrice\"></td>");
                    var lines = priceLines(item);
                    if (lines.length) {
                        $j.each(lines, function (i, line) { if (i) { priceCell.append("<br />"); } priceCell.append(document.createTextNode(line)); });
                    } else {
                        priceCell.text("—");
                    }
                    row.append(priceCell);
                    row.append($j("<td></td>").text(item.ShowInShop ? "Có" : "Không"));
                    var sale = saleState(item);
                    row.append($j("<td></td>").addClass(sale.key === "on" ? "saleOn" : (sale.key === "hidden" ? "saleHidden" : "saleOff")).text(sale.text));
                    row.append($j("<td></td>").text(dateValue(item.StartDate) + " — " + dateValue(item.EndDate)));
                    var actions = $j("<td class=\"shopActions\"></td>");
                    $j("<input type=\"button\" value=\"Sửa\" />").click(function () { openForm(item, true); }).appendTo(actions);
                    $j("<input type=\"button\" value=\"Xóa\" />").click(function () {
                        if (!confirm("Xóa món shop ID " + item.ID + "?")) { return; }
                        call("DeleteShopItem", { ID: item.ID }, function (result) {
                            setMessage(result.Message, result.Saved);
                            if (result.Saved) { load(); }
                        }, function () { setMessage("Không xóa được món shop.", false); });
                    }).appendTo(actions);
                    row.append(actions);
                    body.append(row);
                });
                var shownStart = filtered.length ? start + 1 : 0;
                var shownEnd = Math.min(start + pageSize, filtered.length);
                $j("#shopCount").text("Hiển thị " + shownStart + "–" + shownEnd + " / " + filtered.length + " món (tổng " + rows.length + ")");
                $j("#shopPageInfo").text("Trang " + currentPage + " / " + pageCount);
                $j("#shopPreviousPage").prop("disabled", currentPage <= 1);
                $j("#shopNextPage").prop("disabled", currentPage >= pageCount);
            }

            function load() {
                call("GetShopItems", {}, function (list) {
                    rows = list || [];
                    rows.sort(function (a, b) { return a.ShopID - b.ShopID || b.Sort - a.Sort || a.ID - b.ID; });
                    renderCategories();
                    currentPage = 1;
                    render();
                }, function () { setMessage("Không tải được dữ liệu shop.", false); });
            }

            $j("#newShopItem").click(function () {
                var now = new Date();
                var start = new Date(now.getTime() - now.getTimezoneOffset() * 60000).toISOString().substring(0, 19);
                openForm({
                    ID: "", ShopID: 1, GroupID: 0, TemplateID: "", BuyType: 0, IsContinue: true, IsBind: 0, IsVouch: 0,
                    Label: 0, Beat: 1, AUnit: 7, APrice1: -1, AValue1: 0, APrice2: -1, AValue2: 0, APrice3: -1, AValue3: 0,
                    BUnit: -1, BPrice1: -1, BValue1: 0, BPrice2: -1, BValue2: 0, BPrice3: -1, BValue3: 0,
                    CUnit: -1, CPrice1: -1, CValue1: 0, CPrice2: -1, CValue2: 0, CPrice3: -1, CValue3: 0,
                    IsCheap: false, LimitCount: -1, StartDate: start, EndDate: "2050-01-01T00:00:00",
                    Sort: 0, ShowInShop: true, ShowType: 25
                }, false);
            });
            $j("#cancelShopItem").click(closeForm);
            $j("#shopModal").on("mousedown", function (e) { if (e.target === this) { closeForm(); } });
            $j(document).on("keydown", function (e) { if (e.key === "Escape") { closeForm(); } });
            $j("#shopSearch").on("input", function () { currentPage = 1; render(); });
            $j("#shopCategoryFilter").change(function () { currentPage = 1; render(); });
            $j("#shopSaleFilter").change(function () { currentPage = 1; render(); });
            $j("#shopPageSize").change(function () {
                pageSize = parseInt($j(this).val(), 10) || 25;
                currentPage = 1;
                render();
            });
            $j("#shopPreviousPage").click(function () { if (currentPage > 1) { currentPage--; render(); } });
            $j("#shopNextPage").click(function () { currentPage++; render(); });
            $j("#shopModeBar input").click(function () {
                mode = $j(this).attr("data-mode");
                localStorage.setItem("shopEditMode", mode);
                showMode(mode, false);
            });
            $j("#saveShopItem").click(function () {
                var data = $j("#shopSimple").is(":visible") ? collectSimple() : collectForm();
                if (typeof data === "string") { $j("#shopFormMessage").text(data); return; }
                call("SaveShopItem", { Data: JSON.stringify(data), IsUpdate: editing }, function (result) {
                    $j("#shopFormMessage").text(result.Message);
                    if (result.Saved) {
                        setMessage(result.Message, true);
                        closeForm();
                        load();
                    }
                }, function () { $j("#shopFormMessage").text("Không lưu được món shop."); });
            });
            load();
        });
    </script>
</asp:Content>
