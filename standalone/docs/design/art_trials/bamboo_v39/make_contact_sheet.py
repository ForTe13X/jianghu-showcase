from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parents[4]
TRIAL = Path(__file__).resolve().parent
ASSETS = ROOT / "labs/skeleton_lab/assets"
ACTOR = ASSETS / "qinghe_town_v3/actor_chen_yu.png"
PLAYER_RECT = (8, 0, 40, 48)

sources = [
    ("Accepted bare culms", ASSETS / "encounter_tiles/biome_props/bamboo_culms_bare_160.png"),
    ("Accepted boundary", ASSETS / "encounter_tiles/biome_props/bamboo_boundary_bare_160.png"),
    ("V38 back-layer", ASSETS / "encounter_tiles/biome_props/bamboo_culms_nw_v38.png"),
    ("V39 raw understory", TRIAL / "raw_generation.png"),
    ("V39 bare-culm palette", TRIAL / "v39_palette_matched.png"),
    ("V39 V38 palette", TRIAL / "v39_v38_palette_matched.png"),
]

actor_sheet = Image.open(ACTOR).convert("RGBA")
player = actor_sheet.crop(PLAYER_RECT).resize((24, 36), Image.Resampling.NEAREST)
font = ImageFont.load_default()
cards = []
for title, path in sources:
    art = Image.open(path).convert("RGBA")
    card = Image.new("RGBA", (256, 246), (44, 58, 49, 255))
    draw = ImageDraw.Draw(card)
    draw.text((6, 5), title, font=font, fill=(242, 227, 191, 255))
    card.alpha_composite(art, (8, 28))
    card.alpha_composite(player, (220, 198))
    draw.line((8, 224, 248, 224), fill=(126, 139, 107, 255))
    draw.text((8, 228), f"source {art.width}x{art.height} / player 24x36", font=font,
              fill=(220, 222, 204, 255))
    cards.append(card)

sheet = Image.new("RGBA", (256 * len(cards), 246), (32, 40, 34, 255))
for index, card in enumerate(cards):
    sheet.alpha_composite(card, (256 * index, 0))
sheet.convert("RGB").save(TRIAL / "bamboo_understory_contact.png")
sheet.resize((sheet.width * 2, sheet.height * 2), Image.Resampling.NEAREST).save(
    TRIAL / "bamboo_understory_contact_2x.png"
)
