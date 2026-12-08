using System;
using System.Collections.Concurrent;
using System.IO;
using System.Security.Cryptography;
using System.Security;
using System.Text;

namespace Tank.Web
{
    /// <summary>
    /// Content hashes of the files under the Flash root (the client, its UI modules and static XML).
    /// /flash/config.xml lists them in &lt;ASSET_HASHES&gt;; the patched client (LoaderManager) loads those files
    /// as ?h=&lt;hash&gt; instead of ?lv=&lt;version&gt;, and a request whose h matches the current hash can be
    /// cached by the browser for good: a changed file gets a new hash, so a new URL.
    /// Hashes are kept per (size, last write time), so only changed files are read again.
    /// </summary>
    public sealed class AssetHashes
    {
        private readonly string root;

        private readonly ConcurrentDictionary<string, (long Length, DateTime Written, string Hash)> cache =
            new ConcurrentDictionary<string, (long, DateTime, string)>(StringComparer.Ordinal);

        public AssetHashes(string root)
        {
            this.root = Path.GetFullPath(root);
        }

        /// <summary>Hash of a file under the root, or null when it does not exist.</summary>
        public string Get(string fullPath)
        {
            FileInfo file = new FileInfo(fullPath);
            if (!file.Exists)
            {
                return null;
            }
            if (cache.TryGetValue(file.FullName, out var entry) && entry.Length == file.Length && entry.Written == file.LastWriteTimeUtc)
            {
                return entry.Hash;
            }
            string hash;
            using (FileStream stream = file.OpenRead())
            {
                hash = Convert.ToHexString(SHA256.HashData(stream), 0, 6).ToLowerInvariant();
            }
            cache[file.FullName] = (file.Length, file.LastWriteTimeUtc, hash);
            return hash;
        }

        /// <summary>&lt;ASSET_HASHES&gt; for config.xml: every file except config.xml itself and backups, paths lower-cased.</summary>
        public string ConfigElement()
        {
            return ConfigElement("ASSET_HASHES", "*", SearchOption.AllDirectories);
        }

        /// <summary>
        /// The element <paramref name="name"/> listing the files matching <paramref name="pattern"/>, e.g.
        /// &lt;REQUEST_HASHES&gt; for the static XML of Tank.Request (the templates the client loads at login).
        /// </summary>
        public string ConfigElement(string name, string pattern, SearchOption option)
        {
            // Files that differ only by case (Tank.Request has some) give one lower-cased path: left out, as the
            // listed hash could be the other file's.
            var hashes = new System.Collections.Generic.Dictionary<string, string>(StringComparer.Ordinal);
            foreach (string path in Directory.EnumerateFiles(root, pattern, option))
            {
                string relative = Path.GetRelativePath(root, path).Replace('\\', '/').ToLowerInvariant();
                if (relative == "config.xml" || relative.EndsWith(".bak"))
                {
                    continue;
                }
                hashes[relative] = hashes.ContainsKey(relative) ? null : Get(path);
            }
            StringBuilder xml = new StringBuilder("<").Append(name).Append(">\n");
            foreach (var (relative, hash) in hashes)
            {
                if (hash != null)
                {
                    xml.Append("<A p=\"").Append(SecurityElement.Escape(relative)).Append("\" h=\"").Append(hash).Append("\"/>\n");
                }
            }
            return xml.Append("</").Append(name).Append(">\n").ToString();
        }
    }
}
