shader_type canvas_item;

uniform vec2 texture_size = vec2(688.0, 384.0);

float edge_wave(float coordinate, float phase) {
	return sin(coordinate * 17.0 + phase) * 0.5
		+ sin(coordinate * 39.0 + phase * 1.7) * 0.32
		+ sin(coordinate * 71.0 + phase * 0.6) * 0.18;
}

void fragment() {
	vec2 point = UV * texture_size;
	float left_alpha = smoothstep(
		12.0 + edge_wave(UV.y, 0.3) * 12.0,
		48.0 + edge_wave(UV.y, 0.3) * 12.0,
		point.x);
	float right_alpha = smoothstep(
		12.0 + edge_wave(UV.y, 2.1) * 12.0,
		48.0 + edge_wave(UV.y, 2.1) * 12.0,
		texture_size.x - point.x);
	float top_alpha = smoothstep(
		12.0 + edge_wave(UV.x, 1.2) * 12.0,
		48.0 + edge_wave(UV.x, 1.2) * 12.0,
		point.y);
	float bottom_alpha = smoothstep(
		12.0 + edge_wave(UV.x, 3.4) * 12.0,
		48.0 + edge_wave(UV.x, 3.4) * 12.0,
		texture_size.y - point.y);
	COLOR.a *= min(min(left_alpha, right_alpha), min(top_alpha, bottom_alpha));
}
