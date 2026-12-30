#version 300 es

precision highp float;

uniform vec4 u_rect;
uniform vec2 u_resolution;

out vec2 v_local;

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

    v_local = uv * u_rect.zw;

    vec2 position = u_rect.xy + v_local;

    vec2 ndc =
        position / u_resolution * 2.0 - 1.0;

    gl_Position = vec4(
        ndc.x,
        -ndc.y,
        0.0,
        1.0
    );
}