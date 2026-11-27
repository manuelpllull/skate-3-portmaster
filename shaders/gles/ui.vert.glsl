#version 100
// Generated from shaders/ui.vert.cg by tools/cg2gles.py. Do not edit.
precision highp float;

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

attribute vec2 aPosition;
attribute vec2 aTexcoord;
attribute vec4 aColor;
varying vec2 vTexcoord;
varying vec4 vColor;
uniform vec2 screen;
void main() {
	gl_Position = vec4(aPosition.x / screen.x * 2.0 - 1.0,
	                     1.0 - aPosition.y / screen.y * 2.0, 0.0, 1.0);
	vTexcoord = aTexcoord;
	vColor = aColor;
}
