"""World-space planning overlay for the next Cliff macro composition pass."""

from __future__ import annotations

import base64
from pathlib import Path

import cairosvg


ROOT = Path(__file__).resolve().parent
PROJECT = ROOT.parents[3]
MASTER = PROJECT / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"


def image(path: Path, x: int, y: int, w: int, h: int) -> str:
    encoded = base64.b64encode(path.read_bytes()).decode("ascii")
    return (f'<image href="data:image/png;base64,{encoded}" x="{x}" y="{y}" '
            f'width="{w}" height="{h}" image-rendering="pixelated"/>')


svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="900" viewBox="0 0 2048 1152">
<defs><style>
text {{ font-family: "Segoe UI", sans-serif; fill: #f6f0d8; }}
.title {{ font-size: 40px; font-weight: 800; }}
.label {{ font-size: 24px; font-weight: 700; fill: #f6f0d8; stroke: none; }}
.small {{ font-size: 20px; fill: #dce8e7; stroke: none; }}
</style></defs>
<rect width="2048" height="1152" fill="#172b37"/>
<path d="M300 792 Q500 734 810 780 L1010 790 Q1260 742 1410 818 L1540 950 L1550 1152 H970 L930 1020 Q700 983 400 953 L300 900 Z" fill="#435767" opacity=".72"/>
<path d="M1360 554 Q1470 350 1510 192 L1590 165 Q1700 275 1650 425 L1500 550 Z" fill="#3a6172" opacity=".75"/>
{image(ROOT / 'cliff_north_strip_v14.png', 456, 192, 912, 192)}
{image(ROOT / 'cliff_west_outpaint_v4.png', 456, 384, 512, 384)}
{image(MASTER, 680, 384, 688, 384)}
{image(ROOT / 'cliff_south_outpaint_v7.png', 856, 576, 512, 384)}
<path d="M332 768 C500 745 610 780 760 780 S1040 786 1190 745" fill="none" stroke="#ffcc72" stroke-width="12" stroke-dasharray="28 16"/>
<text x="320" y="720" class="label">1  WEST SHELF / BACK-EDGE SYSTEM</text>
<text x="312" y="748" class="small">author one ledge/canyon boundary; align collision to visible rim</text>
<path d="M958 945 Q1035 1000 1035 1152 L1525 1152" fill="none" stroke="#73d2a7" stroke-width="8" stroke-dasharray="21 13"/>
<text x="1190" y="1060" class="label">2  SOUTH LANDING</text>
<text x="1190" y="1090" class="small">scree + sparse moss; connect south road</text>
<path d="M1410 539 Q1490 370 1510 250" fill="none" stroke="#8edbdc" stroke-width="9" stroke-dasharray="23 13"/>
<text x="1530" y="605" class="label">3  UPPER LEDGE</text>
<text x="1530" y="635" class="small">resolve cap and vertical face</text>
<path d="M330 820 Q370 802 402 833 Q423 870 393 918 Q354 927 332 890 Z" fill="#397f68" opacity=".34" stroke="#71cc9f" stroke-width="6"/>
<text x="317" y="1005" class="label">4  WIND-PINE / MOSS EDGE</text>
<text x="317" y="1035" class="small">sparse rooted pines beyond guard approach; keep actor corridor open</text>
<path d="M1050 820 C1000 850 995 900 1015 960 C1020 1040 1040 1090 1040 1152 M1020 850 C880 846 720 855 470 870 M1040 850 C1140 865 1220 890 1280 920" fill="none" stroke="#152a36" stroke-width="58" stroke-linecap="round"/>
<path d="M1050 820 C1000 850 995 900 1015 960 C1020 1040 1040 1090 1040 1152 M1020 850 C880 846 720 855 470 870 M1040 850 C1140 865 1220 890 1280 920" fill="none" stroke="#dfc285" stroke-width="12" stroke-linecap="round"/>
<rect x="38" y="20" width="1972" height="100" rx="14" fill="#0b1a25" opacity=".96"/>
<text x="60" y="70" class="title">STONE BUDDHA CLIFF / LAND-USE BLUEPRINT V18</text>
<text x="60" y="104" class="small">2048×1152 world space · V14 reviewed candidate components · planning only, never runtime art</text>
</svg>'''

(ROOT / "CLIFF_LANDUSE_BLUEPRINT_V18.svg").write_text(svg, encoding="utf-8")
cairosvg.svg2png(bytestring=svg.encode(), write_to=str(ROOT / "CLIFF_LANDUSE_BLUEPRINT_V18.png"))
print(ROOT / "CLIFF_LANDUSE_BLUEPRINT_V18.png")
