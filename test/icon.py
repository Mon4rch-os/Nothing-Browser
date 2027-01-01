"""Draws the app icon: a glass window on a deep blue tile, in every size Windows asks for."""
import cairocffi as c, io, sys, math
from PIL import Image
def squircle(x, px, py, w, r):
    e = r * 1.28; k = r * .354; l, t, R, b = px, py, px + w, py + w
    x.move_to(l+e, t); x.line_to(R-e, t); x.curve_to(R-k, t, R, t+k, R, t+e); x.line_to(R, b-e); x.curve_to(R, b-k, R-k, b, R-e, b); x.line_to(l+e, b); x.curve_to(l+k, b, l, b-k, l, b-e); x.line_to(l, t+e); x.curve_to(l, t+k, l+k, t, l+e, t); x.close_path()
def rr(x, a, b, w, h, r):
    x.new_sub_path(); x.arc(a+w-r, b+r, r, -math.pi/2, 0); x.arc(a+w-r, b+h-r, r, 0, math.pi/2); x.arc(a+r, b+h-r, r, math.pi/2, math.pi); x.arc(a+r, b+r, r, math.pi, 1.5*math.pi); x.close_path()
def draw(n):
    s = c.ImageSurface(c.FORMAT_ARGB32, n, n); x = c.Context(s); x.scale(n/1024, n/1024); small = n <= 32
    m = 40 if small else 92; w = 1024 - 2*m; r = w * .225
    if not small:
        for i in range(26): x.set_source_rgba(0, 0, 0, .012); squircle(x, m-i*.9, m+16-i*.6, w+i*1.8, r+i); x.fill()
    g = c.LinearGradient(0, m, 0, m+w); [g.add_color_stop_rgb(*q) for q in [(0, .36, .72, 1), (.52, .16, .44, .98), (1, .22, .20, .80)]]; x.set_source(g); squircle(x, m, m, w, r); x.fill()
    x.save(); squircle(x, m, m, w, r); x.clip()
    g = c.RadialGradient(300, 180, 0, 300, 180, 760); g.add_color_stop_rgba(0, 1, 1, 1, .30); g.add_color_stop_rgba(1, 1, 1, 1, 0); x.set_source(g); x.paint()
    x.restore()
    # the window: a sidebar and a page
    a, b, W, H, R = (190, 236, 644, 552, 96) if small else (246, 288, 532, 448, 78)
    side = W * .30
    if not small: [(x.set_source_rgba(.02, .05, .30, .016), rr(x, a-i, b+18-i*.8, W+2*i, H+2*i, R+i), x.fill()) for i in range(0, 40, 2)]
    x.save(); rr(x, a, b, W, H, R); x.clip()
    x.set_source_rgba(.80, .90, 1, .60); x.rectangle(a, b, side, H); x.fill()
    g = c.LinearGradient(0, b, 0, b+H); g.add_color_stop_rgba(0, 1, 1, 1, 1); g.add_color_stop_rgba(1, .90, .95, 1, .96); x.set_source(g); x.rectangle(a+side, b, W-side, H); x.fill()
    x.restore()
    if n >= 48:
        for i in range(3): x.set_source_rgba(1, 1, 1, .95 if i == 0 else .6); rr(x, a+side*.24, b+H*.20+i*H*.2, side*.52, H*.085, H*.042); x.fill()
    if not small:
        x.set_line_width(5); g = c.LinearGradient(0, m, 0, m+w); g.add_color_stop_rgba(0, 1, 1, 1, .55); g.add_color_stop_rgba(.4, 1, 1, 1, .08); g.add_color_stop_rgba(1, 1, 1, 1, .12); x.set_source(g); squircle(x, m+2.5, m+2.5, w-5, r-2); x.stroke()
    f = io.BytesIO(); s.write_to_png(f); return Image.open(f).convert("RGBA")
l = [draw(n) for n in (256, 128, 64, 48, 40, 32, 24, 20, 16)]
l[0].save(sys.argv[1] + "/app.ico", append_images=l[1:], sizes=[i.size for i in l]); draw(512).save(sys.argv[1] + "/icon.png")
W = Image.new("RGBA", (900, 540), (52, 56, 66, 255)); W.alpha_composite(draw(512), (0, 14)); x = 530
for i in l: W.alpha_composite(i, (x, 20 if i.size[0] > 128 else 320)); x += i.size[0] + 8 if i.size[0] <= 128 else 0
W.save("/tmp/icon-sheet.png")
