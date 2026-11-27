#version 100
// Generated from shaders/icon.vert.cg by tools/cg2gles.py. Do not edit.
precision highp float;

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

attribute vec3 aPosition;
attribute vec2 aUv;
varying vec2 vUv;
uniform mat4 viewproj;
uniform mat4 model;
void main() {
	gl_Position = (viewproj * (model * vec4(aPosition, 1.0)));
	vUv = aUv;
}
