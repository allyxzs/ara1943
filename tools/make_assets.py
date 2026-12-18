#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (244, 114, 182)
BG, PANEL, LINE, TXT, MUT = (11, 15, 23), (22, 32, 47), (38, 52, 76), (232, 237, 245), (159, 176, 199)
TITLE = 'Seed to Plate Notebook'
SUB = 'A tasting notebook for saved seed: germination, flavour, keep or refresh.'
STATS = [('Viable seeds', 211), ('Sow this many', 17), ('Overall score', 8.9), ('Reserve seeds', 194)]
MOTIF = 'packets'
N = 1943

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    if MOTIF == "tote":
        cols = [ACC, (74, 222, 128), (56, 189, 248), (244, 114, 182)]
        pts = [(cx + (x) * s, cy + (30 * math.sin(x / 55 + phase)) * s) for x in range(-170, 150, 8)]
        for i in range(0, len(pts) - 1, 2):
            d.line([pts[i], pts[i + 1]], fill=ACC, width=max(2, int(5 * s)))
        for i, dx in enumerate((-150, -70, 10, 90)):
            x, y = cx + dx * s, cy - 78 * s
            d.polygon([(x - 34 * s, y), (x, y - 30 * s), (x + 34 * s, y)], fill=cols[i])
            d.rounded_rectangle([x - 26 * s, y, x + 26 * s, y + 42 * s], radius=6 * s, fill=PANEL, outline=LINE, width=3)
            d.ellipse([x - 10 * s, y + 10 * s, x + 10 * s, y + 30 * s], fill=cols[i])
        bx, by = cx + 150 * s, cy + 6 * s
        d.polygon([(bx - 34 * s, by), (bx + 34 * s, by), (bx + 26 * s, by + 74 * s), (bx - 26 * s, by + 74 * s)], fill=(36, 26, 8), outline=ACC, width=4)
        d.arc([bx - 17 * s, by - 26 * s, bx + 17 * s, by + 8 * s], 180, 360, fill=ACC, width=max(2, int(5 * s)))
    elif MOTIF == "boxgrid":
        cols = [ACC, (74, 222, 128), (245, 158, 11), (244, 114, 182), (167, 139, 250), ACC, (250, 204, 21), (52, 211, 153), (251, 113, 133)]
        for r in range(3):
            for c in range(3):
                x, y = cx + (-108 + c * 76) * s, cy + (-84 + r * 60) * s
                bob = 3 * math.sin(phase + r + c) * s
                d.rounded_rectangle([x, y, x + 64 * s, y + 50 * s], radius=12 * s, fill=PANEL, outline=cols[r * 3 + c], width=3)
                d.ellipse([x + 18 * s, y + 11 * s + bob, x + 46 * s, y + 39 * s + bob], fill=cols[r * 3 + c])
    elif MOTIF == "garden":
        for r in range(4):
            y = cy + (-72 + r * 44) * s
            d.line([cx - 190 * s, y + 26 * s, cx + 190 * s, y + 26 * s], fill=(58, 42, 26), width=max(3, int(13 * s)))
            for i in range(6):
                x = cx + (-155 + i * 62) * s
                h = (14 + ((r * 6 + i) % 4) * 8 + 3 * math.sin(phase + i)) * s
                col = ACC if (r + i) % 3 else (245, 158, 11)
                d.line([x, y + 24 * s, x, y + 24 * s - h], fill=ACC, width=max(2, int(4 * s)))
                d.ellipse([x - 16 * s, y + 16 * s - h, x, y + 26 * s - h], fill=col)
                d.ellipse([x, y + 10 * s - h, x + 16 * s, y + 20 * s - h], fill=col)
    elif MOTIF == "packets":
        cols = [ACC, (245, 158, 11), (74, 222, 128), (56, 189, 248), (167, 139, 250)]
        for i, dx in enumerate((-170, -86, 0, 86, 170)):
            x, y = cx + (dx - 34) * s, cy + (-72 + (i % 2) * 26 + 4 * math.sin(phase + i)) * s
            d.rounded_rectangle([x, y, x + 68 * s, y + 128 * s], radius=9 * s, fill=(29, 20, 32), outline=cols[i], width=3)
            d.rounded_rectangle([x + 9 * s, y + 14 * s, x + 59 * s, y + 56 * s], radius=7 * s, fill=cols[i])
            d.ellipse([x + 24 * s, y + 24 * s, x + 44 * s, y + 46 * s], fill=BG)
            d.rounded_rectangle([x + 13 * s, y + 70 * s, x + 55 * s, y + 78 * s], radius=3, fill=MUT)
            d.rounded_rectangle([x + 18 * s, y + 88 * s, x + 50 * s, y + 96 * s], radius=3, fill=LINE)
    else:  # brazmap
        blob = [(cx + x * s, cy + y * s) for x, y in [(-70, -92), (10, -104), (84, -76), (118, -30), (88, 16), (62, 66), (18, 104), (-24, 76), (-78, 52), (-112, -2), (-104, -58)]]
        d.polygon(blob, fill=(23, 18, 51), outline=ACC, width=4)
        for x, y, col in [(-38, -58, (74, 222, 128)), (76, -34, (245, 158, 11)), (8, -6, ACC), (52, 34, (56, 189, 248)), (16, 70, (244, 114, 182))]:
            px, py = cx + x * s, cy + y * s
            rr = (15 + 3 * math.sin(phase + x)) * s
            d.ellipse([px - rr - 7 * s, py - rr - 7 * s, px + rr + 7 * s, py + rr + 7 * s], outline=col, width=2)
            d.ellipse([px - rr, py - rr, px + rr, py + rr], fill=col)

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx - i * 3, 0), (wpx, i * 2)], fill=tuple(int(BG[c] + (ACC[c] - BG[c]) * 0.10 * (1 - i / 160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(40 if full else 30, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:76], font=font(20), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx - 250 + i * 66
        d.rounded_rectangle([x, 44, x + 56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x + 14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx // 2, int(hpx * 0.52), 1.45 if full else 1.05, phase)
    if full:
        cw = (wpx - 96 - 3 * 16) // 4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48 + i * (cw + 16); y = hpx - 168
            d.rounded_rectangle([x, y, x + cw, y + 118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x + 20, y + 18), str(val), font=font(38, True), fill=ACC)
            d.text((x + 20, y + 72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i * 0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
