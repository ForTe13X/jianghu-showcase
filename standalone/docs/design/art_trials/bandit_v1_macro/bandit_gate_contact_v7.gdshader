shader_type canvas_item;
render_mode blend_mix;

// Preserve the exact approved painting crop above the mask; feather only the
// generated extension into the existing forest floor and continuous road.
void fragment() {
    vec4 pixel = texture(TEXTURE, UV);
    vec2 p = UV * vec2(256.0, 256.0);
    float extension = smoothstep(112.0, 132.0, p.y);
    float sides = smoothstep(20.0, 88.0, p.x) * smoothstep(20.0, 88.0, 256.0 - p.x);
    float bottom = 1.0 - smoothstep(152.0, 216.0, p.y);
    pixel.a *= mix(1.0, sides * bottom, extension);
    COLOR = pixel;
}
