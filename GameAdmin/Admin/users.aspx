<%@ Page Title="" Language="C#" MasterPageFile="~/Site.Master" AutoEventWireup="true" %>
<asp:Content ID="Content1" ContentPlaceHolderID="HeadContent" runat="server">
    <style type="text/css">
        .users-bar { margin: 12px 0; }
        .users-bar input[type=text] { width: 260px; float: none; }
        .users-bar label { margin-left: 10px; }
        #usersMsg { min-height: 18px; font-weight: bold; color: #CC0000; }
        #usersInfo { margin: 6px 0; color: #333333; }
        table.users { border-collapse: collapse; width: 100%; font-size: 12px; }
        table.users th, table.users td { border: 1px solid #C4C4C4; padding: 3px 5px; white-space: nowrap; }
        table.users th { background: #15222E; color: #B0D551; text-align: left; }
        table.users td.num { text-align: right; }
        table.users tr:nth-child(even) td { background: #F2F2F2; }
        table.users tr:hover td { background: #D2FFA6; }
        .tag { display: inline-block; padding: 0 4px; margin-right: 3px; border-radius: 3px; font-size: 11px; color: #FFFFFF; }
        .tag.on { background: #2E8B57; }
        .tag.ban { background: #CC0000; }
        .tag.del { background: #777777; }
        .tag.new { background: #C08000; }
        .users-pager { margin: 10px 0; }
        .users-pager input { margin-right: 6px; }
    </style>
</asp:Content>
<asp:Content ID="Content2" ContentPlaceHolderID="MainContent" runat="server">
    <h2>Users</h2>
    <div class="users-bar">
        <input type="text" id="usersKeyword" placeholder="Tài khoản, tên nhân vật hoặc UserID" />
        <select id="usersOrder">
            <option value="new">Mới tạo trước</option>
            <option value="last">Đăng nhập gần nhất</option>
            <option value="online">Online trước</option>
            <option value="grade">Cấp cao nhất</option>
            <option value="power">Lực chiến cao nhất</option>
            <option value="money">Xu nhiều nhất</option>
            <option value="gold">Vàng nhiều nhất</option>
            <option value="id">UserID tăng dần</option>
        </select>
        <label><input type="checkbox" id="usersOnline" /> Chỉ online</label>
        <input type="button" id="usersSearch" value="Tìm" />
    </div>
    <div id="usersMsg"></div>
    <div id="usersInfo"></div>
    <table class="users">
        <thead>
            <tr>
                <th>UserID</th><th>Tài khoản</th><th>Nhân vật</th><th>Cấp</th><th>Lực chiến</th>
                <th>Xu</th><th>Vàng</th><th>Lễ kim</th><th>Guild</th><th>Trạng thái</th>
                <th>Đăng nhập cuối</th><th>Số lần</th><th>OnlineTime</th><th>IP</th><th>Ngày tạo</th><th></th>
            </tr>
        </thead>
        <tbody id="usersRows"></tbody>
    </table>
    <div class="users-pager">
        <input type="button" id="usersPrev" value="&laquo; Trước" />
        <span id="usersPage"></span>
        <input type="button" id="usersNext" value="Sau &raquo;" style="margin-left: 6px" />
    </div>

    <script type="text/javascript">
        $(function () {
            var $j = jQuery;
            var page = 1, pages = 1;

            function cell(text, cls) {
                return $j("<td/>").text(text === undefined || text === null ? "" : text).addClass(cls || "");
            }
            function num(n) {
                return (n || 0).toString().replace(/\B(?=(\d{3})+(?!\d))/g, ".");
            }
            function tag(text, cls, title) {
                return $j("<span/>").addClass("tag " + cls).text(text).attr("title", title || "");
            }

            function load(p) {
                $j("#usersMsg").text("");
                $j.ajax({
                    type: "POST",
                    url: "mainRequest.ashx/GetUsers",
                    data: JSON.stringify({
                        Keyword: $j("#usersKeyword").val(),
                        Order: $j("#usersOrder").val(),
                        Page: p,
                        OnlineOnly: $j("#usersOnline").is(":checked")
                    }),
                    contentType: "application/json; charset=utf-8",
                    dataType: "json",
                    success: function (result) { show(result.d); },
                    error: function () { $j("#usersMsg").text("Không tải được danh sách user."); }
                });
            }

            function show(r) {
                page = r.Page;
                pages = Math.max(1, Math.ceil(r.Total / r.PageSize));
                var from = r.Total === 0 ? 0 : (r.Page - 1) * r.PageSize + 1;
                $j("#usersInfo").text(num(r.Total) + " user" + (r.Total ? " (" + from + "–" + (from + r.Rows.length - 1) + ")" : ""));
                $j("#usersPage").text("Trang " + page + " / " + pages);
                $j("#usersPrev").prop("disabled", page <= 1);
                $j("#usersNext").prop("disabled", page >= pages);
                var body = $j("#usersRows").empty();
                $j.each(r.Rows, function (i, u) {
                    var state = $j("<td/>");
                    if (u.Online) state.append(tag("Online", "on"));
                    if (u.Banned) state.append(tag("Khoá", "ban", "Khoá đến " + u.ForbidDate));
                    if (u.Deleted) state.append(tag("Đã xoá", "del"));
                    if (!u.Created) state.append(tag("Chưa tạo NV", "new"));
                    var mail = $j("<a/>").attr("href", "sendMail5Item.aspx?user=" + encodeURIComponent(u.UserName)).text("Gửi mail");
                    $j("<tr/>")
                        .append(cell(u.ID, "num"))
                        .append(cell(u.UserName))
                        .append(cell(u.NickName + (u.NickName ? (u.Sex ? " ♂" : " ♀") : "")))
                        .append(cell(u.Grade, "num"))
                        .append(cell(num(u.FightPower), "num"))
                        .append(cell(num(u.Money), "num"))
                        .append(cell(num(u.Gold), "num"))
                        .append(cell(num(u.GiftToken), "num"))
                        .append(cell(u.Guild))
                        .append(state)
                        .append(cell(u.LastDate))
                        .append(cell(num(u.LoginCount), "num"))
                        .append(cell(num(u.OnlineTime), "num"))
                        .append(cell(u.ActiveIP))
                        .append(cell(u.Date))
                        .append($j("<td/>").append(mail))
                        .appendTo(body);
                });
                if (r.Rows.length === 0) {
                    body.append($j("<tr/>").append($j("<td colspan='16'/>").text("Không có user nào.")));
                }
            }

            $j("#usersSearch").click(function () { load(1); });
            $j("#usersKeyword").keydown(function (e) { if (e.keyCode === 13) { e.preventDefault(); load(1); } });
            $j("#usersOrder, #usersOnline").change(function () { load(1); });
            $j("#usersPrev").click(function () { if (page > 1) load(page - 1); });
            $j("#usersNext").click(function () { if (page < pages) load(page + 1); });
            load(1);
        });
    </script>
</asp:Content>
