shader_type canvas_item;
render_mode blend_mix;

// The approved Wang all-road cell supplies the pixel palette and small marks.
// Two smoothly warped samples break its 64 px vertical crack rhythm. Broad
// color drift is computed in world space so there are no new tile boundaries.
uniform sampler2D road_atlas : source_color, filter_nearest, repeat_disable;
varying vec4 vertex_tint;

float hash21(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float value_noise(vec2 p) {
	vec2 cell = floor(p);
	vec2 blend = fract(p);
	blend = blend * blend * (3.0 - 2.0 * blend);
	float bottom = mix(hash21(cell), hash21(cell + vec2(1.0, 0.0)), blend.x);
	float top = mix(hash21(cell + vec2(0.0, 1.0)), hash21(cell + vec2(1.0, 1.0)), blend.x);
	return mix(bottom, top, blend.y);
}

vec3 road_pixel(vec2 tile_coordinate) {
	vec2 cell = fract(tile_coordinate);
	vec2 atlas_uv = (cell * 63.0 + vec2(0.5)) / 256.0;
	return texture(road_atlas, atlas_uv).rgb;
}

void vertex() {
	vertex_tint = COLOR;
}

void fragment() {
	vec2 world = UV * 32.0;
	vec2 warp = vec2(value_noise(world / 91.0), value_noise(world / 113.0 + vec2(13.0, 27.0)));
	warp = (warp - vec2(0.5)) * 25.0;
	vec3 primary = road_pixel((world + warp) / 64.0);
	vec2 secondary_world = vec2(world.y * 0.83, -world.x * 0.91) + vec2(37.0, 19.0);
	vec3 secondary = road_pixel((secondary_world - warp * 0.55) / 64.0);
	float grain = value_noise(world / 14.0 + vec2(41.0, 3.0)) - 0.5;
	float broad = value_noise(world / 238.0 + vec2(9.0, 31.0)) - 0.5;
	vec3 soil = vec3(0.37, 0.275, 0.225) + vec3(0.085, 0.062, 0.050) * broad;
	soil += vec3(0.026, 0.022, 0.018) * grain;
	vec3 atlas_color = mix(primary, secondary, 0.42);
	vec3 color = mix(soil, atlas_color * vec3(0.78, 0.82, 0.88), 0.61);
	COLOR = vec4(color * vertex_tint.rgb, vertex_tint.a);
}
