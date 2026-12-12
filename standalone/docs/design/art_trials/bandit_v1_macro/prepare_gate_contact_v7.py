"""Prepare a native-size PixelLab inpaint source for the Blackwind south gate.

The top 128 rows are an unchanged crop of the approved 688x384 painting.
The lower half is existing PixelLab forest material only as generation context.
The white mask starts 16 rows above the old painting edge and covers the
new southern extension. This source and mask are evidence, not runtime art.
"""

from pathlib import Path

from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
MASTER = HERE.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/bandit_camp_wilderness_688x384.png"
GROUND = HERE / "bandit_foothill_ground_256_v3.png"
SOURCE = HERE / "bandit_gate_contact_v7_source.png"
MASK = HERE / "bandit_gate_contact_v7_mask.png"


def main() -> None:
    master = Image.open(MASTER).convert("RGBA")
    ground = Image.open(GROUND).convert("RGBA")
    source = Image.new("RGBA", (256, 256))
    source.paste(master.crop((216, 256, 472, 384)), (0, 0))
    source.paste(ground.crop((0, 0, 256, 128)), (0, 128))
    mask = Image.new("RGB", (256, 256), (0, 0, 0))
    ImageDraw.Draw(mask).rectangle((0, 112, 255, 255), fill=(255, 255, 255))
    source.save(SOURCE)
    mask.save(MASK)
    print(f"source={SOURCE} mask={MASK} world origin=(896,640), old edge y=128")


if __name__ == "__main__":
    main()
