"""Planning-only bridge/height revision after the PixelLab V7 stair-foot trial."""

from __future__ import annotations

import base64
from pathlib import Path

import cairosvg

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
master = ROOT / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"


def image(path: Path, x: int, y: int, width: int, height: int) -> str:
    data = base64.b64encode(path.read_bytes()).decode("ascii")
    return (f'<image href="data:image/png;base64,{data}" x="{x}" y="{y}" '
            f'width="{width}" height="{height}" image-rendering="pixelated"/>')


svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="900" viewBox="0 0 2048 1152">
<defs><style>
text {{ font-family: "Segoe UI", sans-serif; fill: #f6f0d8; stroke: none; }}
.title {{ font-size: 41px; font-weight: 800; }}
.subtitle {{ font-size: 23px; }}
.zone {{ font-size: 26px; font-weight: 700; }}
.small {{ font-size: 20px; }}
</style></defs>
<rect width="2048" height="1152" fill="#142632"/>
<path d="M300 885 L335 790 Q515 745 770 810 L865 865 L820 940 L700 967 L420 950 Z" fill="#435766" stroke="#8ba0aa" stroke-width="6" opacity=".77"/>
<path d="M1010 783 L1190 752 Q1370 790 1510 925 L1530 1152 H970 L960 1010 L985 920 Z" fill="#465b68" stroke="#8ba0aa" stroke-width="6" opacity=".77"/>
<path d="M1115 690 Q1150 590 1220 530 Q1330 445 1420 375 Q1495 318 1510 250 L1620 175 Q1710 280 1650 410 L1490 535 Q1350 600 1210 635 Z" fill="#476878" stroke="#8eb2c0" stroke-width="7" opacity=".7"/>
{image(HERE / 'cliff_west_outpaint_v4.png', 456, 384, 512, 384)}
{image(master, 680, 384, 688, 384)}
{image(HERE / 'cliff_south_outpaint_v7.png', 856, 576, 512, 384)}
<path d="M856 768 L1005 768 Q965 810 932 858 L895 890 L856 892 Z" fill="#a94450" opacity=".42" stroke="#ff7680" stroke-width="5"/>
<path d="M855 945 L934 945 L910 960 H855 Z" fill="#a94450" opacity=".42" stroke="#ff7680" stroke-width="4"/>
<path d="M1102 687 C1090 760 1070 810 1070 820 C1050 880 1010 911 985 925 C992 1005 1030 1080 1040 1152" fill="none" stroke="#111f29" stroke-width="65" stroke-linecap="round"/>
<path d="M1102 687 C1090 760 1070 810 1070 820 C1050 880 1010 911 985 925 C992 1005 1030 1080 1040 1152" fill="none" stroke="#e5bd79" stroke-width="22" stroke-linecap="round"/>
<path d="M985 925 C910 915 845 916 825 914 C665 895 540 868 470 870" fill="none" stroke="#111f29" stroke-width="65" stroke-linecap="round"/>
<path d="M985 925 C910 915 845 916 825 914 C665 895 540 868 470 870" fill="none" stroke="#e5bd79" stroke-width="22" stroke-linecap="round"/>
<path d="M1070 820 C1160 836 1235 865 1280 920" fill="none" stroke="#111f29" stroke-width="55" stroke-linecap="round"/>
<path d="M1070 820 C1160 836 1235 865 1280 920" fill="none" stroke="#e5bd79" stroke-width="20" stroke-linecap="round"/>
<path d="M1102 687 C1112 634 1140 594 1170 555 C1220 522 1270 538 1300 564 C1340 566 1380 558 1400 535 C1460 458 1495 329 1510 250" fill="none" stroke="#13222b" stroke-width="64" stroke-linecap="round"/>
<path d="M1102 687 C1112 634 1140 594 1170 555 C1220 522 1270 538 1300 564 C1340 566 1380 558 1400 535 C1460 458 1495 329 1510 250" fill="none" stroke="#86d7d5" stroke-width="19" stroke-linecap="round"/>
<path d="M825 914 L985 925" stroke="#f4d992" stroke-width="75" opacity=".27"/>
<circle cx="825" cy="914" r="14" fill="#f8d176"/><circle cx="985" cy="925" r="14" fill="#f8d176"/>
<text x="815" y="1000" class="small">BRIDGE CONTRACT · PixelLab art and collision pending</text>
<text x="610" y="818" class="small">WEST SHELF</text>
<text x="1080" y="1010" class="small">SOUTH LANDING</text>
<text x="1500" y="600" class="small">UPPER LEDGE</text>
<text x="635" y="706" class="small">SOLID RAVINE</text>
<circle cx="470" cy="870" r="18" fill="#f5c968"/><text x="490" y="858" class="small">wild_engage</text>
<circle cx="1280" cy="920" r="18" fill="#f5c968"/><text x="1305" y="906" class="small">wild_forage</text>
<circle cx="1510" cy="250" r="18" fill="#f5c968"/><text x="1535" y="235" class="small">trail_clue</text>
<circle cx="1102" cy="687" r="20" fill="#f6f8e6"/><text x="1129" y="701" class="small">spawn / painted stairs</text>
<text x="60" y="68" class="title">STONE BUDDHA CLIFF / HEIGHT CONTRACT V2</text>
<text x="60" y="108" class="subtitle">2048×1152 · approved master + bounded PixelLab trials · planning only</text>
<rect x="48" y="1060" width="1250" height="70" rx="10" fill="#0d1d29" opacity=".94"/>
<text x="70" y="1102" class="small">Gold route · cyan ascent · red no-go ravine · west bridge must carry the crossing before V7 art can mount</text>
</svg>'''

(HERE / "CLIFF_HEIGHT_CONTRACT_BLUEPRINT_V2.svg").write_text(svg, encoding="utf-8")
cairosvg.svg2png(bytestring=svg.encode(), write_to=str(HERE / "CLIFF_HEIGHT_CONTRACT_BLUEPRINT_V2.png"))
