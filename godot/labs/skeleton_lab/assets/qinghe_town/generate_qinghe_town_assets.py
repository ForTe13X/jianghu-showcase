"""Deterministic QINGHE-TOWN-ART-P0-1B asset salvage generator.

Run from this directory or the repository root:
  python godot/labs/skeleton_lab/assets/qinghe_town/generate_qinghe_town_assets.py

Requires Pillow.  All art is authored as integer-aligned rectangles; no drawing
operation uses antialiasing.  Outputs are deliberately limited to this folder.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
PALETTE = {
    "outline": "#1c2228", "ink": "#40352c", "indigo": "#263b59",
    "indigo_light": "#496887", "jade": "#4f8878", "jade_light": "#8db49b",
    "clay": "#a95242", "clay_light": "#d78059", "sand": "#c6a66d",
    "sand_light": "#ead4a1", "wood": "#77523a", "wood_light": "#ad7950",
    "gold": "#e5b856", "cream": "#f2d8a0", "skin": "#d79a70",
    "skin_light": "#f0bf8a", "grey": "#77818a", "white": "#d7dfd2",
}
CELL_W, CELL_H = 32, 48


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def px(draw: ImageDraw.ImageDraw, box, colour: str) -> None:
    draw.rectangle(box, fill=PALETTE.get(colour, colour))


def sprite(draw: ImageDraw.ImageDraw, ox: int, oy: int, direction: int, frame: int, role: str) -> None:
    """Author a compact, equal-cell actor. direction: 0 down, 1 left, 2 right, 3 up."""
    # Every figure stands on y+43; walk alternates a one-pixel foot offset.
    step = -1 if frame == 1 else (1 if frame == 2 else 0)
    cx = ox + 16
    robe = {"chen_yu": "indigo", "a_he": "clay", "lu_qing": "indigo_light", "lin_wan": "jade", "rival": "clay_light"}[role]
    trim = {"chen_yu": "jade", "a_he": "cream", "lu_qing": "gold", "lin_wan": "white", "rival": "sand_light"}[role]
    hair = "outline"
    # feet, robe, belt: the silhouette is intentionally broad enough for 640x360.
    px(draw, (cx - 7, oy + 39 + step, cx - 2, oy + 43 + step), "outline")
    px(draw, (cx + 2, oy + 39 - step, cx + 7, oy + 43 - step), "outline")
    px(draw, (cx - 8, oy + 24, cx + 8, oy + 40), "outline")
    px(draw, (cx - 7, oy + 25, cx + 7, oy + 39), robe)
    px(draw, (cx - 7, oy + 31, cx + 7, oy + 33), "wood")
    px(draw, (cx - 2, oy + 31, cx + 1, oy + 33), trim)
    # Stepped sleeves, lapel, hem and a tiny value-highlight break the block
    # silhouette into readable cloth rather than a generic coloured rectangle.
    px(draw, (cx - 10, oy + 27, cx - 7, oy + 35), "outline")
    px(draw, (cx + 7, oy + 27, cx + 10, oy + 35), "outline")
    px(draw, (cx - 9, oy + 28, cx - 7, oy + 33), robe)
    px(draw, (cx + 7, oy + 28, cx + 9, oy + 33), robe)
    px(draw, (cx - 9, oy + 34, cx - 7, oy + 36), "skin")
    px(draw, (cx + 7, oy + 34, cx + 9, oy + 36), "skin")
    px(draw, (cx - 5, oy + 26, cx - 3, oy + 30), trim)
    px(draw, (cx + 3, oy + 34, cx + 5, oy + 38), "indigo_light" if robe == "indigo" else "sand_light")
    px(draw, (cx - 6, oy + 38, cx - 3, oy + 40), "ink")
    px(draw, (cx + 3, oy + 38, cx + 6, oy + 40), "ink")
    # face and hair vary by direction but remain within the strict cell.
    if direction == 3:
        px(draw, (cx - 6, oy + 13, cx + 6, oy + 25), hair)
        px(draw, (cx - 4, oy + 18, cx + 4, oy + 25), "skin")
    elif direction == 1:
        px(draw, (cx - 7, oy + 14, cx + 4, oy + 25), hair)
        px(draw, (cx - 6, oy + 18, cx + 3, oy + 24), "skin")
    elif direction == 2:
        px(draw, (cx - 4, oy + 14, cx + 7, oy + 25), hair)
        px(draw, (cx - 3, oy + 18, cx + 6, oy + 24), "skin")
    else:
        px(draw, (cx - 6, oy + 13, cx + 6, oy + 25), hair)
        px(draw, (cx - 4, oy + 17, cx + 4, oy + 24), "skin_light")
        px(draw, (cx - 3, oy + 18, cx - 2, oy + 19), "outline")
        px(draw, (cx + 2, oy + 18, cx + 3, oy + 19), "outline")
    px(draw, (cx - 4, oy + 10, cx + 4, oy + 14), hair)
    px(draw, (cx - 2, oy + 8, cx + 2, oy + 10), "jade" if role == "chen_yu" else trim)
    # Directional trailing cloth is an unambiguous walk-facing cue at native scale.
    if direction == 1:
        px(draw, (cx + 7, oy + 25, cx + 12, oy + 29), trim)
        px(draw, (cx + 10, oy + 29, cx + 13, oy + 32), trim)
    elif direction == 2:
        px(draw, (cx - 12, oy + 25, cx - 7, oy + 29), trim)
        px(draw, (cx - 13, oy + 29, cx - 10, oy + 32), trim)
    elif direction == 3:
        px(draw, (cx + 5, oy + 24, cx + 8, oy + 34), trim)
    else:
        px(draw, (cx - 7, oy + 25, cx - 5, oy + 31), trim)
    # role identity and working pose in column 4.
    if role == "chen_yu":
        px(draw, (cx + 7, oy + 26, cx + 9, oy + 39), "wood")
        if frame == 3: px(draw, (cx + 8, oy + 22, cx + 14, oy + 24), "grey")
    elif role == "a_he":
        px(draw, (cx - 11, oy + 28, cx - 8, oy + 34), "cream")
        if frame == 3:
            px(draw, (cx + 7, oy + 25, cx + 12, oy + 29), "wood")
            px(draw, (cx + 8, oy + 23, cx + 11, oy + 25), "grey")
    elif role == "lu_qing":
        px(draw, (cx + 7, oy + 25, cx + 9, oy + 37), "wood")
        px(draw, (cx + 9, oy + 25, cx + 10, oy + 32), "grey")
        if frame == 3: px(draw, (cx - 13, oy + 23, cx - 8, oy + 31), "sand_light")
    elif role == "lin_wan":
        px(draw, (cx - 10, oy + 29, cx - 7, oy + 33), "wood_light")
        if frame == 3:
            px(draw, (cx + 8, oy + 26, cx + 13, oy + 30), "sand_light")
            px(draw, (cx + 10, oy + 24, cx + 11, oy + 26), "grey")
    else:
        # Anonymous open-yard rival: training sash and practice blade, no Lore identity.
        px(draw, (cx - 11, oy + 28, cx - 8, oy + 35), "sand_light")
        px(draw, (cx + 7, oy + 25, cx + 9, oy + 38), "wood")
        if frame == 3:
            px(draw, (cx + 8, oy + 21, cx + 14, oy + 23), "grey")


def make_sheet(role: str) -> Path:
    image = Image.new("RGBA", (CELL_W * 4, CELL_H * 4), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    for row in range(4):
        for col in range(4): sprite(draw, col * CELL_W, row * CELL_H, row, col, role)
    target = ROOT / f"{role}_sheet.png"
    image.save(target)
    return target


def make_props() -> Path:
    cw, ch = 32, 32
    image = Image.new("RGBA", (cw * 5, ch * 4), (0, 0, 0, 0))
    d = ImageDraw.Draw(image)
    def r(c, row, box, colour):
        x, y = c * cw, row * ch; px(d, (x + box[0], y + box[1], x + box[2], y + box[3]), colour)
    # Row 0: tea table, kettle, token tray, market stall, baskets/grain.
    r(0,0,(4,17,27,20),'wood'); r(0,0,(7,21,9,28),'wood'); r(0,0,(22,21,24,28),'wood'); r(0,0,(10,13,15,17),'grey'); r(0,0,(16,14,19,17),'cream')
    r(1,0,(10,12,20,22),'grey'); r(1,0,(12,9,18,12),'grey'); r(1,0,(19,14,23,16),'grey'); r(1,0,(12,21,18,24),'wood')
    r(2,0,(7,15,24,22),'wood'); r(2,0,(9,16,12,19),'gold'); r(2,0,(15,16,18,19),'gold'); r(2,0,(21,16,22,19),'gold')
    r(3,0,(3,9,28,12),'clay'); r(3,0,(5,13,26,25),'wood'); r(3,0,(6,15,25,23),'sand'); r(3,0,(6,25,8,29),'wood'); r(3,0,(23,25,25,29),'wood')
    r(4,0,(5,18,13,26),'wood'); r(4,0,(15,16,25,26),'sand'); r(4,0,(17,14,23,17),'sand_light'); r(4,0,(6,16,12,18),'wood_light')
    # Row 1: office gate, blank notice wall, gate/wall, cart, lantern.
    r(0,1,(3,9,28,28),'outline'); r(0,1,(5,11,26,27),'clay'); r(0,1,(10,15,21,27),'ink'); r(0,1,(4,7,27,10),'indigo')
    r(1,1,(4,6,27,27),'sand'); r(1,1,(6,8,25,25),'cream'); r(1,1,(7,9,24,10),'wood'); r(1,1,(7,9,8,24),'wood')
    r(2,1,(2,6,29,12),'grey'); r(2,1,(4,13,27,26),'sand'); r(2,1,(6,16,25,19),'wood'); r(2,1,(13,12,18,28),'ink')
    r(3,1,(4,16,27,21),'wood'); r(3,1,(8,12,23,16),'wood_light'); r(3,1,(7,21,10,28),'wood'); r(3,1,(21,21,24,28),'wood'); r(3,1,(5,24,12,30),'outline'); r(3,1,(20,24,27,30),'outline')
    r(4,1,(15,5,17,29),'wood'); r(4,1,(11,9,21,17),'gold'); r(4,1,(13,11,19,18),'clay'); r(4,1,(14,18,18,20),'wood')
    # Row 2: training post, dust, glow, spark, cloth roll.
    r(0,2,(14,6,18,28),'wood'); r(0,2,(9,8,23,11),'wood_light'); r(0,2,(12,16,21,18),'wood_light')
    r(1,2,(6,23,25,26),'sand'); r(1,2,(10,20,20,23),'sand_light'); r(1,2,(14,18,18,20),'sand')
    r(2,2,(11,10,20,25),'gold'); r(2,2,(8,14,23,21),'gold'); r(2,2,(13,13,18,22),'cream')
    r(3,2,(14,7,17,25),'gold'); r(3,2,(8,15,23,18),'gold'); r(3,2,(11,11,20,22),'cream')
    r(4,2,(5,11,26,23),'jade'); r(4,2,(7,9,24,11),'wood'); r(4,2,(8,23,23,26),'wood')
    # Row 3: crates, sacks, closing cloth, simple road marker (no glyph), empty transparent cell.
    r(0,3,(6,12,25,27),'wood'); r(0,3,(8,14,23,16),'wood_light'); r(0,3,(14,12,16,27),'ink')
    r(1,3,(6,15,25,27),'sand'); r(1,3,(9,12,18,15),'sand_light'); r(1,3,(18,17,22,20),'sand_light')
    r(2,3,(5,10,27,22),'cream'); r(2,3,(5,9,27,11),'wood'); r(2,3,(7,22,9,28),'wood'); r(2,3,(23,22,25,28),'wood')
    r(3,3,(14,5,17,28),'wood'); r(3,3,(17,9,26,16),'sand'); r(3,3,(19,11,24,13),'sand_light')
    target = ROOT / "qinghe_props_vfx_atlas.png"
    image.save(target)
    return target


def normalize_background() -> Path:
    source = Image.open(ROOT / "qinghe_town_background_source.png").convert("RGB")
    # Center crop 1672x941 to 1600x900, then exact 0.4 nearest-neighbor scale.
    crop = source.crop((36, 20, 1636, 920))
    out = crop.resize((640, 360), Image.Resampling.NEAREST)
    target = ROOT / "qinghe_town_background_640x360.png"
    out.save(target)
    return target


def paste_actor(bg: Image.Image, sheet: Path, col: int, row: int, x: int, y: int) -> None:
    src = Image.open(sheet).convert("RGBA").crop((col * CELL_W, row * CELL_H, (col + 1) * CELL_W, (row + 1) * CELL_H))
    bg.alpha_composite(src, (x, y))


def composite(background: Path, sheets: dict[str, Path], props: Path) -> Path:
    out = Image.open(background).convert("RGBA")
    atlas = Image.open(props).convert("RGBA")
    # Props signal interactions but deliberately carry no words or narrative facts.
    for c, r, x, y in [(0,0,278,104), (3,0,482,238), (0,2,300,128), (2,2,503,229), (4,1,599,82)]:
        tile = atlas.crop((c*32,r*32,c*32+32,r*32+32)); out.alpha_composite(tile,(x,y))
    paste_actor(out, sheets['chen_yu'], 1, 0, 316, 164)
    paste_actor(out, sheets['a_he'], 3, 0, 270, 100)
    paste_actor(out, sheets['lu_qing'], 3, 2, 502, 111)
    paste_actor(out, sheets['lin_wan'], 3, 3, 100, 172)
    paste_actor(out, sheets['rival'], 3, 0, 304, 214)
    target = ROOT / "composite_preview.png"
    out.convert("RGB").save(target)
    return target


def alpha_bounds(path: Path) -> tuple[int, int, int, int] | None:
    return Image.open(path).convert("RGBA").getchannel("A").getbbox()


def verify(files: list[Path]) -> list[str]:
    errors: list[str] = []
    expected = {
        'qinghe_town_background_640x360.png': (640,360), 'composite_preview.png': (640,360),
        'chen_yu_sheet.png': (128,192), 'a_he_sheet.png': (128,192), 'lu_qing_sheet.png': (128,192),
        'lin_wan_sheet.png': (128,192), 'rival_sheet.png': (128,192), 'qinghe_props_vfx_atlas.png': (160,128),
    }
    for p in files:
        im = Image.open(p)
        if p.name in expected and im.size != expected[p.name]: errors.append(f'{p.name}: expected {expected[p.name]}, got {im.size}')
        if p.name.endswith('_sheet.png') or p.name.endswith('_atlas.png'):
            if im.mode != 'RGBA' or alpha_bounds(p) is None: errors.append(f'{p.name}: expected non-empty RGBA alpha')
            allowed = {tuple(bytes.fromhex(value[1:])) for value in PALETTE.values()}
            colours = {rgb for rgb in im.convert('RGBA').getdata() if rgb[3] != 0}
            if any(rgb[:3] not in allowed for rgb in colours): errors.append(f'{p.name}: contains a non-palette pixel')
        if p.name.endswith('_sheet.png'):
            alpha = im.convert('RGBA').getchannel('A')
            for row in range(4):
                for col in range(4):
                    cell = alpha.crop((col * CELL_W, row * CELL_H, (col + 1) * CELL_W, (row + 1) * CELL_H))
                    if cell.getbbox() is None: errors.append(f'{p.name}: empty cell {row},{col}')
    return errors


def main() -> None:
    background = normalize_background()
    sheets = {role: make_sheet(role) for role in ('chen_yu','a_he','lu_qing','lin_wan','rival')}
    props = make_props()
    preview = composite(background, sheets, props)
    outputs = [background, *sheets.values(), props, preview]
    errors = verify(outputs)
    receipt = {
        'generator': ROOT.name + '/generate_qinghe_town_assets.py',
        'command': 'python godot/labs/skeleton_lab/assets/qinghe_town/generate_qinghe_town_assets.py',
        'palette': PALETTE, 'verification_errors': errors,
        'files': {p.name: {'sha256': sha256(p), 'dimensions': Image.open(p).size, 'mode': Image.open(p).mode, 'alpha_bounds': alpha_bounds(p)} for p in outputs},
    }
    (ROOT / 'manifest.json').write_text(json.dumps(receipt, indent=2), encoding='utf-8')
    if errors: raise SystemExit('\n'.join(errors))
    print('OK: generated and verified', len(outputs), 'assets')


if __name__ == '__main__': main()
