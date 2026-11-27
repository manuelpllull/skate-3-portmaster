#version 100
// Generated from shaders/dissolve.frag.cg by tools/cg2gles.py. Do not edit.
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

varying vec2 vTexcoord;
uniform sampler2D noise;
uniform vec4 scroll;
uniform vec4 firstWeights;
uniform vec4 secondWeights;
uniform float fade;
vec4 shade() {
	vec4 a = texture2D(noise, vTexcoord * vec2(10.0, 5.625) + scroll.xy);
	vec4 b = texture2D(noise, vTexcoord * vec2(11.0, 6.625) + scroll.zw);
	float v = clamp(2.0 * (dot(a, firstWeights) + dot(b, secondWeights)) - 2.0, 0.0, 1.0);
	return vec4(v, v, v, fade);
}
void main() { gl_FragColor = shade(); }
