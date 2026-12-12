shader_type canvas_item;
render_mode unshaded;

void fragment() {
	float top_edge = smoothstep(0.0, 0.09, UV.y);
	float left_edge = smoothstep(0.0, 0.045, UV.x);
	float right_edge = 1.0 - smoothstep(0.955, 1.0, UV.x);
	COLOR = texture(TEXTURE, UV) * vec4(1.0, 1.0, 1.0,
		top_edge * left_edge * right_edge);
}
