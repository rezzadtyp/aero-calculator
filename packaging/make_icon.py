"""Draws the app icon (packaging/calculator.png): a glossy Aero-style calculator."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

SIZE = 256
SCALE = 4  # supersample for smooth edges
S = SIZE * SCALE


def lerp(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def gradient_rect(size, stops):
    w, h = size
    img = Image.new("RGBA", size)
    px = img.load()
    for y in range(h):
        t = y / max(h - 1, 1)
        for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
            if t <= t1:
                color = lerp(c0, c1, (t - t0) / max(t1 - t0, 1e-6))
                break
        for x in range(w):
            px[x, y] = color
    return img


def rounded(base, box, radius, stops, outline=None, width=0):
    x0, y0, x1, y1 = [round(v * SCALE) for v in box]
    fill = gradient_rect((x1 - x0, y1 - y0), stops)
    mask = Image.new("L", fill.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, fill.size[0] - 1, fill.size[1] - 1), radius * SCALE, fill=255
    )
    base.paste(fill, (x0, y0), mask)
    if outline:
        ImageDraw.Draw(base).rounded_rectangle(
            (x0, y0, x1 - 1, y1 - 1), radius * SCALE, outline=outline, width=width * SCALE
        )


def key(base, box, top, mid, low, glow, edge):
    x0, y0, x1, y1 = box
    rounded(base, box, 5, [(0, top), (0.48, mid), (0.52, low), (1, glow)], edge, 1)
    rounded(
        base,
        (x0 + 2, y0 + 2, x1 - 2, y0 + (y1 - y0) * 0.46),
        3,
        [(0, (255, 255, 255, 190)), (1, (255, 255, 255, 60))],
    )


def main():
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))

    shadow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle(
        (40 * SCALE, 20 * SCALE, 216 * SCALE, 248 * SCALE), 22 * SCALE, fill=(10, 50, 80, 110)
    )
    img.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(6 * SCALE)))

    # Glass body.
    rounded(
        img,
        (38, 12, 218, 242),
        22,
        [(0, (214, 234, 246, 255)), (0.5, (167, 204, 228, 255)), (1, (120, 174, 210, 255))],
        (90, 130, 160, 255),
        2,
    )

    # LCD.
    rounded(
        img,
        (54, 30, 202, 86),
        9,
        [(0, (240, 249, 253, 255)), (0.5, (220, 237, 245, 255)), (1, (205, 232, 243, 255))],
        (110, 145, 170, 255),
        2,
    )
    draw = ImageDraw.Draw(img)
    ink = (28, 58, 85, 255)
    # A blocky "0" in seven-segment style on the LCD.
    for seg in [
        (160, 42, 186, 47),
        (160, 70, 186, 75),
        (157, 45, 162, 72),
        (184, 45, 189, 72),
    ]:
        draw.rectangle([v * SCALE for v in seg], fill=ink)

    green = ((169, 221, 155, 255), (107, 189, 95, 255), (68, 159, 61, 255), (99, 194, 82, 255), (58, 124, 55, 255))
    blue = ((134, 205, 238, 255), (58, 159, 214, 255), (21, 122, 184, 255), (54, 173, 230, 255), (20, 95, 141, 255))
    orange = ((251, 199, 144, 255), (243, 159, 85, 255), (229, 123, 45, 255), (243, 154, 75, 255), (176, 96, 31, 255))
    white = ((250, 253, 254, 255), (228, 238, 244, 255), (207, 224, 234, 255), (227, 239, 246, 255), (143, 168, 185, 255))
    cyan = ((169, 239, 252, 255), (90, 211, 239, 255), (29, 179, 220, 255), (63, 212, 244, 255), (33, 144, 176, 255))

    rows = [
        [orange, green, green, green],
        [white, white, white, blue],
        [white, white, white, blue],
        [white, white, white, cyan],
    ]
    x0, y0, kw, kh, gap = 54, 100, 32, 30, 6
    for r, row in enumerate(rows):
        for c, colors in enumerate(row):
            x = x0 + c * (kw + gap)
            y = y0 + r * (kh + gap)
            key(img, (x, y, x + kw, y + kh), *colors)

    img = img.resize((SIZE, SIZE), Image.LANCZOS)
    out = Path(__file__).with_name("calculator.png")
    img.save(out, optimize=True)
    print(out)


if __name__ == "__main__":
    main()
