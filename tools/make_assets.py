#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark premium dashboard, archive blue, filing-cabinet
drawers with tabs and mono labels, neon-blue accent.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#38bdf8"
ACCENT2 = "#2563eb"


def font(size, bold=False, mono=False):
    if mono:
        names = ["DejaVuSansMono-Bold.ttf" if bold else "DejaVuSansMono.ttf"]
    else:
        names = ["DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"]
    for name in names:
        path = "/usr/share/fonts/truetype/dejavu/" + name
        if os.path.exists(path):
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


# Demo drawers, highest preservation risk first (matches ./bin/ara1307 demo).
DRAWERS = [
    ("HER-006", "Textile Pattern Ledger", "DOC · 1965", 89.5, "critical", (248, 113, 113), 25),
    ("HER-004", "Silent Newsreel Reel 12", "RealMedia · 1927", 81.8, "critical", (248, 113, 113), 38),
    ("HER-003", "Municipal Council Minutes", "PDF · 1910", 59.3, "high", (251, 146, 60), 62),
    ("HER-005", "Harbour Festival Photos", "JPEG · 1932", 57.0, "high", (251, 146, 60), 50),
    ("HER-002", "Oral History - River Workers", "WAV · 1978", 21.5, "low", (52, 211, 153), 75),
    ("HER-001", "Harbour Festival Photos", "TIFF · 1932", 3.0, "low", (52, 211, 153), 100),
]


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 11, 28))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(4 + int(6 * y / H), 11 + int(14 * y / H), 28 + int(30 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=hx(ACCENT2) + (70,))
    d.ellipse([840, 440, 1380, 920], fill=hx(ACCENT) + (40,))
    # top bar
    d.rounded_rectangle([48, 32, 620, 88], 28, fill=(147, 197, 253, 26), outline=(147, 197, 253, 70))
    d.text((74, 47), "ARA 1307 · Cultural Heritage Archive", font=font(24, True), fill=(227, 237, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 32, x + 60, 88], 28, fill=hx(ACCENT2) if i == 0 else (147, 197, 253, 30))
        d.text((x + 15, 49), lab, font=font(19, True), fill=(239, 246, 255) if i == 0 else (191, 219, 254))
    d.text((52, 108), "Archive drawers — preservation risk first", font=font(29, True), fill=(240, 248, 255))
    # filing-cabinet drawer grid (2 rows x 3)
    for i, (rid, title, meta, risk, level, col, comp) in enumerate(DRAWERS):
        x = 48 + (i % 3) * 376
        y = 168 + (i // 3) * 238
        open_px = int(10 * t) if i == 0 else 0  # top drawer slides open in the gif
        sel = i == 0
        d.rounded_rectangle(
            [x, y + open_px, x + 352, y + 214 + open_px], 16,
            fill=(30, 64, 140, 90), outline=hx(ACCENT) + (255,) if sel else (96, 165, 250, 110),
            width=3 if sel else 2,
        )
        # tab with mono label
        d.rounded_rectangle([x + 20, y + open_px, x + 190, y + 34 + open_px], 8, fill=(11, 36, 80, 255), outline=(147, 197, 253, 140))
        d.text((x + 34, y + 7 + open_px), rid, font=font(19, True, mono=True), fill=(147, 197, 253))
        d.text((x + 22, y + 48 + open_px), title[:30], font=font(21, True), fill=(255, 255, 255))
        d.text((x + 22, y + 80 + open_px), meta, font=font(18, mono=True), fill=(147, 180, 228))
        # risk badge
        label = f"risk {risk:.1f} · {level}"
        d.rounded_rectangle([x + 22, y + 108 + open_px, x + 22 + 13 * len(label), y + 140 + open_px], 16, fill=col + (60,), outline=col + (220,))
        d.text((x + 36, y + 114 + open_px), label, font=font(17, True), fill=col)
        # metadata completeness bar (grows with t)
        d.rounded_rectangle([x + 22, y + 152 + open_px, x + 330, y + 166 + open_px], 7, fill=(147, 197, 253, 45))
        w = int(308 * comp / 100 * (0.75 + 0.25 * t))
        d.rounded_rectangle([x + 22, y + 152 + open_px, x + 22 + w, y + 166 + open_px], 7, fill=hx(ACCENT))
        d.text((x + 22, y + 172 + open_px), f"metadata {comp}%", font=font(16), fill=(169, 195, 234))
        # drawer handle
        d.rounded_rectangle([x + 126, y + 192 + open_px, x + 226, y + 204 + open_px], 6, fill=(203, 225, 255, 220))
    # bottom stat strip
    stats = [("RECORDS", "6"), ("MEAN METADATA", "58%"), ("MEAN RISK", "52.0"), ("DUPLICATES", "1 group")]
    for i, (lab, val) in enumerate(stats):
        x = 48 + i * 282
        d.rounded_rectangle([x, 656, x + 262, 722], 20, fill=(147, 197, 253, 26), outline=(147, 197, 253, 60))
        d.text((x + 20, 666), lab, font=font(15, True), fill=hx(ACCENT))
        d.text((x + 20, 686), val, font=font(27, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(
        os.path.join(ROOT, "assets", "demo.gif"),
        save_all=True, append_images=frames[1:], duration=140, loop=0,
    )
    print("assets ok")


if __name__ == "__main__":
    main()
