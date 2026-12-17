#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the real UI: dark premium dashboard, dawn pink/blue horizon with the
final week's break dots on the horizon line, progression bars, schedule pills.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PINK = (244, 114, 182)
VIOLET = (167, 139, 250)
BLUE = (56, 189, 248)


def font(size, bold=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
         else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def grad_color(t):
    return lerp(PINK, VIOLET, t * 2) if t < 0.5 else lerp(VIOLET, BLUE, (t - 0.5) * 2)


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (16, 14, 44))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):  # dawn sky: indigo -> pink glow top, deep blue bottom
        top = lerp((43, 24, 84), (10, 26, 51), y / H)
        d.line([(0, y), (W, y)], fill=top)
    d.ellipse([-220, -320, 520, 260], fill=PINK + (52,))
    d.ellipse([760, 430, 1380, 940], fill=BLUE + (46,))
    # top bar
    d.rounded_rectangle([48, 34, 560, 90], 28, fill=(255, 255, 255, 18),
                        outline=(255, 255, 255, 45))
    d.text((72, 48), "ARA 1139 · Vision Plan", font=font(26, True), fill=(253, 244, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 34, x + 60, 90], 28,
                            fill=grad_color(i / 2) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 50), lab, font=font(20, True),
               fill=(27, 16, 53) if i == 0 else (251, 207, 232))
    d.text((52, 112), "A gradual horizon for visual comfort",
           font=font(31, True), fill=(253, 244, 255))
    # horizon hero card
    d.rounded_rectangle([48, 168, 1152, 418], 32, fill=(255, 255, 255, 14),
                        outline=(255, 255, 255, 50), width=2)
    hx0, hy0, hx1, hy1 = 72, 192, 1128, 394
    for y in range(hy0, hy1):  # dawn gradient inside horizon
        tt = (y - hy0) / (hy1 - hy0)
        col = (lerp((49, 46, 129), (126, 87, 194), tt / 0.4) if tt < 0.4
               else lerp((126, 87, 194), (244, 114, 182), (tt - 0.4) / 0.4) if tt < 0.8
               else lerp((244, 114, 182), (253, 164, 175), (tt - 0.8) / 0.2))
        d.line([(hx0 + 14, y), (hx1 - 14, y)], fill=col + (235,))
    sun_y = hy1 - 40 - int(38 * t)  # sun rises across the gif
    d.ellipse([W // 2 - 62, sun_y - 62, W // 2 + 62, sun_y + 62], fill=(255, 237, 213, 220))
    d.ellipse([W // 2 - 40, sun_y - 40, W // 2 + 40, sun_y + 40], fill=(253, 164, 175, 255))
    line_y = hy1 - 52
    d.line([(hx0 + 40, line_y), (hx1 - 40, line_y)], fill=(255, 255, 255, 230), width=4)
    d.text((hx0 + 24, hy0 + 16), "BREAK HORIZON · FINAL WEEK",
           font=font(18, True), fill=(255, 255, 255))
    times = ["09:20", "10:20", "11:20", "12:20", "13:20", "14:20", "15:20", "16:20"]
    for i in range(23):  # 23 breaks, every 20 min, 09:20..16:40
        x = hx0 + 40 + (hx1 - hx0 - 80) * (i + 1) / 24
        r = 9 + (3 if abs(i / 22 - t) < 0.06 else 0)
        d.ellipse([x - r, line_y - r, x + r, line_y + r], fill=(255, 255, 255),
                  outline=grad_color(i / 22), width=4)
    for i, lab in enumerate(times):
        x = hx0 + 40 + (hx1 - hx0 - 80) * (i * 3 + 1) / 24
        d.text((x - 24, line_y + 16), lab, font=font(15, True), fill=(255, 255, 255))
    # progression bars (left) + stats (right)
    d.text((52, 440), "Weekly progression — every … min", font=font(22, True),
           fill=(251, 207, 232))
    intervals = [45, 40, 35, 30, 25, 20]
    for i, v in enumerate(intervals):
        y = 478 + i * 40
        d.text((52, y), f"W{i + 1}", font=font(19, True), fill=(224, 231, 255))
        d.rounded_rectangle([104, y + 2, 104 + 430, y + 24], 11, fill=(255, 255, 255, 32))
        w = 430 * v / 45 * (0.82 + 0.18 * t)
        for x in range(int(w)):
            d.line([(104 + x, y + 2), (104 + x, y + 24)], fill=grad_color(x / 430))
        d.text((548, y), str(v), font=font(20, True), fill=(255, 255, 255))
    cards = [("FINAL INTERVAL", "20 min"), ("BREAKS / DAY", "23"),
             ("PLAN TOTAL", "455 breaks")]
    for i, (lab, val) in enumerate(cards):
        y = 440 + i * 92
        d.rounded_rectangle([700, y, 1152, y + 78], 24, fill=(255, 255, 255, 16),
                            outline=(255, 255, 255, 45))
        d.text((728, y + 12), lab, font=font(16, True), fill=grad_color(i / 2))
        d.text((728, y + 34), val, font=font(32, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.55).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=150, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
