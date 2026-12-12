shader_type canvas_item;
render_mode unshaded;

void fragment() {
	vec4 source = texture(TEXTURE, UV);
	float top_width = 0.11 + 0.018 * sin(UV.x * 43.0)
		+ 0.008 * sin(UV.x * 117.0 + 1.2);
	float left_width = 0.070 + 0.012 * sin(UV.y * 39.0);
	float right_width = 0.070 + 0.012 * sin(UV.y * 47.0 + 0.4);
	float top_edge = smoothstep(0.0, top_width, UV.y);
	float left_edge = smoothstep(0.0, left_width, UV.x);
	float right_edge = smoothstep(0.0, right_width, 1.0 - UV.x);
	float bottom_edge = smoothstep(0.0, 0.10, 1.0 - UV.y);
	source.a *= top_edge * left_edge * right_edge * bottom_edge;
	COLOR = source;
}
