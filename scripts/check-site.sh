#!/usr/bin/env bash
# Build the site, serve it locally, screenshot key pages in headless Chromium,
# dump search DOMs and check internal links / external requests.
# Usage: scripts/check-site.sh   (override browser with CHROME=/path/to/binary)
set -euo pipefail
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo"

CHROME=${CHROME:-$(find "$HOME/Library/Caches/ms-playwright" -type f -perm +111 \
  \( -name 'chrome-headless-shell' -o -name 'Chromium' \) 2>/dev/null | sort -r | head -1)}
[ -n "$CHROME" ] && [ -x "$CHROME" ] || { echo "No Chromium found; set CHROME=" >&2; exit 2; }
echo "browser: $CHROME"

cargo run -q -p travlyng-build -- all

port=$(python3 -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
python3 -m http.server "$port" --bind 127.0.0.1 --directory build/site >/dev/null 2>&1 &
srv=$!
trap 'kill "$srv" 2>/dev/null || true' EXIT
sleep 1
base="http://127.0.0.1:$port"
out=build/screenshots; mkdir -p "$out"; rm -f "$out"/*

shot() { # name path width [height]
  "$CHROME" --headless --disable-gpu --hide-scrollbars --window-size="$3,${4:-2400}" \
    --screenshot="$out/$1.png" "$base/$2" >/dev/null 2>&1 && echo "shot $1"
}
shot overview index.html 1280
for r in siliguri-darjeeling-kalimpong siliguri-gangtok-lachen; do
  shot "route-$r-desktop" "routes/$r/index.html" 1280 6500
  shot "route-$r-mobile" "routes/$r/index.html" 390 9000
done
for p in darjeeling takdah tiger-hill siliguri; do shot "place-$p" "places/$p/index.html" 1280; done
shot constraint-north-sikkim-permit constraints/north-sikkim-permit/index.html 1280
shot constraint-nh10-road constraints/nh10-road/index.html 1280

tag=$(python3 -I -c "import json,collections;d=json.load(open('build/site/search-index.json'));print(collections.Counter(t for e in d for t in e['tags']).most_common(1)[0][0])")
for q in darj "$tag" zzzz; do
  shot "search-$q" "search/index.html?q=$q" 1280
  "$CHROME" --headless --disable-gpu --dump-dom --virtual-time-budget=3000 "$base/search/index.html?q=$q" \
    > "$out/search-$q.dom.html" 2>/dev/null
done
fail=0
grep -qi 'href="[^"]*places/darjeeling' "$out/search-darj.dom.html" && echo "OK search darj -> darjeeling" || { echo "FAIL search darj"; fail=1; }
grep -q "results\?<" "$out/search-$tag.dom.html" && echo "OK search tag '$tag' has results" || { echo "FAIL search tag"; fail=1; }
grep -q "No results" "$out/search-zzzz.dom.html" && echo "OK search zzzz -> No results" || { echo "FAIL search zzzz"; fail=1; }

# Link check + non-local requests
python3 -I - build/site <<'PY' || fail=1
import sys, re, os
from html.parser import HTMLParser
from urllib.parse import urlparse, unquote
root = os.path.abspath(sys.argv[1]); bad = []; ext = set(); n = 0
class P(HTMLParser):
    def handle_starttag(self, tag, attrs):
        global n
        for k, v in attrs:
            if k in ("href", "src") and v:
                u = urlparse(v)
                if u.scheme in ("http", "https"):
                    ext.add((self.f, v)); continue
                if u.scheme or v.startswith(("#", "mailto:")): continue
                n += 1
                t = os.path.normpath(os.path.join(os.path.dirname(self.f), unquote(u.path))) if u.path else self.f
                if os.path.isdir(t): t = os.path.join(t, "index.html")
                if not os.path.exists(t): bad.append((self.f, v))
for d, _, fs in os.walk(root):
    for f in fs:
        if f.endswith(".html"):
            p = P(); p.f = os.path.join(d, f); p.feed(open(p.f).read())
print(f"internal links checked: {n}, broken: {len(bad)}")
for b in bad: print("  BROKEN", b)
odd = [e for e in ext if "google.com/maps" not in e[1] and "maps.google" not in e[1]]
srcs = [e for e in ext if "google.com/maps" not in e[1]]
print(f"external links: {len(ext)} (maps: {len(ext)-len(srcs)}, other/source links: {len(srcs)})")
# <link>/<script>/<img> loading remote resources would be a non-local request
rem = 0
for d, _, fs in os.walk(root):
    for f in fs:
        if f.endswith((".html", ".css", ".js")):
            s = open(os.path.join(d, f)).read()
            for m in re.finditer(r'<(?:script|img|link|iframe)[^>]+(?:src|href)="(https?://[^"]+)"[^>]*>', s):
                if "rel=\"stylesheet\"" in m.group(0) or m.group(0).startswith(("<script","<img","<iframe")):
                    print("  REMOTE RESOURCE", f, m.group(1)); rem += 1
            for m in re.finditer(r'url\(\s*["\']?https?://|@import\s+url\(?["\']?https?://', s):
                print("  REMOTE CSS", f); rem += 1
print("remote resource loads:", rem)
sys.exit(1 if bad or rem else 0)
PY
[ "$fail" = 0 ] && echo "ALL CHECKS PASSED" || { echo "CHECKS FAILED"; exit 1; }
