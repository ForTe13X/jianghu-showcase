shader_type canvas_item;
render_mode unshaded;

// Fade only the sides of this world-ground image. The ImageGen asset carries
// its own irregular transparent south edge; the approved source is untouched.
uniform float side_fade = 0.065;

void fragment() {
	vec4 ground = texture(TEXTURE, UV);
	float west = smoothstep(0.0, side_fade, UV.x);
	float east = 1.0 - smoothstep(1.0 - side_fade, 1.0, UV.x);
	ground.a *= west * east;
	COLOR = ground;
}
