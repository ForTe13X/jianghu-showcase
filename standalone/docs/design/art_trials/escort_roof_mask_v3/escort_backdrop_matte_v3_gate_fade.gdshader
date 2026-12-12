shader_type canvas_item;
render_mode unshaded;

// Trial-only alpha contact for the approved courtyard image. The roof mask
// still determines source-pixel ownership; the last twelve source rows fade
// into the inherited landscape below the south wall.
uniform sampler2D replace_mask : source_color, filter_nearest;
uniform float south_fade_start = 0.968;

void fragment() {
	vec4 source = texture(TEXTURE, UV);
	float replace = texture(replace_mask, UV).r;
	float left_edge = smoothstep(0.0, 0.045, UV.x);
	float right_edge = 1.0 - smoothstep(0.955, 1.0, UV.x);
	float south_edge = 1.0 - smoothstep(south_fade_start, 1.0, UV.y);
	source.a *= (1.0 - replace) * left_edge * right_edge * south_edge;
	COLOR = source;
}
