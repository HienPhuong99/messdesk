"""MessDesk icon: ZaLỏ Classic (Zalo's rounded square and speech bubble in #0068FF
with vector ZaLỏ lettering), drawn per size: a shadow when large, bigger and
without shadow when small.

    python3 branding/icon.py OUT_DIR   # icon-16.svg ... icon-1024.svg

Render each SVG at its own size (Chrome headless keeps the transparency:
--headless=new --force-device-scale-factor=1 --default-background-color=00000000
--window-size=N,N --screenshot=icon-N.png), copy icon-1024.png to app-icon.png
and run `npx tauri icon app-icon.png -o <dir>` for icon.ico and the Square*/Store
logos, then replace icon.icns (iconutil -c icns on an .iconset of the per-size
PNGs) and 32x32, 64x64, 128x128, 128x128@2x and icon.png (512) with the per-size
renders; the site's favicons, icon-256/512 and mark.png (128) too, then og.png
from og.html.

    python3 branding/icon.py --themes OUT_DIR   # zalo-256.svg ... teams-512.svg

The icons the app shows while it runs with the Zalo, WhatsApp or Teams theme (see
icon.rs): Zalo uses the clean ZaLỏ Classic icon, while WhatsApp and Teams use
that app's own logo (brands/: WhatsApp's public domain on Wikimedia Commons,
Teams' as Teams draws it) with MessDesk's ZaLỏ icon as a badge in the corner, at
512 for the Dock and 256 for the window and tray. Render them as above into
src-tauri/icons/themes/."""
import math, pathlib, re, sys

def superellipse(cx, cy, w, h, n, steps=720):
    pts = []
    for i in range(steps):
        t = 2 * math.pi * i / steps
        c, s = math.cos(t), math.sin(t)
        pts.append(f"{cx + (w/2) * math.copysign(abs(c) ** (2/n), c):.2f},{cy + (h/2) * math.copysign(abs(s) ** (2/n), s):.2f}")
    return "M" + " L".join(pts) + " Z"

SQUIRCLE = superellipse(512, 512, 824, 824, 5.0)

ZALO_SQUIRCLE = "M22.782 0.166016H27.199C33.2653 0.166016 36.8103 1.05701 39.9572 2.74421C43.1041 4.4314 45.5875 6.89585 47.2557 10.0428C48.9429 13.1897 49.8339 16.7347 49.8339 22.801V27.1991C49.8339 33.2654 48.9429 36.8104 47.2557 39.9573C45.5685 43.1042 43.1041 45.5877 39.9572 47.2559C36.8103 48.9431 33.2653 49.8341 27.199 49.8341H22.8009C16.7346 49.8341 13.1896 48.9431 10.0427 47.2559C6.89583 45.5687 4.41243 43.1042 2.7442 39.9573C1.057 36.8104 0.166016 33.2654 0.166016 27.1991V22.801C0.166016 16.7347 1.057 13.1897 2.7442 10.0428C4.43139 6.89585 6.89583 4.41245 10.0427 2.74421C13.1707 1.05701 16.7346 0.166016 22.782 0.166016Z"
ZALO_SHADOW = "M49.8336 26.4736V27.1994C49.8336 33.2657 48.9427 36.8107 47.2555 39.9576C45.5683 43.1045 43.1038 45.5879 39.9569 47.2562C36.81 48.9434 33.265 49.8344 27.1987 49.8344H22.8007C17.8369 49.8344 14.5612 49.2378 11.8104 48.0966L7.27539 43.4267L49.8336 26.4736Z"
ZALO_BUBBLE = "M7.779 43.5892C10.1019 43.846 13.0061 43.1836 15.0682 42.1825C24.0225 47.1318 38.0197 46.8954 46.4923 41.4732C46.8209 40.9803 47.1279 40.4677 47.4128 39.9363C49.1062 36.7779 50.0004 33.22 50.0004 27.1316V22.7175C50.0004 16.629 49.1062 13.0711 47.4128 9.91273C45.7385 6.75436 43.2461 4.28093 40.0877 2.58758C36.9293 0.894239 33.3714 0 27.283 0H22.8499C17.6644 0 14.2982 0.652754 11.4699 1.89893C11.3153 2.03737 11.1636 2.17818 11.0151 2.32135C2.71734 10.3203 2.08658 27.6593 9.12279 37.0782C9.13064 37.0921 9.13933 37.1061 9.14889 37.1203C10.2334 38.7185 9.18694 41.5154 7.55068 43.1516C7.28431 43.399 7.37944 43.5512 7.779 43.5892Z"

ZALO_Z_PATH = "M20.5632 17H10.8382V19.0853H17.5869L10.9329 27.3317C10.7244 27.635 10.5728 27.9194 10.5728 28.5639V29.0947H19.748C20.203 29.0947 20.5822 28.7156 20.5822 28.2606V27.1421H13.4922L19.748 19.2938C19.8428 19.1801 20.0134 18.9716 20.0893 18.8768L20.1272 18.8199C20.4874 18.2891 20.5632 17.8341 20.5632 17.2844V17Z"
ZALO_A_RING = "M25.814 19.6924C23.1979 19.6924 21.0747 21.8156 21.0747 24.4317C21.0747 27.0478 23.1979 29.171 25.814 29.171C28.4301 29.171 30.5533 27.0478 30.5533 24.4317C30.5723 21.8156 28.4491 19.6924 25.814 19.6924ZM25.814 27.2184C24.2785 27.2184 23.0273 25.9672 23.0273 24.4317C23.0273 22.8962 24.2785 21.645 25.814 21.645C27.3495 21.645 28.6007 22.8962 28.6007 24.4317C28.6007 25.9672 27.3685 27.2184 25.814 27.2184Z"
ZALO_A_STEM = "M29.4562 29.0944H30.5747V19.957H28.6221V28.2793C28.6221 28.7153 29.0012 29.0944 29.4562 29.0944Z"
ZALO_L_UPPER = "M30.45 17H32.53V27.04H36.65V28.26C36.65 28.72 36.27 29.09 35.81 29.09H31.28C30.82 29.09 30.45 28.72 30.45 28.26V17Z"
ZALO_O_PATH = "M40.4867 19.6162C37.8516 19.6162 35.7095 21.7584 35.7095 24.3934C35.7095 27.0285 37.8516 29.1707 40.4867 29.1707C43.1217 29.1707 45.2639 27.0285 45.2639 24.3934C45.2639 21.7584 43.1217 19.6162 40.4867 19.6162ZM40.4867 27.2181C38.9322 27.2181 37.681 25.9669 37.681 24.4124C37.681 22.8579 38.9322 21.6067 40.4867 21.6067C42.0412 21.6067 43.2924 22.8579 43.2924 24.4124C43.2924 25.9669 42.0412 27.2181 40.4867 27.2181Z"
HOOK_ABOVE_PATH = "M40.25 13.85 C40.25 12.7 41.1 12.05 42.15 12.05 C43.25 12.05 44.0 12.75 44.0 13.7 C44.0 14.8 42.8 15.1 42.2 15.8 C41.95 16.1 41.9 16.5 41.95 17.3"

def zalo_classic_inner():
    """Mẫu 01 — ZaLỏ Classic in a 50x50 viewBox."""
    return (
        f'<path fill-rule="evenodd" clip-rule="evenodd" d="{ZALO_SQUIRCLE}" fill="#0068FF"/>'
        f'<path opacity="0.12" fill-rule="evenodd" clip-rule="evenodd" d="{ZALO_SHADOW}" fill="#001A33"/>'
        f'<path fill-rule="evenodd" clip-rule="evenodd" d="{ZALO_BUBBLE}" fill="#FFFFFF"/>'
        f'<g transform="translate(27.8,24.4) scale(0.93) translate(-27.8,-23.6)">'
        f'<g fill="#0068FF">'
        f'<g transform="translate(-1.7,0)"><path d="{ZALO_Z_PATH}"/></g>'
        f'<g transform="translate(-1.5,0)"><path d="{ZALO_A_RING}"/><path d="{ZALO_A_STEM}"/></g>'
        f'<path d="{ZALO_L_UPPER}"/>'
        f'<g transform="translate(1.5,0)"><path d="{ZALO_O_PATH}"/></g>'
        f'</g>'
        f'<path d="{HOOK_ABOVE_PATH}" fill="none" stroke="#0068FF" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"/>'
        f'</g>'
    )

def svg(size):
    small = size <= 32
    transform = "translate(52,52) scale(18.4)" if small else "translate(100,100) scale(16.48)"
    shadow_def = "" if small else f'<defs><filter id="iconshadow" filterUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024"><feDropShadow dx="0" dy="8" stdDeviation="{8 if size >= 256 else 5}" flood-color="#000" flood-opacity="0.3"/></filter></defs>\n'
    group_open = f'<g transform="{transform}">' if small else f'<g filter="url(#iconshadow)"><g transform="{transform}">'
    group_close = "</g>" if small else "</g></g>"
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 1024 1024">
{shadow_def}{group_open}{zalo_classic_inner()}{group_close}
</svg>'''

BRANDS = pathlib.Path(__file__).parent / "brands"

def inner(svg_text):
    """What is inside an SVG's outer <svg> element."""
    return svg_text[svg_text.index(">", svg_text.index("<svg")) + 1:svg_text.rindex("</svg>")]

def brand(name):
    """The brand's logo, drawn in the icon's 1024 square like MessDesk's own."""
    logo = (BRANDS / f"{name}.svg").read_text()
    if name == "zalo":
        # Zalo's logo is its whole app icon, a rounded square (50 units).
        return f'<g filter="url(#logoshadow)"><g transform="translate(100,100) scale({824 / 50})">{inner(logo)}</g></g>'
    if name == "teams":
        # Teams' logo alone (20 units from 2,2), on a white square as its app shows it.
        return f'''<g filter="url(#logoshadow)"><path d="{SQUIRCLE}" fill="#ffffff"/></g>
<g transform="translate(176,176) scale(28)">{inner(logo)}</g>'''
    # WhatsApp's is the bubble alone: on a green square, as its app shows it,
    # without the logo's grey shadow (filter a) or the path drawn under the
    # same one again (its gradient isn't in the file).
    paths = [p for p in re.findall(r"<path[^>]*/>", logo) if 'filter="url(#a)"' not in p and "linearGradient1780" not in p]
    defs = re.search(r"<defs>.*?</defs>", logo).group(0)
    return f'''<g filter="url(#logoshadow)"><path d="{SQUIRCLE}" fill="url(#wa)"/></g>
{defs}<g transform="translate({512 - 87.2 * 3.6:.1f},{512 - 87.2 * 3.6:.1f}) scale(3.6)">{"".join(paths)}</g>'''

def themed(size, name):
    """A brand's logo with MessDesk's icon as a badge on its bottom right corner."""
    if name == "zalo":
        return svg(size)
    badge = inner(svg(64))
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 1024 1024">
<defs>
  <filter id="logoshadow" filterUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024"><feDropShadow dx="0" dy="8" stdDeviation="8" flood-color="#000" flood-opacity="0.35"/></filter>
  <linearGradient id="wa" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5FE07A"/><stop offset="1" stop-color="#1FAF4B"/></linearGradient>
</defs>
{brand(name)}
<g transform="translate(600,600) scale(0.41)">{badge}</g>
</svg>'''

if __name__ == "__main__":
    if sys.argv[1] == "--themes":
        out = pathlib.Path(sys.argv[2])
        for name in ("zalo", "whatsapp", "teams"):
            for size in (256, 512):
                (out / f"{name}-{size}.svg").write_text(themed(size, name))
        sys.exit()
    out = pathlib.Path(sys.argv[1])
    for size in (16, 32, 64, 128, 256, 512, 1024):
        (out / f"icon-{size}.svg").write_text(svg(size))
