shader_type canvas_item;

// Candidate-only ImageGen wet soil. A small world repeat keeps stones and
// reed fragments near the approved painting's native pixel scale. The
// shifted read conceals source-edge joins without changing source pixels.
uniform sampler2D ground_texture : source_color, filter_nearest, repeat_enable;
uniform vec2 map_size = vec2(2048.0, 1152.0);
uniform vec2 source_world_size = vec2(338.0, 338.0);

void fragment() {
	vec2 world = UV * map_size;
	vec2 warp = vec2(
		0.032 * sin(world.y * 0.0081) + 0.019 * sin(world.x * 0.0047),
		0.028 * sin(world.x * 0.0073) - 0.014 * sin(world.y * 0.0051)
	);
	vec2 source_position = world / source_world_size + warp;
	vec2 cell = fract(source_position);
	vec3 primary = texture(ground_texture, cell).rgb;
	vec3 shifted = texture(ground_texture, fract(source_position + vec2(0.47, 0.31))).rgb;
	vec2 edge_distance = min(cell, vec2(1.0) - cell);
	float edge_blend = 1.0 - smoothstep(0.025, 0.16, min(edge_distance.x, edge_distance.y));
	vec3 soil = mix(primary, shifted, edge_blend);
	float broad_value = 0.965 + 0.025 * sin(world.x * 0.0032 + world.y * 0.0021)
		+ 0.012 * sin(world.x * 0.0093 - world.y * 0.0047);
	COLOR = vec4(soil * vec3(0.69, 0.76, 0.83) * broad_value, 1.0);
}
