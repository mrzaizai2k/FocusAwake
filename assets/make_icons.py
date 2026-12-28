from PIL import Image, ImageDraw
from pathlib import Path
here = Path(__file__).parent
N = 1024
def cup(d, c):
    d.rounded_rectangle((270, 440, 660, 640), 40, fill=c)
    d.rounded_rectangle((270, 470, 660, 800), 120, fill=c)
    d.arc((590, 480, 800, 700), -95, 95, fill=c, width=56)
    for x in (365, 465, 565):
        d.line([(x + dx, y) for y, dx in ((370, 0), (330, 16), (290, 0), (250, -16), (215, 0))], fill=c, width=40, joint="curve")
        for y in (370, 215): d.ellipse((x - 20, y - 20, x + 20, y + 20), fill=c)
def tile(a, b):
    g = Image.new("RGB", (1, N))
    for y in range(N): g.putpixel((0, y), tuple(int(p + (q - p) * y / N) for p, q in zip(a, b)))
    m = Image.new("L", (N, N)); ImageDraw.Draw(m).rounded_rectangle((32, 32, N - 32, N - 32), 230, fill=255)
    im = Image.new("RGBA", (N, N)); im.paste(g.resize((N, N)), (0, 0), m)
    cup(ImageDraw.Draw(im), "white"); return im
on, off = tile((45, 212, 191), (13, 118, 110)), tile((148, 163, 184), (84, 98, 117))
on.save(here / "app.ico", sizes=[(s, s) for s in (16, 20, 24, 32, 40, 48, 64, 128, 256)])
on.resize((256, 256), Image.LANCZOS).save(here / "app.png")
def dot(im, c):
    im = im.copy(); d = ImageDraw.Draw(im)
    d.ellipse((500, 500, 1020, 1020), fill="white"); d.ellipse((570, 570, 950, 950), fill=c)
    return im.resize((64, 64), Image.LANCZOS)
dot(on, (34, 197, 94)).save(here / "tray-on.png")
dot(off, (100, 116, 139)).save(here / "tray-off.png")
w = Image.new("RGBA", (N, N), (255, 255, 255, 0)); cup(ImageDraw.Draw(w), "white")
w.crop((200, 170, 840, 830)).resize((128, 132), Image.LANCZOS).save(here / "cup.png")
