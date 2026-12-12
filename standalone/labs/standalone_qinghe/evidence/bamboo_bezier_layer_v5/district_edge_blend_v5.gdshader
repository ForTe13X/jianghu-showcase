shader_type canvas_item;

// Candidate-only transition for the fully opaque district master. The broad,
// quantized alpha taper lets the surrounding terrain and vegetation show
// through its bamboo border without changing the source art or walk geometry.
uniform float transition_width_px = 96.0;
uniform float transition_offset_px = 28.0;
uniform float edge_variation_px = 32.0;
uniform float alpha_steps = 8.0;

void fragment() {
	vec2 edge_pixels = min(UV, vec2(1.0) - UV) / TEXTURE_PIXEL_SIZE;
	float nearest_edge = min(edge_pixels.x, edge_pixels.y);
	float along_x = sin(UV.x * TAU * 2.7) * 0.5
		+ sin(UV.x * TAU * 6.3 + 0.8) * 0.3
		+ sin(UV.x * TAU * 12.1 + 2.4) * 0.2;
	float along_y = sin(UV.y * TAU * 2.4 + 1.1) * 0.5
		+ sin(UV.y * TAU * 6.9 + 2.0) * 0.3
		+ sin(UV.y * TAU * 11.7 + 0.4) * 0.2;
	float edge_wave = mix(along_x, along_y, step(edge_pixels.x, edge_pixels.y));
	float fade_start = transition_offset_px + edge_wave * edge_variation_px;
	float fade = smoothstep(fade_start, fade_start + transition_width_px, nearest_edge);
	float stepped_fade = floor(fade * alpha_steps + 0.5) / max(alpha_steps, 1.0);
	COLOR.a *= stepped_fade;
}

