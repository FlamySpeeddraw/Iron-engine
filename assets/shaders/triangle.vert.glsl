#version 330 core

layout (location = 0) in vec3 aPosition;

uniform float uTime;
uniform vec2 uOffset;
uniform float uAspectRatio;

void main()
{
    float angle = uTime;

    float c = cos(angle);
    float s = sin(angle);

    mat2 rotation = mat2(c, s, -s, c);

    vec2 pos = rotation * aPosition.xy;
    pos += uOffset;
    pos.x /= uAspectRatio;

    gl_Position = vec4(pos, aPosition.z, 1.0);
}