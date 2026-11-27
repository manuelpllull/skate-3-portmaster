#version 100
// Generated from shaders/apt.frag.cg by tools/cg2gles.py. Do not edit.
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
uniform sampler2D atlas;
uniform vec4 colorMultiply;
uniform vec4 colorAdd;
vec4 shade() {
	vec4 t = texture2D(atlas, vTexcoord);
	vec4 lin4 = vec4(pow(t.rgb, vec3(2.2, 2.2, 2.2)), t.a);
	vec4 c = clamp(lin4 * colorMultiply + colorAdd, 0.0, 1.0);
	return vec4(pow(c.rgb, vec3(0.45454545, 0.45454545, 0.45454545)), c.a);
}
void main() { gl_FragColor = shade(); }
