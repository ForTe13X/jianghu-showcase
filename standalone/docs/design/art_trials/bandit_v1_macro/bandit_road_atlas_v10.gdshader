shader_type canvas_item;
render_mode blend_mix;

uniform sampler2D road_atlas : source_color, filter_nearest, repeat_disable;
varying vec4 vertex_tint;

float tile_hash(vec2 tile) {
	return fract(sin(dot(tile, vec2(127.1, 311.7))) * 43758.5453);
}

void vertex() {
	vertex_tint = COLOR;
}

void fragment() {
	// Each 64px repeat uses one of four reflected pixel orientations. The
	// source is the atlas's approved all-road Wang cell; the source PNG stays
	// unmodified. A slow value field avoids 64px brightness steps.
	vec2 world_cell = UV * 0.5;
	vec2 tile = floor(world_cell);
	vec2 local = fract(world_cell);
	vec2 transformed = local;
	if (tile_hash(tile) > 0.5) {
		transformed.x = 1.0 - transformed.x;
	}
	if (tile_hash(tile + vec2(17.0, 43.0)) > 0.5) {
		transformed.y = 1.0 - transformed.y;
	}
	// Keep every tile border in the original orientation so neighboring
	// repeats meet as they did in V9. Only the interiors get the variation.
	float edge_distance = min(min(local.x, 1.0 - local.x), min(local.y, 1.0 - local.y));
	float interior = smoothstep(0.03, 0.18, edge_distance);
	vec2 base_uv = (local * 63.0 + vec2(0.5)) / 256.0;
	vec2 varied_uv = (transformed * 63.0 + vec2(0.5)) / 256.0;
	vec4 soil = mix(texture(road_atlas, base_uv), texture(road_atlas, varied_uv), interior);
	vec2 low = world_cell / 2.0;
	vec2 grid = floor(low);
	vec2 blend = smoothstep(vec2(0.0), vec2(1.0), fract(low));
	float a = mix(tile_hash(grid), tile_hash(grid + vec2(1.0, 0.0)), blend.x);
	float b = mix(tile_hash(grid + vec2(0.0, 1.0)), tile_hash(grid + vec2(1.0, 1.0)), blend.x);
	float value = mix(0.94, 1.03, mix(a, b, blend.y));
	COLOR = soil * vertex_tint * vec4(vec3(0.76, 0.87, 1.0) * value, 1.0);
}
