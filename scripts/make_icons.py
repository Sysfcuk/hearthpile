"""Generate the PWA / home-screen icons (art drawn here, no external assets).

Usage: python scripts/make_icons.py   (writes web/icon-*.png)
"""
from PIL import Image, ImageDraw, ImageFilter
import os

OUT = os.path.join(os.path.dirname(__file__), "..", "web")


def icon(size: int, maskable: bool) -> Image.Image:
    S = size * 4  # supersample
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # background: night-sky gradient, rounded unless maskable (full bleed)
    bg = Image.new("RGBA", (S, S))
    for y in range(S):
        t = y / S
        c = (int(27 + 20 * t), int(40 + 25 * t), int(80 + 40 * t), 255)
        ImageDraw.Draw(bg).line([(0, y), (S, y)], fill=c)
    mask = Image.new("L", (S, S), 0)
    if maskable:
        ImageDraw.Draw(mask).rectangle([0, 0, S, S], fill=255)
    else:
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, S - 1, S - 1], radius=S // 5, fill=255)
    img.paste(bg, (0, 0), mask)
    d = ImageDraw.Draw(img)
    k = 0.78 if maskable else 1.0  # keep inside the maskable safe zone
    cx, cy = S / 2, S / 2 + S * 0.03 * k

    def P(x, y):
        return (cx + x * S * k, cy + y * S * k)

    # warm glow
    glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(glow).ellipse([P(-0.36, -0.42), P(0.36, 0.22)], fill=(255, 140, 40, 120))
    glow = glow.filter(ImageFilter.GaussianBlur(S * 0.08))
    img = Image.alpha_composite(img, glow)
    d = ImageDraw.Draw(img)
    # stone ring
    d.ellipse([P(-0.36, 0.08), P(0.36, 0.34)], fill=(96, 104, 122))
    d.ellipse([P(-0.33, 0.07), P(0.33, 0.30)], fill=(150, 158, 178))
    d.ellipse([P(-0.25, 0.10), P(0.25, 0.25)], fill=(60, 30, 22))
    for i in range(9):
        import math
        a = math.pi * (i / 8.0)
        x = math.cos(a) * 0.30
        y = 0.24 + math.sin(a) * 0.06
        d.ellipse([P(x - 0.06, y - 0.04), P(x + 0.06, y + 0.04)], fill=(180, 186, 204))
    # flames
    def flame(w, h, col, dx=0.0):
        pts = [P(-w + dx, 0.17), P(-w * 0.9 + dx, 0.0), P(-w * 0.35 + dx, -h * 0.55), P(dx + 0.02, -h), P(w * 0.4 + dx, -h * 0.5), P(w * 0.95 + dx, 0.02), P(w + dx, 0.17)]
        d.polygon(pts, fill=col)
    flame(0.22, 0.50, (255, 92, 24))
    flame(0.15, 0.37, (255, 170, 46), 0.01)
    flame(0.08, 0.22, (255, 240, 160), 0.01)
    # logs
    d.line([P(-0.2, 0.2), P(0.2, 0.12)], fill=(120, 72, 40), width=int(S * 0.05 * k))
    d.line([P(-0.2, 0.12), P(0.2, 0.2)], fill=(150, 96, 56), width=int(S * 0.05 * k))
    return img.resize((size, size), Image.LANCZOS)


for size, name, maskable in [(192, "icon-192.png", False), (512, "icon-512.png", False), (512, "icon-maskable-512.png", True), (180, "apple-touch-icon.png", True)]:
    icon(size, maskable).save(os.path.join(OUT, name))
    print("wrote", name)
