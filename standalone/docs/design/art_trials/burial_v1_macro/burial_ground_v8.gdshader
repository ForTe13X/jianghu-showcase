shader_type canvas_item;

// Two offset reads let one full-bleed ImageGen source cover the region without
// a hard repeat line at the source edge. No source pixels are changed.
uniform sampler2D ground_texture : source_color, filter_nearest, repeat_enable;
uniform vec2 map_size = vec2(2048.0, 1152.0);
uniform vec2 source_size = vec2(850.0, 850.0);

void fragment() {
	vec2 sample_position = UV * map_size / source_size;
	vec2 tile_position = fract(sample_position);
	vec3 primary = texture(ground_texture, tile_position).rgb;
	vec3 shifted = texture(ground_texture, fract(sample_position + vec2(0.47, 0.31))).rgb;
	vec2 edge_distance = min(tile_position, vec2(1.0) - tile_position);
	float edge_blend = 1.0 - smoothstep(0.025, 0.135, min(edge_distance.x, edge_distance.y));
	vec3 mixed_ground = mix(primary, shifted, edge_blend);
	// The approved painting is a dark, damp burial site. Grade only this new
	// terrain plane; the painting and contextual extensions retain their pixels.
	COLOR = vec4(mixed_ground * vec3(0.68, 0.78, 0.89), 1.0);
}
