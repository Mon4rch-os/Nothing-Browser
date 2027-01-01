#!/usr/bin/env python3
"""Puts the interface's layers on a wallpaper and a stand-in page, with real blur behind the glass, the way Windows does."""
import sys, json, os, glob
import numpy as np, cv2
D, OUT = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
def wall(w, h, dark):
    y, x = np.mgrid[0:h//4, 0:w//4].astype(np.float32); x /= w/4; y /= h/4
    im = np.zeros((h//4, w//4, 3), np.float32) + (np.array([70, 48, 38], np.float32) if dark else np.array([235, 205, 190], np.float32))
    for cx, cy, r, c in [(.12,.2,.5,(150,70,200)),(.85,.15,.55,(210,120,40)),(.7,.95,.6,(120,60,230)),(.1,.95,.5,(190,140,30))]:
        a = np.exp(-(((x-cx)*w/h)**2+(y-cy)**2)/(r*r)*2.2)[..., None]*.8
        im = im*(1-a)+np.array(c, np.float32)*(1 if dark else 1.1)*a
    return cv2.resize(np.clip(im, 0, 255), (w, h), interpolation=cv2.INTER_LINEAR)
def rr(shape, q, rad):
    m = np.zeros(shape[:2], np.uint8); x, y, w, h = [int(round(v)) for v in q]; rad = int(min(rad, w/2, h/2)); 
    if w <= 0 or h <= 0: return m.astype(np.float32)
    cv2.rectangle(m, (x+rad, y), (x+w-rad, y+h), 255, -1); cv2.rectangle(m, (x, y+rad), (x+w, y+h-rad), 255, -1)
    for cx, cy in ((x+rad, y+rad), (x+w-rad, y+rad), (x+rad, y+h-rad), (x+w-rad, y+h-rad)): cv2.circle(m, (cx, cy), rad, 255, -1)
    return m.astype(np.float32)/255
def page(w, h, k, dark):
    im = np.full((h, w, 3), 30 if dark else 255, np.uint8); ink = (225,225,225) if dark else (40,40,40); soft = (70,70,72) if dark else (222,222,224)
    s = lambda v: int(v*k)
    cv2.putText(im, "Shaku (unit)", (s(60), s(90)), cv2.FONT_HERSHEY_DUPLEX, 1.1*k, ink, int(1.5*k), cv2.LINE_AA); cv2.line(im, (s(60), s(106)), (w-s(320), s(106)), soft, max(1, s(1)))
    for i in range(18):
        ln = [1, .97, .99, .94, .6][i % 5]; y = s(136+i*26+(i//5)*16); cv2.rectangle(im, (s(60), y), (int(s(60)+(w-s(400))*ln), y+s(9)), soft, -1)
    cv2.rectangle(im, (w-s(280), s(130)), (w-s(60), s(430)), soft, -1); return im
for f in sorted(glob.glob(D+"/*.json")):
    n = os.path.basename(f)[:-5]; m = json.load(open(f)); w, h, k = m["w"], m["h"], m["k"]
    L = [np.fromfile(f"{D}/{n}.{i}", np.uint8).reshape(h, w, 4).astype(np.float32) for i in (0, 1)]
    bg = np.array([int(m["bg"][i:i+2], 16) for i in (5, 3, 1)], np.float32); im = wall(w, h, m["dark"])
    if m["glass"] == "blur": im = cv2.GaussianBlur(cv2.resize(im, (w//8, h//8)), (0, 0), 6); im = cv2.resize(im, (w, h))
    t = m["tint"] if m["glass"] != "off" else 1; im = im*(1-t)+bg*t
    if not m["home"]:
        q = m["page"]; pg = np.zeros_like(im); x, y, pw, ph = [int(round(v)) for v in q]; pw = min(pw, w-x); ph = min(ph, h-y); pg[y:y+ph, x:x+pw] = page(pw, ph, k, m["dark"]); a = rr(im.shape, q, m["rad"])[..., None]*(.05 if m["over"] else .97); im = im*(1-a)+pg*a
    over = lambda im, l: im*(1-l[..., 3:]/255)+l[..., :3]
    im = over(im, L[0])
    for x, y, pw, ph, r, a in m["panes"]:
        s = 4; b = cv2.GaussianBlur(cv2.resize(im, (w//s, h//s), interpolation=cv2.INTER_AREA), (0, 0), 22*k/s); b = cv2.resize(b, (w, h)); g = b.mean(axis=2, keepdims=True); b = np.clip(g+(b-g)*1.5, 0, 255); q = rr(im.shape, (x, y, pw, ph), r)[..., None]*min(1, a); im = im*(1-q)+b*q
    im = over(im, L[1]); im = np.clip(im, 0, 255).astype(np.uint8)
    cv2.imwrite(f"{OUT}/{n}.png", cv2.resize(im, (int(w/k), int(h/k)), interpolation=cv2.INTER_AREA) if len(sys.argv) < 4 else im)
    print(n)
