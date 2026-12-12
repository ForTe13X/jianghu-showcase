shader_type canvas_item;
render_mode blend_mix;

// Candidate-only silhouette clip around the approved, unchanged camp master.
// The gate tongue is retained for a later PixelLab road-contact outpaint.
void fragment() {
    vec4 painted = texture(TEXTURE, UV);
    vec2 p = UV * vec2(688.0, 384.0);
    float wobble_x = 9.0 * sin(p.y * 0.043) + 5.0 * sin(p.y * 0.119 + 0.7);
    float wobble_y = 6.0 * sin(p.x * 0.049) + 4.0 * sin(p.x * 0.117 + 1.3);
    float sides = min(p.x, 688.0 - p.x) + wobble_x;
    float top = p.y + wobble_y;
    float gate = 72.0 * exp(-pow((p.x - 344.0) / 76.0, 2.0));
    float bottom = 384.0 - p.y + wobble_y + gate;
    float mask = smoothstep(8.0, 72.0, sides)
        * smoothstep(4.0, 55.0, top)
        * smoothstep(5.0, 61.0, bottom);
    COLOR = vec4(painted.rgb, painted.a * mask);
}
