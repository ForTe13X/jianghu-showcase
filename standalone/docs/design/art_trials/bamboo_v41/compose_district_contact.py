from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
base=Image.open('docs/design/art_trials/bamboo_v41/ground_route_water_study_01.png').convert('RGBA')
district=Image.open('labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png').convert('RGBA')
base.alpha_composite(district,(290,64))
# Show the existing actor at the V2 24x36 display contract, standing on the authored path.
sheet=Image.open('labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png').convert('RGBA')
actor=sheet.crop((0,0,48,48)).resize((24,36),Image.Resampling.NEAREST)
base.alpha_composite(actor,(123,160))
# Mark the two measured contact edges without turning this review into runtime art.
d=ImageDraw.Draw(base)
for x in [290]: d.line((x,0,x,359),fill=(221,185,106,190),width=1)
for y in [64]: d.line((0,y,639,y),fill=(221,185,106,190),width=1)
d.rectangle((123,160,146,195),outline=(242,223,151,255),width=1)
out=Path('docs/design/art_trials/bamboo_v41/district_ground_route_contact_01.png')
base.resize((1280,720),Image.Resampling.NEAREST).convert('RGB').save(out)
print(out,Image.open(out).size)
