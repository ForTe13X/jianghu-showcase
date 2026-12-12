"""Native-size review assembly only; never a production image asset."""
from pathlib import Path
import argparse
import hashlib
import json
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
parser = argparse.ArgumentParser()
parser.add_argument('--asset', default='stone_pavilion.png')
parser.add_argument('--style', default='pavilion_style_reference_2.png')
args = parser.parse_args()
asset_path = HERE / args.asset
asset = Image.open(asset_path).convert('RGBA')
ground = Image.open(HERE.parent / 'bamboo_v34/ground.png').convert('RGBA')
actor_path = ROOT / 'labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png'
# This is the existing Encounter sprite atlas crop and 0.75 display scale.
# It reproduces the current 24x36 runtime ruler; the pavilion stays native 1:1.
actor = Image.open(actor_path).convert('RGBA').crop((8, 0, 40, 48)).resize((24, 36), Image.Resampling.NEAREST)
ground.alpha_composite(asset, (326, 266 - asset.height))
ground.alpha_composite(actor, (406, 258))
ground.save(HERE / 'pavilion_ground_contact.png')
raw_ground = Image.open(HERE.parent / 'bamboo_v34/ground.png').convert('RGBA')
raw_source = Image.open(HERE / 'stone_pavilion.png').convert('RGBA')
raw_ground.alpha_composite(raw_source, (326, 266 - raw_source.height))
raw_ground.alpha_composite(actor, (406, 258))
pair = Image.new('RGBA', (1280, 388), '#182523')
pair_draw = ImageDraw.Draw(pair)
pair_draw.text((10, 8), 'RAW PIXELLAB SOURCE: OWN SOIL PATCH', fill='#d6d6be')
pair_draw.text((650, 8), 'NATIVE BINARY ALPHA MASK: COMMON GROUND VISIBLE', fill='#d6d6be')
pair.alpha_composite(raw_ground, (0, 28))
pair.alpha_composite(ground, (640, 28))
pair.save(HERE / 'pavilion_floor_before_after.png')
sheet = Image.new('RGBA', (960, 412), '#182523')
draw = ImageDraw.Draw(sheet)
draw.text((12, 12), f'PAVILION SOURCE | native {asset.width} x {asset.height}', fill='#d6d6be')
for y in range(192):
    for x in range(256):
        sheet.putpixel((16 + x, 40 + y), (47, 61, 57, 255) if ((x // 16 + y // 16) % 2) else (58, 70, 63, 255))
sheet.alpha_composite(asset, (16, 40))
sheet.alpha_composite(actor, (128, 258))
draw.text((12, 302), 'Actor: current Encounter 24 x 36', fill='#d6d6be')
draw.text((12, 320), 'Source pixels unchanged.', fill='#d6d6be')
draw.text((12, 338), 'Right: V34 ground scale study.', fill='#d6d6be')
draw.text((12, 356), 'Not final world placement.', fill='#d6d6be')
draw.text((320, 12), 'NATIVE GROUND CONTACT | 640 x 360 | no terrain slab added', fill='#d6d6be')
sheet.alpha_composite(ground, (320, 40))
sheet.save(HERE / 'pavilion_native_contact.png')

def info(path):
    image = Image.open(path)
    data = path.read_bytes()
    return {'path': str(path.relative_to(ROOT)).replace('\\', '/'), 'dimensions': list(image.size), 'mode': image.mode,
            'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest().upper()}

alpha = asset.getchannel('A')
stats = {'asset': info(asset_path), 'visible_alpha_bbox': list(alpha.getbbox()),
         'alpha_values': sorted(set(alpha.getdata())),
         'transparent_pixels': sum(v == 0 for v in alpha.getdata()),
         'style_reference': info(HERE / args.style),
         'full_style_source': info(ROOT / 'labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png'),
         'actor_atlas': info(actor_path),
         'ground_reference': info(HERE.parent / 'bamboo_v34/ground.png'),
         'raw_source': info(HERE / 'stone_pavilion.png'),
         'contact_sheets': [info(HERE / 'pavilion_native_contact.png'), info(HERE / 'pavilion_ground_contact.png'), info(HERE / 'pavilion_floor_before_after.png')],
         'assembly': 'Pavilion 1:1 native pixels, with declared source-soil binary alpha removal when clean asset is selected. Review-only integer translation and alpha composition; no rescale, flip, tint or RGB repaint. Existing actor atlas crop shown at its current runtime 24x36 size.'}
(HERE / 'pavilion_asset_metrics.json').write_text(json.dumps(stats, indent=2) + '\n', encoding='utf-8')
print(json.dumps(stats, indent=2))
