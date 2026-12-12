shader_type canvas_item;
render_mode blend_mix;

uniform sampler2D road_atlas : source_color, filter_nearest, repeat_disable;
varying vec4 vertex_tint;

void vertex() {
	vertex_tint = COLOR;
}

void fragment() {
	// The all-road Wang tile is the atlas's upper-left 64x64 cell. The
	// route mesh UVs are world-position / 32, so half-UV is one repeat per
	// 64 world pixels. An inset sample keeps nearest filtering inside the cell.
	vec2 cell = fract(UV * 0.5);
	vec2 atlas_uv = (cell * 63.0 + vec2(0.5)) / 256.0;
	COLOR = texture(road_atlas, atlas_uv) * vertex_tint;
}
