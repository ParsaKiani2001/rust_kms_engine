#version 300 es

precision highp float;

in vec2 v_local;

uniform vec4 u_rect;
uniform vec4 u_color;
uniform float u_radius;

out vec4 fragColor;

float rounded_box_sdf(
    vec2 point,
    vec2 half_size,
    float radius
) {
    vec2 q =
        abs(point) - half_size + radius;

    return length(max(q, vec2(0.0)))
        + min(max(q.x, q.y), 0.0)
        - radius;
}

void main() {
    vec2 half_size = u_rect.zw * 0.5;

    vec2 point = v_local - half_size;

    float radius = clamp(
        u_radius,
        0.0,
        min(half_size.x, half_size.y)
    );

    float distance_to_edge =
        rounded_box_sdf(
            point,
            half_size,
            radius
        );

    float coverage =
        1.0 - smoothstep(
            -0.5,
            0.5,
            distance_to_edge
        );

    fragColor = vec4(
        u_color.rgb,
        u_color.a * coverage
    );
}