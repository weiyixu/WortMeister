"""Generate all icon assets from assets/Designer.png (1024x1024 RGBA).

Outputs:
  assets/icon.png               512x512 copy of the master icon
  assets/icon.ico               multi-size icon embedded into the Windows exe
  assets/icon_rgba.bin          128x128 raw RGBA bytes used for the window icon
  web/public/icons/icon-*.png   PWA icons (180, 192, 512)

Usage: python assets/make_icons.py   (requires Pillow)
"""
import os
from PIL import Image

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(here)
src = Image.open(os.path.join(here, 'Designer.png')).convert('RGBA')


def resized(n):
    return src.resize((n, n), Image.LANCZOS)


resized(512).save(os.path.join(here, 'icon.png'))

sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
src.save(os.path.join(here, 'icon.ico'), format='ICO', sizes=sizes)

with open(os.path.join(here, 'icon_rgba.bin'), 'wb') as f:
    f.write(resized(128).tobytes())

pwa = os.path.join(root, 'web', 'public', 'icons')
os.makedirs(pwa, exist_ok=True)
for n in (180, 192, 512):
    resized(n).save(os.path.join(pwa, 'icon-%d.png' % n))

print('icons written from', src.size)
