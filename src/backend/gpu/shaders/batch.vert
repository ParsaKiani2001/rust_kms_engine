#version 300 es

precision highp float;

layout(location = 0) in vec4 a_rect;
layout(location = 1) in vec4 a_color;
layout(location = 2) in float a_radius;

uniform vec2 u_resolution;

out vec2 v_local;

flat out vec2 v_size;
flat out vec4 v_color;
flat out float v_radius;

const vec2 vertices[6] = vec2[6](
    vec2(0.0, 0.0),
    vec2(1.0, 0.0),
    vec2(0.0, 1.0),

    vec2(0.0, 1.0),
    vec2(1.0, 0.0),
    vec2(1.0, 1.0)
);

void main() {
    vec2 uv = vertices[gl_VertexID];

    v_local = uv * a_rect.zw;

    v_size = a_rect.zw;
    v_color = a_color;
    v_radius = a_radius;

    vec2 position = a_rect.xy + v_local;

    vec2 ndc =
        position / u_resolution * 2.0 - 1.0;

    gl_Position = vec4(
        ndc.x,
        -ndc.y,
        0.0,
        1.0
    );
}