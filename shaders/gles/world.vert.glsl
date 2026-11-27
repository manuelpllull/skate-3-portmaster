#version 100
// Generated from shaders/world.vert.cg by tools/cg2gles.py. Do not edit.
precision highp float;

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

attribute vec3 aPosition;
attribute vec4 aColor;
varying vec4 vColor;
varying vec2 vFog;
uniform mat4 viewproj;
uniform vec3 eye;
uniform vec2 fog;
uniform vec2 gradeDepth;
void main() {
	gl_Position = (viewproj * vec4(aPosition, 1.0));
	vColor = aColor;
	float d = distance(aPosition, eye);
	vFog = vec2(saturate((fog.y - d) / (fog.y - fog.x)), saturate((gl_Position.w - gradeDepth.x) * gradeDepth.y));
}
