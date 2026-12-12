"""Build one unioned, two-layer visual road from the inherited cubic Bézier routes.

This creates art textures only. Existing collision, actions and route intent are
untouched; Godot owns final native camera and movement verification.
"""

from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter


HERE = Path(__file__).resolve().parent
SOURCE_TILE = HERE.parent / "escort_whole_region_v1" / "escort_road_soil_256_v1.png"
SIZE = (2048, 1152)


def cubic(start: tuple[float, float], out: tuple[float, float],
          incoming: tuple[float, float], end: tuple[float, float],
          steps: int = 80) -> list[tuple[int, int]]:
    p1 = start[0] + out[0], start[1] + out[1]
    p2 = end[0] + incoming[0], end[1] + incoming[1]
    points = []
    for index in range(steps + 1):
        t = index / steps
        u = 1 - t
        x = u**3 * start[0] + 3*u*u*t*p1[0] + 3*u*t*t*p2[0] + t**3*end[0]
        y = u**3 * start[1] + 3*u*u*t*p1[1] + 3*u*t*t*p2[1] + t**3*end[1]
        points.append((round(x), round(y)))
    return points


def sampled_routes() -> dict[str, list[tuple[int, int]]]:
    # Source: escort_landscape_v4.gd and escort_terrain_v1.gd. The original
    # centerline segments are copied exactly; only the west dirt cap extends.
    west = cubic((1034,830),(-65,22),(88,-8),(790,855))
    west += cubic((790,855),(-102,0),(100,0),(505,850))[1:]
    east = cubic((1065,874),(92,18),(-106,26),(1400,840))
    east += cubic((1400,840),(104,-53),(-35,116),(1510,548))[1:]
    east += cubic((1510,548),(18,-105),(-12,94),(1530,258))[1:]
    south = cubic((1024,758),(0,34),(0,-38),(1027,842))
    south += cubic((1027,842),(12,40),(-10,-52),(1041,970))[1:]
    south += cubic((1041,970),(8,58),(0,-54),(1056,1152))[1:]
    west_cap = cubic((505,850),(-25,-1),(24,-8),(458,826),steps=28)
    return {"west": west, "east": east, "south": south, "west_cap": west_cap}


def stroke_union(routes: dict[str, list[tuple[int, int]]], widths: dict[str,int]) -> Image.Image:
    mask = Image.new("L", SIZE, 0)
    draw = ImageDraw.Draw(mask)
    for name, points in routes.items():
        width = widths[name]
        draw.line(points, fill=255, width=width, joint="curve")
        radius = width // 2
        for x, y in (points[0], points[-1]):
            draw.ellipse((x-radius,y-radius,x+radius,y+radius),fill=255)
    return mask


def tiled_road() -> Image.Image:
    source = Image.open(SOURCE_TILE).convert("RGB")
    assert source.size == (256,256)
    # 2:1 nearest scale gives the otherwise fine source pebble clusters the
    # same player-camera weight as the existing courtyard and separate props.
    tile = source.resize((512,512), Image.Resampling.NEAREST)
    full = Image.new("RGB", SIZE)
    for x in range(0, SIZE[0],512):
        for y in range(0, SIZE[1],512):
            full.paste(tile,(x,y))
    tint = Image.new("RGB",SIZE,(221,226,205))
    return ImageChops.multiply(full,tint)


def main() -> None:
    routes=sampled_routes()
    outer=stroke_union(routes,{"west":108,"east":104,"south":104,"west_cap":84})
    inner=stroke_union(routes,{"west":69,"east":65,"south":67,"west_cap":50})
    # Each whole-map mask is a union before alpha is applied: the three arms
    # cannot darken each other at their junction.
    outer=outer.filter(ImageFilter.GaussianBlur(8))
    inner=inner.filter(ImageFilter.GaussianBlur(3))
    outer=outer.point(lambda value: round(value*0.46))
    inner=inner.point(lambda value: round(value*0.91))
    under=Image.new("RGBA",SIZE,(70,58,40,0))
    under.putalpha(outer)
    core=tiled_road().convert("RGBA")
    core.putalpha(inner)
    under.save(HERE/"escort_road_undercoat_v3.png")
    core.save(HERE/"escort_road_core_v3.png")
    landscape=Image.open(HERE.parent/"escort_whole_region_v1"/"escort_landscape_2048x1152_v1.png").convert("RGBA")
    composite=Image.alpha_composite(Image.alpha_composite(landscape,under),core)
    composite.convert("RGB").save(HERE/"escort_road_diagnostic_v3.png")
    receipt={
        "source_tile":str(SOURCE_TILE),"world_size":list(SIZE),
        "source_routes":["escort_landscape_v4.gd west_route/east_route","escort_terrain_v1.gd south_curve"],
        "routes":{key:{"samples":len(points),"start":points[0],"end":points[-1]} for key,points in routes.items()},
        "outer_widths":{"west":108,"east":104,"south":104,"west_cap":84},
        "core_widths":{"west":69,"east":65,"south":67,"west_cap":50},
        "alpha_policy":"union each route once in full-map mask; two visual layers, no arm overlap accumulation",
        "runtime_collision_added":False,
    }
    (HERE/"escort_road_receipt_v3.json").write_text(json.dumps(receipt,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(receipt,indent=2))


if __name__=="__main__":
    main()
