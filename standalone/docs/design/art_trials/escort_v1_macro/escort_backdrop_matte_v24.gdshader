shader_type canvas_item;
render_mode unshaded;

// White in the authored 688x384 matte exposes the forest/ground below.
// Black preserves the approved courtyard source pixel exactly.
uniform sampler2D replace_mask : source_color, filter_nearest;

void fragment() {
	vec4 source = texture(TEXTURE, UV);
	float replace = texture(replace_mask, UV).r;
	float left_edge = smoothstep(0.0, 0.045, UV.x);
	float right_edge = 1.0 - smoothstep(0.955, 1.0, UV.x);
	source.a *= (1.0 - replace) * left_edge * right_edge;
	COLOR = source;
}
