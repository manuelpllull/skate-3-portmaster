#version 100
// Generated from shaders/dissolve.vert.cg by tools/cg2gles.py. Do not edit.
precision highp float;

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

attribute vec2 aPosition;
attribute vec2 aTexcoord;
varying vec2 vTexcoord;
void main() {
	gl_Position = vec4(aPosition, 0.0, 1.0);
	vTexcoord = aTexcoord;
}
