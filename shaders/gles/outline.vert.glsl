#version 100
// Generated from shaders/outline.vert.cg by tools/cg2gles.py. Do not edit.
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
uniform vec2 offset;
void main() {
	vec4 p = (viewproj * (model * vec4(aPosition, 1.0)));
	gl_Position = vec4(p.xy + offset * p.w, p.zw);
	vUv = aUv;
}
