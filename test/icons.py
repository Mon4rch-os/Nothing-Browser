"""Small made-up site icons for the test pictures."""
import cairocffi as c, base64, io, math
def ic(bg, fn):
    s = c.ImageSurface(c.FORMAT_ARGB32, 64, 64); x = c.Context(s); r = 14
    x.arc(64-r, r, r, -math.pi/2, 0); x.arc(64-r, 64-r, r, 0, math.pi/2); x.arc(r, 64-r, r, math.pi/2, math.pi); x.arc(r, r, r, math.pi, 1.5*math.pi); x.close_path()
    x.set_source_rgb(*bg); x.fill(); x.set_source_rgb(1, 1, 1); x.set_line_width(6); fn(x); b = io.BytesIO(); s.write_to_png(b); return "data:image/png;base64,"+base64.b64encode(b.getvalue()).decode()
def tri(x): x.move_to(25, 19); x.line_to(47, 32); x.line_to(25, 45); x.fill()
def ring(x): x.arc(32, 32, 14, 0, 7); x.stroke()
def cross(x): x.move_to(20, 20); x.line_to(44, 44); x.move_to(44, 20); x.line_to(20, 44); x.stroke()
def rays(x):
    for i in range(6): a = i*math.pi/6; x.move_to(32-16*math.cos(a), 32-16*math.sin(a)); x.line_to(32+16*math.cos(a), 32+16*math.sin(a))
    x.set_line_width(4); x.stroke()
def bars(x):
    for i in range(3): x.rectangle(18, 18+i*11, 28, 5)
    x.fill()
def dia(x): x.move_to(32, 16); x.line_to(48, 32); x.line_to(32, 48); x.line_to(16, 32); x.fill()
def dots(x): x.arc(24, 32, 7, 0, 7); x.fill(); x.arc(42, 32, 5, 0, 7); x.fill()
def two(x): x.arc(26, 38, 10, 0, 7); x.fill(); x.arc(42, 24, 7, 0, 7); x.fill()
l = [ic(b, f) for b, f in [((.93,.16,.18), tri), ((.16,.17,.2), ring), ((.05,.05,.06), cross), ((.85,.47,.34), rays), ((.55,.56,.6), bars), ((.1,.7,.42), dia), ((.93,.45,.65), dots), ((.1,.25,.42), two)]]
print("const ICON: [&str; 8] = [\n"+"".join(f'    "{o}",\n' for o in l)+"];")
