from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parents[4]
TRIAL = Path(__file__).resolve().parent
ASSETS = ROOT / "labs/skeleton_lab/assets"
ACTOR = ASSETS / "qinghe_town_v3/actor_chen_yu.png"
PLAYER_RECT = (8, 0, 40, 48)  # Encounter's 32x48 crop, displayed at 24x36.

sources = [
    ("Accepted leafless culms", ASSETS / "encounter_tiles/biome_props/bamboo_culms_bare_160.png"),
    ("Accepted bamboo boundary", ASSETS / "encounter_tiles/biome_props/bamboo_boundary_bare_160.png"),
    ("V38 culm candidate", TRIAL / "bamboo_nw_culms_v38_palette_matched.png"),
]

actor_sheet = Image.open(ACTOR).convert("RGBA")
player = actor_sheet.crop(PLAYER_RECT).resize((24, 36), Image.Resampling.NEAREST)
font = ImageFont.load_default()
cards = []
for title, path in sources:
    art = Image.open(path).convert("RGBA")
    card = Image.new("RGBA", (224, 238), (50, 65, 54, 255))
    draw = ImageDraw.Draw(card)
    draw.text((6, 5), title, font=font, fill=(242, 227, 191, 255))
    card.alpha_composite(art, (8, 32))
    # Same 24x36 in-game player view shown beside each source at native scale.
    card.alpha_composite(player, (184, 194))
    draw.line((8, 224, 216, 224), fill=(126, 139, 107, 255))
    draw.text((8, 226), f"source {art.width}x{art.height} / player 24x36", font=font,
              fill=(220, 222, 204, 255))
    cards.append(card)

sheet = Image.new("RGBA", (224 * len(cards), 238), (32, 40, 34, 255))
for index, card in enumerate(cards):
    sheet.alpha_composite(card, (224 * index, 0))
sheet.convert("RGB").save(TRIAL / "bamboo_nw_culms_contact.png")
sheet.resize((sheet.width * 2, sheet.height * 2), Image.Resampling.NEAREST).save(
    TRIAL / "bamboo_nw_culms_contact_2x.png"
)
