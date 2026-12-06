using System;
using System.Collections.Generic;
using System.Data;
using Bussiness;
using Microsoft.Data.SqlClient;

namespace GameAdmin.Web
{
    /// <summary>The Users page (Admin/users.aspx): a read-only, paged list of the characters in Sys_Users_Detail.</summary>
    public sealed class UsersBussiness : BaseBussiness
    {
        public const int PageSize = 50;

        /// <summary>ORDER BY of each sort the page offers; anything else sorts by UserID.</summary>
        private static readonly Dictionary<string, string> Orders = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase)
        {
            ["id"] = "u.UserID ASC",
            ["new"] = "u.UserID DESC",
            ["last"] = "u.LastDate DESC, u.UserID DESC",
            ["grade"] = "u.Grade DESC, u.GP DESC, u.UserID ASC",
            ["power"] = "u.FightPower DESC, u.UserID ASC",
            ["money"] = "u.Money DESC, u.UserID ASC",
            ["gold"] = "u.Gold DESC, u.UserID ASC",
            ["online"] = "u.State DESC, u.LastDate DESC, u.UserID DESC",
        };

        /// <param name="keyword">part of the user name or nickname, or a UserID; empty for everyone</param>
        /// <param name="onlineOnly">only characters marked online (State &lt;&gt; 0)</param>
        public object Search(string keyword, string order, int page, bool onlineOnly)
        {
            keyword = (keyword ?? "").Trim();
            page = Math.Max(page, 1);
            string where = " WHERE 1=1";
            List<SqlParameter> parameters = new List<SqlParameter>();
            if (keyword.Length > 0)
            {
                string like = "%" + keyword.Replace("\\", "\\\\").Replace("%", "\\%").Replace("_", "\\_") + "%";
                where += " AND (u.UserName LIKE @like OR u.NickName LIKE @like" + (int.TryParse(keyword, out _) ? " OR u.UserID = @id" : "") + ")";
                parameters.Add(new SqlParameter("@like", like));
                if (int.TryParse(keyword, out int id))
                {
                    parameters.Add(new SqlParameter("@id", id));
                }
            }
            if (onlineOnly)
            {
                where += " AND u.State <> 0";
            }

            DataTable count = db.GetDataTableBySqlcomm("Count", "SELECT COUNT(*) AS Total FROM Sys_Users_Detail u" + where, parameters.ToArray());
            int total = count.Rows.Count > 0 ? Convert.ToInt32(count.Rows[0]["Total"]) : 0;

            string orderBy = Orders.TryGetValue(order ?? "", out string o) ? o : Orders["id"];
            List<SqlParameter> pageParameters = new List<SqlParameter>(parameters)
            {
                new SqlParameter("@offset", (page - 1) * PageSize),
                new SqlParameter("@size", PageSize)
            };
            DataTable table = db.GetDataTableBySqlcomm("Users",
                "SELECT u.UserID, u.UserName, u.NickName, u.Sex, u.Grade, u.GP, u.Gold, u.Money, u.GiftToken, u.FightPower,"
                + " u.State, u.IsExist, u.IsFirst, u.LoginCount, u.OnlineTime, u.Date, u.LastDate, u.ActiveIP, u.ForbidDate,"
                + " c.ConsortiaName"
                + " FROM Sys_Users_Detail u LEFT JOIN Consortia c ON c.ConsortiaID = u.ConsortiaID AND u.ConsortiaID <> 0"
                + where + " ORDER BY " + orderBy + " LIMIT @offset, @size",
                pageParameters.ToArray());

            DateTime now = DateTime.Now;
            List<object> rows = new List<object>();
            foreach (DataRow r in table.Rows)
            {
                DateTime? forbid = Date(r["ForbidDate"]);
                rows.Add(new
                {
                    ID = Int(r["UserID"]),
                    UserName = Text(r["UserName"]),
                    NickName = Text(r["NickName"]),
                    Sex = Bool(r["Sex"]),
                    Grade = Int(r["Grade"]),
                    GP = Int(r["GP"]),
                    Gold = Int(r["Gold"]),
                    Money = Int(r["Money"]),
                    GiftToken = Int(r["GiftToken"]),
                    FightPower = Int(r["FightPower"]),
                    Online = Int(r["State"]) != 0,
                    Deleted = !Bool(r["IsExist"]),
                    Created = Int(r["IsFirst"]) != 0,
                    LoginCount = Int(r["LoginCount"]),
                    OnlineTime = Int(r["OnlineTime"]),
                    Date = Format(Date(r["Date"])),
                    LastDate = Format(Date(r["LastDate"])),
                    ActiveIP = Text(r["ActiveIP"]),
                    Banned = forbid.HasValue && forbid.Value > now,
                    ForbidDate = forbid.HasValue && forbid.Value > now ? Format(forbid) : "",
                    Guild = Text(r["ConsortiaName"]),
                });
            }
            return new { Total = total, Page = page, PageSize, Rows = rows };
        }

        private static int Int(object v) => v == null || v is DBNull ? 0 : Convert.ToInt32(v);

        private static bool Bool(object v) => v != null && !(v is DBNull) && Convert.ToBoolean(v);

        private static string Text(object v) => v == null || v is DBNull ? "" : v.ToString();

        private static DateTime? Date(object v) => v is DateTime d ? d : (DateTime?)null;

        private static string Format(DateTime? d) => d.HasValue ? d.Value.ToString("yyyy-MM-dd HH:mm") : "";
    }
}
