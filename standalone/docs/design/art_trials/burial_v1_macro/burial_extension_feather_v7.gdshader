shader_type canvas_item;

// Pixel-distance margins: left, top, right, bottom. Zero keeps a joining edge exact.
uniform vec4 fade_edges = vec4(0.0, 0.0, 0.0, 0.0);

void fragment() {
	vec4 painted = texture(TEXTURE, UV);
	vec2 pixel = UV / TEXTURE_PIXEL_SIZE;
	vec2 size = 1.0 / TEXTURE_PIXEL_SIZE;
	float rough = (fract(sin(dot(floor(pixel / 5.0), vec2(12.9898, 78.233))) * 43758.5453) - 0.5) * 12.0;
	float alpha = 1.0;
	if (fade_edges.x > 0.0) {
		alpha = min(alpha, smoothstep(0.0, fade_edges.x, pixel.x + rough));
	}
	if (fade_edges.y > 0.0) {
		alpha = min(alpha, smoothstep(0.0, fade_edges.y, pixel.y + rough));
	}
	if (fade_edges.z > 0.0) {
		alpha = min(alpha, smoothstep(0.0, fade_edges.z, size.x - pixel.x + rough));
	}
	if (fade_edges.w > 0.0) {
		alpha = min(alpha, smoothstep(0.0, fade_edges.w, size.y - pixel.y + rough));
	}
	COLOR = vec4(painted.rgb, painted.a * alpha);
}
