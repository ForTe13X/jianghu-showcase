shader_type canvas_item;
render_mode unshaded;

void fragment() {
	vec4 source = texture(TEXTURE, UV);
	// Preserve the central roof, which reaches the top edge of the master.
	float roof_keep = smoothstep(0.28, 0.34, UV.x) *
		(1.0 - smoothstep(0.66, 0.72, UV.x));
	float top_width = 0.042 + 0.005 * sin(UV.x * 41.0) +
		0.003 * sin(UV.x * 93.0 + 1.8);
	float top_edge = max(roof_keep, smoothstep(0.0, top_width, UV.y));
	float left_width = 0.026 + 0.004 * sin(UV.y * 49.0);
	float right_width = 0.026 + 0.004 * sin(UV.y * 43.0 + 0.8);
	float left_edge = smoothstep(0.0, left_width, UV.x);
	float right_edge = smoothstep(0.0, right_width, 1.0 - UV.x);
	COLOR = source * vec4(1.0, 1.0, 1.0,
		top_edge * left_edge * right_edge);
}
