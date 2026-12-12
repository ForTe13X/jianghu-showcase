shader_type canvas_item;

// Only the warm-clay pixels in the north approach of the V67 west contact.
// Keep its native alpha silhouette, moss, stones and lower west-road repair.
void fragment() {
	vec4 pixel = texture(TEXTURE, UV);
	vec2 native = UV * vec2(512.0, 360.0);
	if (native.x >= 384.0 && native.y >= 32.0 && native.y <= 128.0
			&& pixel.a > 0.0 && pixel.r > 0.50
			&& pixel.r > pixel.g * 1.36 && pixel.g > pixel.b * 1.15) {
		pixel.rgb *= vec3(0.71, 0.82, 0.97);
	}
	COLOR = pixel;
}
