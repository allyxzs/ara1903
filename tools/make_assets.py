#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = '#f472b6'; ACCENT2 = '#fb923c'; HERO = 'cups'
TITLE = 'ARA 1903 · Recipe Scaler Lab'; SUB = 'Measuring cup stack'; CARDS = [('FACTOR', 'x2.5'), ('SERVINGS', '4 -> 10'), ('FLOUR', '100%')]; LABELS = ['500 g', '2.5 cup', '5 un', 'baker % · per serving']
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 11, 20)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7+int(8*y/H), 11+int(12*y/H), 20+int(18*y/H)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT)+(52,))
    d.ellipse([840, 430, 1380, 920], fill=hx(ACCENT2)+(42,))
    d.rounded_rectangle([48, 36, 700, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), TITLE, font=font(24, True), fill=(238,246,255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(10,14,22) if i == 0 else (220,232,245))
    d.text((52, 118), SUB, font=font(29, True), fill=(240,248,255))
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255,255,255,16), outline=(255,255,255,50), width=2)
    if HERO == "stall":
        for i in range(8):
            x = 72 + i*76
            d.polygon([(x, 196), (x+76, 196), (x+62, 252), (x+14, 252)],
                      fill=hx(ACCENT) if i % 2 == 0 else (255,255,255,215))
        for r in range(3):
            y = 300 + r*128
            d.line([(84, y+92), (664, y+92)], fill=hx(ACCENT2), width=10)
            for c in range(4):
                x = 96 + c*146
                d.rounded_rectangle([x, y+34, x+122, y+92], 10, fill=(120,72,30,235), outline=hx(ACCENT), width=3)
                for k in range(3):
                    cx = x + 26 + k*36; cy = y + 30 - int(6*math.sin(t*6.28 + r + c + k))
                    d.ellipse([cx-17, cy-17, cx+17, cy+17], fill=hx(ACCENT if (r+c+k) % 2 else ACCENT2))
        d.text((84, 640), LABELS[0], font=font(22, True), fill=(235,242,250))
    elif HERO == "wheel":
        cx, cy, R = 330, 445, 205
        for i in range(12):
            a0 = -90 + i*30; a1 = a0 + 27
            col = hx(ACCENT) if i == 11 else (hx(ACCENT2) if i % 3 == 0 else (255,255,255))
            d.pieslice([cx-R, cy-R, cx+R, cy+R], a0, a1, fill=col+(225,))
        d.ellipse([cx-92, cy-92, cx+92, cy+92], fill=(9,15,26,255), outline=(255,255,255,160), width=3)
        d.text((cx-58, cy-30), LABELS[0], font=font(34, True), fill=hx(ACCENT))
        d.text((cx-58, cy+14), LABELS[1], font=font(20, True), fill=(235,242,250))
        ang = math.radians(-90 + 345 + 30*t)
        px, py = cx + int((R-24)*math.cos(ang)), cy + int((R-24)*math.sin(ang))
        d.ellipse([px-16, py-16, px+16, py+16], fill=(255,255,255), outline=hx(ACCENT), width=5)
        for i, lab in enumerate(LABELS[2:5]):
            y = 280 + i*118
            d.rounded_rectangle([570, y, 668, y+88], 12, fill=(120,72,30,235), outline=hx(ACCENT), width=3)
            d.ellipse([592, y+14, 646, y+58], fill=hx(ACCENT2 if i % 2 else ACCENT))
            d.text((578, y+62), lab, font=font(15, True), fill=(255,255,255))
    elif HERO == "shelf":
        fills = [0.85, 0.35, 0.65, 0.15, 0.95, 0.5, 0.25, 0.75, 0.45, 0.9, 0.2, 0.6]
        for r in range(3):
            y = 268 + r*148
            d.line([(84, y+104), (664, y+104)], fill=hx(ACCENT2), width=12)
            for c in range(4):
                x = 104 + c*146; f = fills[r*4+c]
                d.rounded_rectangle([x, y, x+96, y+104], 16, fill=(255,255,255,28), outline=(255,255,255,150), width=3)
                fh = int(92*f)
                col = (248,113,113) if f < 0.22 else (hx(ACCENT) if f < 0.55 else hx(ACCENT2))
                d.rounded_rectangle([x+7, y+104-fh, x+89, y+97], 12, fill=col+(225,))
                d.rectangle([x+24, y-14, x+72, y+2], fill=hx(ACCENT))
        d.text((84, 640), LABELS[0], font=font(22, True), fill=(235,242,250))
    elif HERO == "cups":
        cups = [(120, 300, 150, 330, 0.8), (310, 380, 130, 250, 0.55), (480, 450, 110, 180, 0.7)]
        for i, (x, y, w, h, f) in enumerate(cups):
            d.polygon([(x, y), (x+w, y), (x+w-22, y+h), (x+22, y+h)], outline=(255,255,255,190), width=5)
            fh = int(h*f) + int(8*math.sin(t*6.28 + i*2))
            d.polygon([(x+14, y+h-fh), (x+w-14, y+h-fh), (x+w-22, y+h-6), (x+22, y+h-6)],
                      fill=(hx(ACCENT) if i != 1 else hx(ACCENT2))+(220,))
            for k in range(4):
                ty = y + 34 + k*int(h/4.4)
                d.line([(x+w-44, ty), (x+w-16, ty)], fill=(255,255,255,200), width=4)
            d.text((x+16, y-46), LABELS[i], font=font(26, True), fill=hx(ACCENT))
        d.text((96, 648), LABELS[3], font=font(22, True), fill=(235,242,250))
    else:
        for r in range(3):
            y = 250 + r*148; shift = int(14*math.sin(t*6.28 + r*2))
            d.rounded_rectangle([96+shift, y, 300+shift, y+104], 22, fill=(255,255,255,26), outline=hx(ACCENT), width=3)
            d.rounded_rectangle([448-shift, y, 652-shift, y+104], 22, fill=hx(ACCENT)+(215,))
            d.text((126+shift, y+34), LABELS[r*2], font=font(27, True), fill=(240,248,255))
            d.text((478-shift, y+34), LABELS[r*2+1], font=font(27, True), fill=(10,14,22))
            d.line([(318, y+52), (430, y+52)], fill=hx(ACCENT2), width=9)
            d.polygon([(430, y+52), (402, y+36), (402, y+68)], fill=hx(ACCENT2))
            d.polygon([(318, y+52), (346, y+36), (346, y+68)], fill=hx(ACCENT2))
    for i, (lab, val) in enumerate(CARDS):
        y = 180 + i*132
        d.rounded_rectangle([732, y, 1152, y+112], 28, fill=(255,255,255,18), outline=(255,255,255,45))
        d.text((762, y+18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y+48), val, font=font(36, True), fill=(255,255,255))
    d.rounded_rectangle([732, 576, 1152, 690], 28, fill=hx(ACCENT)+(230,))
    d.text((762, 606), "127.0.0.1 · offline", font=font(26, True), fill=(10,14,22))
    d.text((762, 642), "EN / PT / ES", font=font(22, True), fill=(10,14,22))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
