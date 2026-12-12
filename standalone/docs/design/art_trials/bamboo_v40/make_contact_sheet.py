from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parents[4]
TRIAL = Path(__file__).resolve().parent
ASSETS = ROOT / "labs/skeleton_lab/assets"
ACTOR = ASSETS / "qinghe_town_v3/actor_chen_yu.png"
PLAYER_RECT = (8, 0, 40, 48)
sources = [
    ("Current low understory", ASSETS / "bamboo_pass_v1/understory_low_19.png"),
    ("V40 raw", TRIAL / "raw_generation.png"),
    ("V40 V38 palette", TRIAL / "v40_v38_palette_matched.png"),
]

actor_sheet = Image.open(ACTOR).convert("RGBA")
player = actor_sheet.crop(PLAYER_RECT).resize((24, 36), Image.Resampling.NEAREST)
font = ImageFont.load_default()
cards = []
for title, path in sources:
    art = Image.open(path).convert("RGBA")
    card = Image.new("RGBA", (160, 132), (44, 58, 49, 255))
    draw = ImageDraw.Draw(card)
    draw.text((4, 4), title, font=font, fill=(242, 227, 191, 255))
    card.alpha_composite(art, (8, 25))
    card.alpha_composite(player, (124, 53))
    draw.line((5, 94, 155, 94), fill=(126, 139, 107, 255))
    draw.text((5, 99), f"source {art.width}x{art.height} / Chen Yu 24x36", font=font,
              fill=(220, 222, 204, 255))
    cards.append(card)

sheet = Image.new("RGBA", (160 * len(cards), 132), (32, 40, 34, 255))
for index, card in enumerate(cards):
    sheet.alpha_composite(card, (160 * index, 0))
sheet.convert("RGB").save(TRIAL / "bamboo_low_understory_contact.png")
sheet.resize((sheet.width * 2, sheet.height * 2), Image.Resampling.NEAREST).save(
    TRIAL / "bamboo_low_understory_contact_2x.png"
)
