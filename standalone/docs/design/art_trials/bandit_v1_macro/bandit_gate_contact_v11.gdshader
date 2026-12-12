shader_type canvas_item;
render_mode blend_mix;

// V11 keeps V7's exact top painting. It carries only the narrow painted
// trail farther down to overlap the curved route and soften their contact.
void fragment() {
	vec4 pixel = texture(TEXTURE, UV);
	vec2 p = UV * vec2(256.0, 256.0);
	float extension = smoothstep(112.0, 132.0, p.y);
	float sides = smoothstep(20.0, 88.0, p.x) * smoothstep(20.0, 88.0, 256.0 - p.x);
	float side_bottom = 1.0 - smoothstep(152.0, 216.0, p.y);
	float trail_bottom = 1.0 - smoothstep(212.0, 252.0, p.y);
	float trail = smoothstep(46.0, 94.0, p.x) * smoothstep(46.0, 94.0, 256.0 - p.x);
	pixel.a *= mix(1.0, sides * mix(side_bottom, trail_bottom, trail), extension);
	COLOR = pixel;
}
