shader_type canvas_item;

// A small *exterior* color skirt beneath the untouched approved painting.
// The original Sprite2D remains fully opaque; its protected pixels are not
// blurred or faded as they were in V8.
uniform sampler2D painting_texture : source_color, filter_nearest;
uniform vec2 painting_size = vec2(688.0, 384.0);
uniform float skirt_width = 24.0;

void fragment() {
	vec2 pixel = UV * (painting_size + vec2(2.0 * skirt_width)) - vec2(skirt_width);
	vec2 edge = clamp(pixel, vec2(3.0), painting_size - vec2(3.0));
	float outside = max(max(-pixel.x, pixel.x - painting_size.x),
		max(-pixel.y, pixel.y - painting_size.y));
	vec3 color = texture(painting_texture, edge / painting_size).rgb;
	float alpha = outside > 0.0 ? 0.72 * (1.0 - smoothstep(0.0, skirt_width, outside)) : 0.0;
	COLOR = vec4(color, alpha);
}
