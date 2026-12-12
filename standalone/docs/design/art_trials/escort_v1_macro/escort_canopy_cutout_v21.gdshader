shader_type canvas_item;
render_mode unshaded;

void fragment() {
	vec4 source = texture(TEXTURE, UV);
	// Keep the upper foliage and fade its lower edge before trunks or wall art.
	float canopy = 1.0 - smoothstep(0.50, 0.64, UV.y);
	COLOR = source * vec4(1.0, 1.0, 1.0, canopy);
}
