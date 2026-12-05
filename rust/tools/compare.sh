#!/usr/bin/env bash
# Compares the Rust Tank.Web with the running .NET one (container ddtank-game-1).
#
#   compare.sh get   '/Request/X.ashx?a=1'        response status + headers (minus Date/Server) + body
#   compare.sh post  '/Request/X.ashx' 'a=1&b=2'  same for a form POST
#   compare.sh build Name '/Request/Name.ashx'    an XML builder: runs both, compares the written
#                                                 Tank.Request/Name.xml (decompressed when zlib)
#
# The .NET side is called from inside its container's network (as 127.0.0.1, so admin-only
# handlers run); its Tank.Request/Name.xml is restored after a build so the live server keeps
# serving the original file. The Rust side: http://127.0.0.1:$RS_PORT (default 16300), writing
# builder output to $RS_REQ (its Web.RequestRoot).
set -euo pipefail
RS_PORT=${RS_PORT:-16300}
RS_REQ=${RS_REQ:-/private/tmp/claude-501/s/034750785961/scratchpad/rs/req}
C=ddtank-game-1
OUT=${OUT:-$(mktemp -d)}
# One comparison at a time across all checkouts: concurrent snapshot/restore pairs would put
# one run's freshly built files back as "originals".
LOCK=/tmp/ddt-compare.lock
until mkdir "$LOCK" 2>/dev/null; do sleep 0.5; done
trap 'rmdir "$LOCK" 2>/dev/null' EXIT
# Any .NET request may be an XML builder that rewrites files the live server serves: snapshot
# Tank.Request's XML files before each call and put them back after.
net() {
  docker exec $C sh -c 'cd /srv/ddtank/Tank.Request && find . -name "*.xml" -print0 | tar --null -cf /tmp/req-xml.tar -T - 2>/dev/null'
  docker run --rm --network container:$C curlimages/curl:latest -s -i "$@" || true
  docker exec $C sh -c 'cd /srv/ddtank/Tank.Request && tar -xpf /tmp/req-xml.tar 2>/dev/null'
}
# RS_CT=1: the Rust instance runs inside the game container's network (container ddt-rs-web,
# port 16310, same public URL as .NET), so Center-dependent handlers work too.
if [ "${RS_CT:-}" = 1 ]; then
  RS_PORT=16310; RS_REQ=${RS_REQ_CT:-$HOME/.cache/ddt-rs-test/req}
  rs() { docker run --rm --network container:$C curlimages/curl:latest -s -i "$@" || true; }
  rsurl() { docker run --rm --network container:$C curlimages/curl:latest -s "$@" || true; }
else
  rs() { curl -s -i "$@"; }
  rsurl() { curl -s "$@"; }
fi
# Status line, then header names lower-cased and sorted (volatile ones dropped), then the body;
# the Rust port is mapped to the .NET one (public URLs in config.xml / redirects).
clean() { python3 -c '
import sys,re
port=sys.argv[1]
d=sys.stdin.buffer.read().replace(b"\r\n",b"\n")
d=d.replace(("127.0.0.1:"+port).encode(),b"127.0.0.1:16200")
head,_,body=d.partition(b"\n\n")
lines=head.split(b"\n")
skip={b"date",b"server",b"content-length",b"transfer-encoding",b"etag",b"last-modified",b"accept-ranges",b"set-cookie"}
hs=[]
for l in lines[1:]:
    k,_,v=l.partition(b":")
    if k.strip().lower() in skip: continue
    hs.append(k.strip().lower()+b": "+v.strip())
out=lines[0].replace(b"HTTP/1.1 ",b"")+b"\n"+b"\n".join(sorted(hs))+b"\n\n"+body
sys.stdout.buffer.write(out)' "$RS_PORT"; }

case "$1" in
  get)
    net "http://127.0.0.1:16200$2" | clean > "$OUT/net.txt" || true
    rs "http://127.0.0.1:$RS_PORT$2" | clean > "$OUT/rs.txt" || true
    ;;
  post)
    net -X POST -H 'Content-Type: application/x-www-form-urlencoded' --data "$3" "http://127.0.0.1:16200$2" | clean > "$OUT/net.txt" || true
    rs -X POST -H 'Content-Type: application/x-www-form-urlencoded' --data "$3" "http://127.0.0.1:$RS_PORT$2" | clean > "$OUT/rs.txt" || true
    ;;
  build)
    name=$2; url=$3; f="/srv/ddtank/Tank.Request/$name.xml"
    docker exec $C sh -c 'cd /srv/ddtank/Tank.Request && find . -name "*.xml" -print0 | tar --null -cf /tmp/req-xml.tar -T - 2>/dev/null'
    docker exec $C sh -c "rm -f '$f'"
    docker run --rm --network container:$C curlimages/curl:latest -s "http://127.0.0.1:16200$url" > "$OUT/net.msg" || true; echo >> "$OUT/net.msg"
    docker cp "$C:$f" "$OUT/net.xml" 2>/dev/null || : > "$OUT/net.xml"
    docker exec $C sh -c "rm -f '$f'; cd /srv/ddtank/Tank.Request && tar -xpf /tmp/req-xml.tar 2>/dev/null"
    rm -f "$RS_REQ/$name.xml"
    rsurl "http://127.0.0.1:$RS_PORT$url" > "$OUT/rs.msg"; echo >> "$OUT/rs.msg"
    cp "$RS_REQ/$name.xml" "$OUT/rs.xml" 2>/dev/null || : > "$OUT/rs.xml"
    rm -f "$RS_REQ/$name.xml"
    for s in net rs; do
      python3 -c 'import sys,zlib
d=open(sys.argv[1],"rb").read()
try: d=zlib.decompress(d)
except Exception: pass
sys.stdout.write(open(sys.argv[2]).read()); sys.stdout.buffer.write(d)' "$OUT/$s.xml" "$OUT/$s.msg" > "$OUT/$s.txt"
    done
    ;;
  *) echo "usage: compare.sh get|post|build ..." >&2; exit 2;;
esac
if cmp -s "$OUT/net.txt" "$OUT/rs.txt"; then
  echo "SAME ($(wc -c < "$OUT/net.txt") bytes) $OUT"
else
  echo "DIFFERENT: $OUT/net.txt vs $OUT/rs.txt"
  diff "$OUT/net.txt" "$OUT/rs.txt" | head -${DIFF_LINES:-40}
  exit 1
fi
