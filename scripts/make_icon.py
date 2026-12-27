"""Crop logo.png into the Audio Keep-Alive app icon.

Source: 2048x2048 artwork with the rounded-square logo tile on a warm
background (plus an outer shadow and a small sparkle). This script crops the
tile, adds clean rounded corners and a soft shadow, then writes:

    assets/audio-keep-alive.png      1024x1024 master (RGBA)
    assets/audio-keep-alive-512.png  preview
    assets/audio-keep-alive.ico      multi-size Windows icon
    docs/screenshots/app-icon.png    documentation preview

Run from the project root:  python scripts\\make_icon.py
Requires Pillow (PIL).
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
SCREENSHOTS = ROOT / "docs" / "screenshots"

# Tile bounds measured on logo.png (2048x2048); crop just inside the outer
# shadow so the new rounded mask gives clean, transparent corners.
CROP = (346, 346, 1701, 1701)  # 1355x1355
TILE = 960                    # tile size on the 1024 master
MARGIN = 32                   # room for the soft shadow
CANVAS = TILE + 2 * MARGIN    # 1024
CORNER_RADIUS = 224           # matches the rounded tile in the source
ICO_SIZES = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)]


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    SCREENSHOTS.mkdir(parents=True, exist_ok=True)
    source = Image.open(ROOT / "logo.png").convert("RGB")
    if source.size != (2048, 2048):
        raise SystemExit(f"logo.png must be 2048x2048, got {source.size}")

    tile = source.crop(CROP).resize((TILE, TILE), Image.LANCZOS).convert("RGBA")

    # Supersampled rounded mask for smooth edges.
    ss = 4
    mask_big = Image.new("L", (TILE * ss, TILE * ss), 0)
    ImageDraw.Draw(mask_big).rounded_rectangle(
        [0, 0, TILE * ss - 1, TILE * ss - 1], radius=CORNER_RADIUS * ss, fill=255
    )
    mask = mask_big.resize((TILE, TILE), Image.LANCZOS)
    tile.putalpha(mask)

    # Soft drop shadow, matching the source artwork's look on both light and
    # dark taskbars/desktops.
    shadow_full = Image.new("L", (CANVAS, CANVAS), 0)
    shadow_full.paste(mask, (MARGIN, MARGIN + 10))
    shadow_full = shadow_full.filter(ImageFilter.GaussianBlur(14))
    shadow = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    shadow.putalpha(shadow_full.point(lambda value: int(value * 0.33)))

    master = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    master.alpha_composite(shadow)
    master.alpha_composite(tile, (MARGIN, MARGIN))

    master.save(ASSETS / "audio-keep-alive.png")
    master.resize((512, 512), Image.LANCZOS).save(ASSETS / "audio-keep-alive-512.png")
    master.save(ASSETS / "audio-keep-alive.ico", format="ICO", sizes=ICO_SIZES)
    master.resize((256, 256), Image.LANCZOS).save(SCREENSHOTS / "app-icon.png")

    # Preview strip: large icon plus every size on dark (top) and light
    # (bottom) backgrounds, matching the two logo variants in the brief.
    preview = Image.new("RGB", (760, 430), (244, 243, 239))
    ImageDraw.Draw(preview).rectangle([0, 0, 760, 214], fill=(24, 24, 22))
    big = master.resize((180, 180), Image.LANCZOS)
    preview.paste(big, (28, 17), big)
    x = 240
    for size in [16, 20, 24, 32, 40, 48, 64, 128]:
        icon = master.resize((size, size), Image.LANCZOS)
        preview.paste(icon, (x, 107 - size // 2), icon)
        preview.paste(icon, (x, 322 - size // 2), icon)
        x += size + 20
    preview.save(SCREENSHOTS / "icon-sizes.png")

    print(f"wrote {ASSETS / 'audio-keep-alive.ico'} ({(ASSETS / 'audio-keep-alive.ico').stat().st_size} bytes)")
    print(f"wrote {ASSETS / 'audio-keep-alive.png'}")
    print(f"wrote {SCREENSHOTS / 'app-icon.png'} and {SCREENSHOTS / 'icon-sizes.png'}")


if __name__ == "__main__":
    main()
