#version 330 core
in vec3 position;
in vec3 color;
uniform float scale;
out vec3 vColor;

void main() {
    gl_Position = vec4(position * scale, 1.0);
    vColor = color;
}