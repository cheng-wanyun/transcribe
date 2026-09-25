# Renders the DMG window background (drag-to-Applications arrow) at 1x and 2x
# and merges them into one HiDPI TIFF. Layout must match bundle.macOS.dmg in
# tauri.conf.json: 660x400 window, app icon at (180,170), Applications at (480,170).
# Run: python3 scripts/dmg-background.py   (needs Pillow; macOS for tiffutil)
import subprocess
from PIL import Image, ImageDraw, ImageFont

W, H = 660, 400
OUT = "src-tauri/dmg"
FONT = "/System/Library/Fonts/SFNS.ttf"

def render(s):
    img = Image.new("RGB", (W * s, H * s))
    px = img.load()
    top, bot = (250, 250, 252), (232, 234, 240)
    for y in range(H * s):
        t = y / (H * s - 1)
        c = tuple(round(a + (b - a) * t) for a, b in zip(top, bot))
        for x in range(W * s):
            px[x, y] = c
    d = ImageDraw.Draw(img)

    # dashed arrow between the two icon slots
    y = 170 * s
    x0, x1 = 262 * s, 392 * s
    ink = (150, 155, 168)
    dash, gap, w = 10 * s, 7 * s, 3 * s
    x = x0
    while x < x1 - 14 * s:
        d.line([(x, y), (min(x + dash, x1 - 14 * s), y)], fill=ink, width=w)
        x += dash + gap
    d.polygon([(x1, y), (x1 - 16 * s, y - 10 * s), (x1 - 16 * s, y + 10 * s)], fill=ink)

    title = ImageFont.truetype(FONT, 20 * s)
    sub = ImageFont.truetype(FONT, 13 * s)
    def center(text, font, yy, fill):
        tw = d.textlength(text, font=font)
        d.text(((W * s - tw) / 2, yy), text, font=font, fill=fill)
    center("Drag Transcribe into Applications", title, 272 * s, (40, 42, 50))
    center("Then open it from Launchpad or your Applications folder", sub, 302 * s, (120, 124, 136))
    return img

render(1).save(f"{OUT}/background.png")
render(2).save(f"{OUT}/background@2x.png")
subprocess.run(["tiffutil", "-cathidpicheck", f"{OUT}/background.png",
                f"{OUT}/background@2x.png", "-out", f"{OUT}/background.tiff"], check=True)
import os
for f in ("background.png", "background@2x.png"):
    os.remove(f"{OUT}/{f}")
print(f"wrote {OUT}/background.tiff")
