"""Remove only the identified native soil ownership; preserve source RGB pixels."""
from pathlib import Path
from PIL import Image, ImageDraw
import hashlib
import json

HERE = Path(__file__).resolve().parent
source = Image.open(HERE / 'stone_pavilion.png').convert('RGBA')
mask = Image.new('L', source.size, 0)
draw = ImageDraw.Draw(mask)
# Hand-reviewed soil silhouette under the shelter. White means clear alpha.
draw.polygon([(65,102),(83,94),(145,94),(160,102),(165,127),(161,145),
              (135,150),(83,149),(81,139),(63,138),(61,124)], fill=255)
# Preserve native structure, bench legs, steps, moss at bases and compact contact.
draw.rectangle((0,0,223,92), fill=0)
draw.polygon([(61,91),(82,91),(82,108),(78,112),(66,111),(61,109)], fill=0)
draw.polygon([(147,90),(164,90),(164,111),(154,113),(148,109)], fill=0)
draw.polygon([(81,93),(143,93),(143,107),(139,112),(128,112),(128,109),
              (95,109),(95,112),(85,112),(81,108)], fill=0)
draw.rectangle((0,93,63,141), fill=0)
draw.rectangle((164,93,223,149), fill=0)
draw.polygon([(38,138),(80,138),(86,142),(88,149),(84,159),(37,159)], fill=0)
draw.polygon([(157,134),(180,134),(188,159),(154,159)], fill=0)

clean = source.copy()
removed = 0
for y in range(source.height):
    for x in range(source.width):
        r,g,b,a = source.getpixel((x,y))
        if mask.getpixel((x,y)) and a:
            clean.putpixel((x,y), (r,g,b,0))
            removed += 1
clean.save(HERE / 'stone_pavilion_clean.png')
mask.save(HERE / 'pavilion_floor_removal_mask.png')
changed_rgb = sum(a[:3] != b[:3] for a,b in zip(source.getdata(), clean.getdata()))
changed_outside = sum(a != b and not m for a,b,m in zip(source.getdata(), clean.getdata(), mask.getdata()))
report = {'operation': 'Manual native binary alpha removal of under-roof soil ownership; no new RGB pixels.',
          'source_sha256': hashlib.sha256((HERE/'stone_pavilion.png').read_bytes()).hexdigest().upper(),
          'mask_sha256': hashlib.sha256((HERE/'pavilion_floor_removal_mask.png').read_bytes()).hexdigest().upper(),
          'clean_sha256': hashlib.sha256((HERE/'stone_pavilion_clean.png').read_bytes()).hexdigest().upper(),
          'dimensions': list(source.size), 'removed_opaque_pixels': removed,
          'changed_rgb_pixels': changed_rgb, 'changed_pixels_outside_mask': changed_outside,
          'retained_opaque_pixels': sum(p[3] != 0 for p in clean.getdata()),
          'status': 'native_architecture_candidate_reviewed_on_V34_ground_not_live_admission'}
(HERE/'pavilion_floor_separation_report.json').write_text(json.dumps(report,indent=2)+'\n', encoding='utf-8')
print(json.dumps(report,indent=2))
