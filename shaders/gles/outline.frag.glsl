#version 100
// Generated from shaders/outline.frag.cg by tools/cg2gles.py. Do not edit.
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

varying vec2 vUv;
uniform sampler2D albedo;
uniform vec4 colour;
uniform float cutoff;
vec4 shade() {
	if (texture2D(albedo, vUv).a < cutoff)
		discard;
	return colour;
}
void main() { gl_FragColor = shade(); }
