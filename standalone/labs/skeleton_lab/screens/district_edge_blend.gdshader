shader_type canvas_item;

// The native district master sits inside a larger native terrain field.
// Quantized edge alpha softens its rectangular ground boundary without
// resampling either source image or changing collision/route authority.
void fragment() {
	vec2 edge_pixels = min(UV, vec2(1.0) - UV) / TEXTURE_PIXEL_SIZE;
	float inset = min(edge_pixels.x, edge_pixels.y);
	vec2 source_pixel = UV / TEXTURE_PIXEL_SIZE;
	float edge_variation = 5.0 + 3.0 * sin(source_pixel.y * 0.067)
		+ 2.0 * sin(source_pixel.x * 0.119);
	float blend = smoothstep(edge_variation, edge_variation + 32.0, inset);
	COLOR.a *= floor(blend * 8.0 + 0.5) / 8.0;
}
