"""Draw the Kerf logo: a green tile with a white K whose arms stand a blade's width off the stem.
That slit is the kerf, the cut a blade leaves. Run from matcraft/app: python assets/make-logo.py
Writes assets/kerf.png (1024 px), assets/kerf-256.png and assets/kerf.ico (16 to 256 px)."""
import pathlib
from PIL import Image, ImageDraw

HERE = pathlib.Path(__file__).resolve().parent
S = 4096  # drawn 4x larger, then scaled down for smooth edges
k = S / 1024


def pt(x, y):
    return (x * k, y * k)


def draw():
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    # tile: vertical gradient, rounded corners
    grad = Image.new("RGBA", (S, S))
    top, bot = (0x16, 0xb9, 0x7c), (0x0a, 0x6e, 0x48)
    gd = ImageDraw.Draw(grad)
    for y in range(S):
        t = y / (S - 1)
        gd.line([(0, y), (S, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(top, bot)) + (255,))
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([pt(56, 56), pt(968, 968)], radius=210 * k, fill=255)
    img.paste(grad, (0, 0), mask)
    d = ImageDraw.Draw(img)
    # a faint cutting-mat grid
    grid = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    g = ImageDraw.Draw(grid)
    for i in range(1, 8):
        v = 56 + i * 114
        g.line([pt(v, 56), pt(v, 968)], fill=(255, 255, 255, 22), width=round(4 * k))
        g.line([pt(56, v), pt(968, v)], fill=(255, 255, 255, 22), width=round(4 * k))
    img.alpha_composite(Image.composite(grid, Image.new("RGBA", (S, S)), mask))
    d = ImageDraw.Draw(img)
    white = (255, 255, 255, 255)
    # the K: a stem, and a chevron cut free of it
    d.rounded_rectangle([pt(286, 250), pt(412, 774)], radius=18 * k, fill=white)
    d.polygon([pt(604, 250), pt(748, 250), pt(612, 512), pt(748, 774), pt(604, 774), pt(470, 512)], fill=white)
    # the blade's path through the slit, in pale mint
    d.line([pt(441, 200), pt(441, 824)], fill=(0xc8, 0xf5, 0xe1, 255), width=round(10 * k))
    return img


def main():
    big = draw()
    big.resize((1024, 1024), Image.LANCZOS).save(HERE / "kerf.png")
    big.resize((256, 256), Image.LANCZOS).save(HERE / "kerf-256.png")
    sizes = [16, 24, 32, 48, 64, 128, 256]
    big.resize((256, 256), Image.LANCZOS).save(HERE / "kerf.ico", sizes=[(s, s) for s in sizes])
    print("wrote kerf.png, kerf-256.png, kerf.ico")


if __name__ == "__main__":
    main()
