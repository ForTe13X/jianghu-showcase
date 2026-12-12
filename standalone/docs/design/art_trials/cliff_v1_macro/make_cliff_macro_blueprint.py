from __future__ import annotations

import base64
from pathlib import Path

import cairosvg


ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
MASTER = ROOT / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"
image_data = base64.b64encode(MASTER.read_bytes()).decode("ascii")

actions = [
    (1128, 644, "talk", "traveler"),
    (1142, 574, "explore", "niche"),
    (1300, 564, "forage", "proposed ledge"),
    (1222, 528, "engage", "arhat"),
    (1510, 250, "trail_clue", "inscription"),
    (1280, 920, "wild_forage", "crevice"),
    (470, 870, "wild_engage", "stair guard"),
]

marker_svg = []
for x, y, action, label in actions:
    side = -1 if x > 1300 else 1
    dx = side * 27
    anchor = "end" if side < 0 else "start"
    marker_svg.append(
        f'<circle cx="{x}" cy="{y}" r="17" fill="#f5c968" stroke="#1d2022" stroke-width="5"/>'
        f'<text x="{x+dx}" y="{y-18}" text-anchor="{anchor}" class="marker">{action}</text>'
        f'<text x="{x+dx}" y="{y+11}" text-anchor="{anchor}" class="small">{label}</text>'
    )

svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="900" viewBox="0 0 2048 1152">
<defs>
  <pattern id="void" width="34" height="34" patternUnits="userSpaceOnUse" patternTransform="rotate(25)">
    <rect width="34" height="34" fill="#152834"/><path d="M0 0 V34" stroke="#284456" stroke-width="5" opacity=".5"/>
  </pattern>
  <style>
    text {{ font-family: 'Segoe UI', sans-serif; fill: #f6f0d8; stroke: none; }}
    .title {{ font-size: 43px; font-weight: 800; }}
    .subtitle {{ font-size: 25px; }}
    .zone {{ font-size: 28px; font-weight: 700; }}
    .marker {{ font-size: 22px; font-weight: 750; }}
    .small {{ font-size: 18px; }}
  </style>
</defs>
<rect width="2048" height="1152" fill="url(#void)"/>
<path d="M960 1090 Q830 965 530 940 Q390 905 330 850 L370 770 Q500 710 735 748 Q870 765 1015 740 L1205 735 Q1410 790 1520 935 L1540 1152 H960 Z" fill="#596774" stroke="#84929a" stroke-width="7" opacity=".83"/>
<path d="M994 1125 Q1010 905 1070 820 Q1080 725 1102 687" fill="none" stroke="#dbb878" stroke-width="100" stroke-linecap="round" opacity=".22"/>
<path d="M1115 690 Q1150 590 1220 530 Q1330 445 1420 375 Q1495 318 1510 250 L1620 175 Q1710 280 1650 410 L1490 535 Q1350 600 1210 635 Z" fill="#66839a" stroke="#9bb5c4" stroke-width="8" opacity=".55"/>
<path d="M930 0 H1200 Q1310 132 1230 300 L1120 390 H680 V0 Z" fill="url(#void)" opacity=".84"/>
<image href="data:image/png;base64,{image_data}" x="680" y="384" width="688" height="384" image-rendering="pixelated"/>
<rect x="680" y="384" width="688" height="384" fill="none" stroke="#e0d094" stroke-width="7" stroke-dasharray="18 12"/>
<g opacity=".48" fill="#ca5448" stroke="#ff9580" stroke-width="5">
  <rect x="680" y="384" width="270" height="384"/>
  <rect x="950" y="384" width="106" height="138"/>
  <rect x="958" y="530" width="42" height="84"/>
  <rect x="1170" y="580" width="198" height="64"/>
  <rect x="1228" y="644" width="140" height="124"/>
</g>
<g fill="none" stroke-linecap="round" stroke-linejoin="round">
  <path d="M1102 687 C1085 750 1073 797 1070 820 C1050 950 1040 1080 1040 1152" stroke="#151f22" stroke-width="74"/>
  <path d="M1102 687 C1085 750 1073 797 1070 820 C1050 950 1040 1080 1040 1152" stroke="#e6bd76" stroke-width="26"/>
  <path d="M1070 820 C840 846 620 850 470 870" stroke="#151f22" stroke-width="62"/>
  <path d="M1070 820 C840 846 620 850 470 870" stroke="#e6bd76" stroke-width="22"/>
  <path d="M1070 820 C1160 836 1235 865 1280 920" stroke="#151f22" stroke-width="56"/>
  <path d="M1070 820 C1160 836 1235 865 1280 920" stroke="#e6bd76" stroke-width="20"/>
  <path d="M1102 687 C1112 634 1140 594 1170 555 C1220 522 1270 538 1300 564 C1340 566 1380 558 1400 535 C1460 458 1495 329 1510 250" stroke="#19232a" stroke-width="64"/>
  <path d="M1102 687 C1112 634 1140 594 1170 555 C1220 522 1270 538 1300 564 C1340 566 1380 558 1400 535 C1460 458 1495 329 1510 250" stroke="#85d9db" stroke-width="20"/>
</g>
<path d="M1170 384 H1368 V512 L1315 505 L1270 485 L1220 470 L1170 455 Z" fill="#d45165" opacity=".36" stroke="#ff9cad" stroke-width="5"/>
<circle cx="1276" cy="474" r="12" fill="#e65255" stroke="#14222c" stroke-width="5"/>
<text x="1300" y="466" class="small">old forage on roof</text>
<rect x="1060" y="597" width="120" height="130" rx="22" fill="none" stroke="#85d9db" stroke-width="8" stroke-dasharray="16 8"/>
<circle cx="1102" cy="687" r="22" fill="#f2f7e1" stroke="#152834" stroke-width="7"/>
<text x="1095" y="757" class="small">spawn / lower stair</text>
{''.join(marker_svg)}
<text x="60" y="68" class="title">STONE BUDDHA CLIFF / MACRO V1</text>
<text x="60" y="108" class="subtitle">World 2048×1152 · approved master 688×384 at (680,384) · layout proposal only</text>
<text x="75" y="342" class="zone">SOLID RAVINE</text>
<text x="1385" y="118" class="zone">UPPER LEDGE</text>
<text x="170" y="1050" class="zone">LOWER SHELF</text>
<text x="1438" y="1080" class="zone">CREVICE SHELF</text>
<rect x="48" y="965" width="895" height="145" rx="15" fill="#14222c" opacity=".9"/>
<text x="70" y="1005" class="small">Gold: lower walk route   ·   cyan: upper ascent   ·   red: existing blockers</text>
<text x="70" y="1040" class="small">Height contract: only the painted stairs connect lower shelf and upper terrace.</text>
<text x="70" y="1076" class="small">Gate: verify blocker shape, actor scale, all action approaches and no void walking.</text>
</svg>'''

(HERE / "CLIFF_APPROACH_MACRO_BLUEPRINT_V1.svg").write_text(svg, encoding="utf-8")
cairosvg.svg2png(bytestring=svg.encode("utf-8"), write_to=str(HERE / "CLIFF_APPROACH_MACRO_BLUEPRINT_V1.png"))
