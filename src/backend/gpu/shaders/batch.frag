#version 300 es

precision highp float;

in vec2 v_local;

flat in vec2 v_size;
flat in vec4 v_color;
flat in float v_radius;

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
    vec2 half_size = v_size * 0.5;
    vec2 point = v_local - half_size;

    float radius = clamp(
        v_radius,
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
        v_color.rgb,
        v_color.a * coverage
    );
}
