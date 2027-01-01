"""Packs the Zen Internet site styles (MIT, github.com/sameerasw/my-internet) into page/styles.json.gz.
Usage: python pack-styles.py styles.json   Same clean-up as src/ui/zen.rs does for updates."""
import gzip, json, re, sys
d = json.load(open(sys.argv[1], encoding='utf-8'))
def clean(css):
    css = re.sub(r'/\*.*?\*/', '', css, flags=re.S)
    css = re.sub(r'@import[^;]+;', '', css)
    css = re.sub(r'url\(\s*(["\']?)(?!data:|#)[^)]*\)', 'none', css, flags=re.I)   # a style may never call out to the web
    return re.sub(r'\s+', ' ', css).strip()
out, n = {}, 0
for site, feats in d['website'].items():
    f = {k.strip(): clean(c) for k, c in feats.items() if 'darkreader' not in k.lower()}
    f = {k: c for k, c in f.items() if c}
    if f: out[site[:-4] if site.endswith('.css') else site] = f; n += len(f)
m = {}
for target, hosts in d.get('mapping', {}).items():
    for h in hosts: m[h] = target[:-4] if target.endswith('.css') else target
raw = json.dumps({'sites': out, 'map': m}, separators=(',', ':'), ensure_ascii=False).encode()
open(sys.argv[2] if len(sys.argv) > 2 else '../page/styles.json.gz', 'wb').write(gzip.compress(raw, 9, mtime=0))
print(len(out), 'sites', n, 'features', len(raw), 'bytes raw')
