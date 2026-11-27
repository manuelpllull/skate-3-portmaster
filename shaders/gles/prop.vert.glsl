#version 100
// Generated from shaders/prop.vert.cg by tools/cg2gles.py. Do not edit.
precision highp float;

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

attribute vec3 aPosition;
attribute vec2 aUv;
attribute vec2 aLightmapUv;
varying vec2 vUv;
varying vec2 vLightmapUv;
varying vec2 vFog;
uniform mat4 viewproj;
uniform mat4 model;
uniform vec3 eye;
uniform vec2 fog;
uniform vec2 gradeDepth;
void main() {
	vec4 world = (model * vec4(aPosition, 1.0));
	gl_Position = (viewproj * world);
	vUv = aUv;
	vLightmapUv = aLightmapUv;
	vFog = vec2(saturate((fog.y - distance(world.xyz, eye)) / (fog.y - fog.x)), saturate((gl_Position.w - gradeDepth.x) * gradeDepth.y));
}
