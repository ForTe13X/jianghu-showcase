"""Create geometry guidance for one PixelLab ground-only macro candidate."""

from pathlib import Path

from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
source = Image.open(
    ROOT.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"
)
source.crop((250, 242, 688, 384)).save(ROOT / "cliff_lower_shelf_style_v34.png")

guide = Image.new("RGB", (688, 384), "#435560")
draw = ImageDraw.Draw(guide)
draw.polygon(
    [(310, 138), (472, 110), (687, 170), (687, 383), (302, 383), (285, 264)],
    fill="#3c515c",
)
draw.polygon(
    [(375, 200), (585, 174), (687, 225), (687, 383), (410, 383), (305, 292)],
    fill="#344b57",
)
draw.line([(0, 93), (90, 83), (182, 72), (258, 64), (310, 88)],
          fill="#6c818a", width=112, joint="curve")
draw.line([(310, 88), (279, 154), (250, 236), (228, 383)],
          fill="#6c818a", width=104, joint="curve")
draw.line([(310, 88), (395, 90), (468, 126)],
          fill="#6c818a", width=86, joint="curve")
draw.ellipse((340, 185, 422, 235), fill="#47606b")
draw.ellipse((494, 139, 571, 198), fill="#47606b")
guide.save(ROOT / "CLIFF_LOWER_SHELF_LAYOUT_GUIDE_V34.png")
