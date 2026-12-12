shader_type canvas_item;
render_mode unshaded;

void fragment() {
	float left_edge = smoothstep(0.0, 0.16, UV.x);
	float right_edge = 1.0 - smoothstep(0.84, 1.0, UV.x);
	float lower_edge = 1.0 - smoothstep(0.82, 1.0, UV.y);
	COLOR = texture(TEXTURE, UV) * vec4(1.0, 1.0, 1.0, left_edge * right_edge * lower_edge);
}
