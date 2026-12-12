#!/usr/bin/env python3
"""M39 Northern Song Indoor & Outdoor Calligraphic Signage, Banners, Couplets & Tavern Menu Board Bakery.

Renders 14 high-resolution, razor-sharp Northern Song Chinese literary & commercial signage PNGs
into `rust/assets/textures/m39_signage/` using the repo's real `noto_serif_sc_song.ttf` Songti vector
font + procedural Xuan-paper/ebony-lacquer/indigo-linen grain, antique bronze filigree borders, and
authentic cinnabar seal chops (`朱文印`).

Covers BOTH exterior architectural atmosphere (`匾额`, `酒旗/招幌`, `楹联`) AND interior richness
(`樊楼时令水牌`, `中堂书画立轴`, `茶经/药谱挂轴`).
"""

from __future__ import annotations

import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parent.parent
FONT_PATH = REPO_ROOT / "rust" / "assets" / "fonts" / "noto_serif_sc_song.ttf"
OUT_DIR = REPO_ROOT / "rust" / "assets" / "textures" / "m39_signage"


def load_font(size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONT_PATH), size=size)


def fill_textured_bg(w: int, h: int, base_rgb: tuple[int, int, int], grain: int = 8) -> Image.Image:
    img = Image.new("RGB", (w, h), base_rgb)
    px = img.load()
    r0, g0, b0 = base_rgb
    for y in range(h):
        row_wave = int(math.sin(y * 0.11) * (grain * 0.45))
        for x in range(w):
            # Subtle deterministic wood/linen/paper grain without slow RNG
            n = (((x * 374761393) ^ (y * 668265263)) & 0xFF) / 255.0 - 0.5
            d = int(n * grain) + row_wave
            px[x, y] = (
                max(0, min(255, r0 + d)),
                max(0, min(255, g0 + d)),
                max(0, min(255, b0 + d)),
            )
    return img


def draw_chop_seal(draw: ImageDraw.ImageDraw, cx: int, cy: int, size: int, char: str) -> None:
    half = size // 2
    draw.rectangle([cx - half, cy - half, cx + half, cy + half], fill=(166, 36, 26), outline=(218, 174, 88), width=2)
    f = load_font(int(size * 0.66))
    bb = draw.textbbox((0, 0), char, font=f)
    tw, th = bb[2] - bb[0], bb[3] - bb[1]
    draw.text((cx - tw // 2 - bb[0], cy - th // 2 - bb[1]), char, font=f, fill=(246, 232, 206))


def draw_centered(draw: ImageDraw.ImageDraw, cx: int, y: int, text: str, font: ImageFont.FreeTypeFont, color: tuple[int, int, int]) -> None:
    bb = draw.textbbox((0, 0), text, font=font)
    tw = bb[2] - bb[0]
    draw.text((cx - tw // 2 - bb[0], y - bb[1]), text, font=font, fill=color)


def draw_vertical_col(
    draw: ImageDraw.ImageDraw,
    cx: int,
    y_start: int,
    step: int,
    text: str,
    font: ImageFont.FreeTypeFont,
    color: tuple[int, int, int],
) -> None:
    y = y_start
    for ch in text:
        bb = draw.textbbox((0, 0), ch, font=font)
        tw = bb[2] - bb[0]
        draw.text((cx - tw // 2 - bb[0], y - bb[1]), ch, font=font, fill=color)
        y += step


def bake_plaque(filename: str, title: str, subtitle: str, seal: str, bg_rgb=(28, 20, 16), fg_rgb=(236, 198, 108)) -> None:
    w, h = 640, 224
    img = fill_textured_bg(w, h, bg_rgb, grain=10)
    d = ImageDraw.Draw(img)
    # Double Song antique-bronze & cinnabar frame
    d.rectangle([8, 8, w - 9, h - 9], outline=(196, 154, 72), width=5)
    d.rectangle([20, 20, w - 21, h - 21], outline=(142, 46, 34), width=2)
    # Corner fret accents
    for cx, cy in [(26, 26), (w - 38, 26), (26, h - 38), (w - 38, h - 38)]:
        d.rectangle([cx, cy, cx + 12, cy + 12], outline=(216, 178, 92), width=2)
    f_main = load_font(86)
    f_sub = load_font(26)
    draw_centered(d, w // 2, 34, title, f_main, fg_rgb)
    draw_centered(d, w // 2, 154, subtitle, f_sub, (226, 214, 184))
    draw_chop_seal(d, w - 58, 72, 42, seal)
    img.save(OUT_DIR / filename)


def bake_banner(
    filename: str,
    col_main: str,
    col_sub: str,
    seal: str,
    bg_rgb: tuple[int, int, int],
    fg_rgb: tuple[int, int, int],
    border_rgb: tuple[int, int, int],
) -> None:
    w, h = 240, 580
    img = fill_textured_bg(w, h, bg_rgb, grain=12)
    d = ImageDraw.Draw(img)
    d.rectangle([10, 10, w - 11, h - 11], outline=border_rgb, width=6)
    d.rectangle([22, 22, w - 23, h - 23], outline=(216, 178, 98), width=2)
    # Top bamboo rod hem
    d.rectangle([0, 0, w - 1, 24], fill=(64, 42, 24))
    f_main = load_font(56)
    f_sub = load_font(28)
    draw_vertical_col(d, w // 2 + 24, 52, 68, col_main, f_main, fg_rgb)
    draw_vertical_col(d, w // 2 - 46, 86, 40, col_sub, f_sub, (230, 212, 172) if bg_rgb[0] < 100 else (112, 36, 24))
    draw_chop_seal(d, w // 2 - 46, h - 62, 42, seal)
    img.save(OUT_DIR / filename)


def bake_couplet(filename: str, line: str, seal: str) -> None:
    w, h = 160, 580
    img = fill_textured_bg(w, h, (152, 30, 24), grain=12)
    d = ImageDraw.Draw(img)
    d.rectangle([8, 8, w - 9, h - 9], outline=(222, 182, 90), width=4)
    d.rectangle([16, 16, w - 17, h - 17], outline=(94, 18, 14), width=2)
    f = load_font(54)
    draw_vertical_col(d, w // 2, 42, 68, line, f, (246, 218, 128))
    draw_chop_seal(d, w // 2, h - 46, 36, seal)
    img.save(OUT_DIR / filename)


def bake_indoor_tavern_menu() -> None:
    w, h = 480, 640
    img = fill_textured_bg(w, h, (38, 26, 18), grain=10)
    d = ImageDraw.Draw(img)
    d.rectangle([10, 10, w - 11, h - 11], outline=(204, 162, 76), width=5)
    d.rectangle([22, 22, w - 23, h - 23], outline=(138, 42, 30), width=2)
    # Header bar
    draw_centered(d, w // 2 - 22, 34, "樊楼正店 · 时令水牌", load_font(36), (242, 206, 118))
    d.line([44, 92, w - 44, 92], fill=(198, 158, 76), width=2)
    draw_chop_seal(d, w - 50, 56, 36, "膳")

    rows = [
        ("【珍馐名菜】", (244, 188, 92)),
        ("蟹酿橙（汝窑） …… 九十六文", (238, 228, 204)),
        ("东坡焖肉（龙泉）…… 八十四文", (238, 228, 204)),
        ("宋嫂鱼羹（定窑）…… 七十二文", (238, 228, 204)),
        ("汴京炙羊肉 ………… 九十二文", (238, 228, 204)),
        ("拨霞供·铜锅涮肉 …… 八十八文", (238, 228, 204)),
        ("【茶果细点 · 名酿香饮】", (142, 218, 188)),
        ("建盏七汤点茶 ………… 六十四文", (238, 228, 204)),
        ("荷花酥 / 桂花酥酪 … 三十八文", (238, 228, 204)),
        ("樊楼流霞琼浆 ………… 百十二文", (238, 228, 204)),
        ("眉寿黄酒 / 羊羔酒 … 四十八文", (238, 228, 204)),
        ("冰雪冷元子（冰鉴）… 二十六文", (174, 228, 244)),
        ("【市井外卖 · 朱漆食盒】", (242, 134, 104)),
        ("武大炊饼 十二文 · 羊肉汤饼 二十八文", (234, 222, 198)),
        ("虹桥南北朱漆三层食盒现送", (234, 204, 136)),
    ]
    f_sec = load_font(23)
    f_row = load_font(21)
    y = 108
    for txt, col in rows:
        is_sec = txt.startswith("【")
        d.text((38 if is_sec else 46, y), txt, font=f_sec if is_sec else f_row, fill=col)
        y += 33 if is_sec else 32
    img.save(OUT_DIR / "indoor_tavern_menu_board.png")


def bake_indoor_scholar_scroll() -> None:
    w, h = 440, 660
    # Warm aged Song Xuan-paper inside silk brocade mounting!
    img = fill_textured_bg(w, h, (194, 182, 152), grain=10)
    d = ImageDraw.Draw(img)
    # Outer celadon silk mounting border
    d.rectangle([0, 0, w - 1, h - 1], outline=(84, 114, 102), width=26)
    d.rectangle([28, 28, w - 29, h - 29], outline=(168, 142, 86), width=3)
    # Inner Xuan-paper panel
    d.rectangle([34, 34, w - 35, h - 35], fill=(224, 214, 188), outline=(146, 128, 92), width=2)
    # Subtle misty Song ink-wash bamboo silhouette on lower left
    d.line([86, 610, 108, 360], fill=(166, 162, 148), width=6)
    d.line([108, 460, 152, 412], fill=(172, 168, 154), width=3)
    d.line([98, 520, 146, 488], fill=(172, 168, 154), width=3)
    for lx, ly in [(152, 412), (168, 424), (144, 490), (164, 498), (118, 382)]:
        d.ellipse([lx - 18, ly - 5, lx + 18, ly + 5], fill=(154, 158, 144))

    # Classical Northern Song Su Dongpo vertical brush columns (right-to-left traditional order!)
    f_big = load_font(44)
    f_med = load_font(32)
    f_sm = load_font(22)
    draw_vertical_col(d, 350, 62, 58, "大江东去浪淘尽", f_big, (28, 24, 22))
    draw_vertical_col(d, 286, 84, 52, "千古风流人物", f_med, (36, 32, 28))
    draw_vertical_col(d, 214, 72, 44, "慢著火少著水", f_med, (48, 38, 30))
    draw_vertical_col(d, 162, 108, 44, "火候足时它自美", f_med, (48, 38, 30))
    draw_vertical_col(d, 96, 142, 32, "元丰五年苏轼书", f_sm, (82, 68, 54))
    draw_chop_seal(d, 96, 410, 38, "苏")
    draw_chop_seal(d, 96, 458, 38, "轼")
    # Top & bottom ebony scroll rollers
    d.rectangle([0, 0, w - 1, 18], fill=(42, 28, 20))
    d.rectangle([0, h - 18, w - 1, h - 1], fill=(42, 28, 20))
    img.save(OUT_DIR / "indoor_scholar_scroll.png")


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    bake_plaque("plaque_qinghe_winehouse.png", "清 河 酒 楼", "七十二正店 · 蟹酿橙 · 东坡肉 · 食盒外卖", "酒")
    bake_plaque("plaque_jianzhan_teahouse.png", "建 盏 茶 坊", "大观七汤点茶 · 兔毫乳花 · 荷花细点", "茶", bg_rgb=(22, 34, 30), fg_rgb=(234, 212, 134))
    bake_plaque("plaque_huichuntang.png", "回 春 堂", "北宋官药 · 悬壶济世 · 紫苏熟水", "药", bg_rgb=(36, 20, 18), fg_rgb=(236, 202, 118))
    bake_plaque("plaque_smithy.png", "玄 铁 匠 坊", "沈括灌钢 · 百炼折叠 · 龙泉名刃", "锻", bg_rgb=(24, 24, 28), fg_rgb=(238, 178, 92))
    bake_plaque("plaque_qixia_academy.png", "栖 霞 书 院", "格物致知 · 丹青诗画 · 宋版藏经", "书", bg_rgb=(20, 28, 38), fg_rgb=(234, 216, 162))
    bake_plaque("plaque_night_market.png", "州 桥 夜 市", "冰雪冷元子 · 灌浆馒头 · 旋煎羊白肠", "夜", bg_rgb=(44, 18, 16), fg_rgb=(246, 206, 112))

    bake_banner("banner_chuibing.png", "武大炊饼", "羊肉汤饼现蒸热卖", "炊", (222, 208, 178), (34, 24, 20), (156, 36, 28))
    bake_banner("banner_wine_flag.png", "樊楼流霞", "北山眉寿黄酒开坛", "酿", (26, 44, 72), (242, 204, 108), (196, 152, 66))
    bake_banner("banner_diancha.png", "七汤点茶", "建盏斗茶荷花细点", "茗", (34, 66, 58), (240, 224, 168), (186, 152, 82))
    bake_banner("banner_ice_drinks.png", "冰雪冷元", "铜箍冰鉴梅子雪泡", "冰", (24, 58, 86), (228, 246, 255), (144, 204, 232))

    bake_couplet("couplet_winehouse_l.png", "蟹酿金橙香满座", "鲜")
    bake_couplet("couplet_winehouse_r.png", "酒浮流霞醉清河", "醇")

    bake_indoor_tavern_menu()
    bake_indoor_scholar_scroll()
    print(f"BAKED 14 Northern Song Calligraphic Signage Textures -> {OUT_DIR}")


if __name__ == "__main__":
    main()
