using System;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Threading.Tasks;
using Microsoft.AspNetCore.Http;

namespace Tank.Web
{
    /// <summary>
    /// ETag from a hash of the response body, for the client's data requests (/Request/*.xml and *.ashx).
    /// The patched client no longer adds a per-session random ?rnd= to them, so the browser keeps them
    /// and asks again each time (Cache-Control: no-cache) with If-None-Match. The handler still runs
    /// (the data comes from the database and can change at any time), but an unchanged answer is
    /// sent as a 304 without its body.
    /// </summary>
    public static class ContentETag
    {
        private static readonly string[] SkippedPrefixes = { "/flash", "/resource", "/socket" };

        public static async Task Middleware(HttpContext context, Func<Task> next)
        {
            string path = context.Request.Path.Value ?? "";
            if (!HttpMethods.IsGet(context.Request.Method)
                || context.WebSockets.IsWebSocketRequest
                || SkippedPrefixes.Any(p => path.StartsWith(p, StringComparison.OrdinalIgnoreCase)))
            {
                await next();
                return;
            }

            Stream original = context.Response.Body;
            using MemoryStream buffer = new MemoryStream();
            context.Response.Body = buffer;
            try
            {
                await next();
            }
            finally
            {
                context.Response.Body = original;
            }

            HttpResponse response = context.Response;
            if (response.StatusCode == StatusCodes.Status200OK && buffer.Length > 0 && !response.Headers.ContainsKey("Set-Cookie"))
            {
                buffer.Position = 0;
                string etag = "\"" + Convert.ToHexString(SHA256.HashData(buffer), 0, 12).ToLowerInvariant() + "\"";
                response.Headers.ETag = etag;
                response.Headers.CacheControl = "private, no-cache";
                response.Headers.Remove("Last-Modified");
                response.Headers.Remove("Expires");
                string ifNoneMatch = context.Request.Headers.IfNoneMatch.ToString();
                if (ifNoneMatch.Split(',').Any(t => t.Trim() == etag || t.Trim() == "W/" + etag))
                {
                    response.StatusCode = StatusCodes.Status304NotModified;
                    response.ContentLength = null;
                    response.Headers.Remove("Content-Type");
                    return;
                }
            }
            response.ContentLength = buffer.Length;
            buffer.Position = 0;
            await buffer.CopyToAsync(original, context.RequestAborted);
        }
    }
}
