#version 100
// Generated from shaders/ped.frag.cg by tools/cg2gles.py. Do not edit.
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
varying vec4 vColor;
uniform sampler2D tex;
uniform vec4 tint;
uniform vec4 red;
uniform vec4 blue;
uniform float paint;
uniform float cutoff;
uniform float fade;



uniform vec4 grade[6];
vec3 graded(vec3 c, float w) {
	vec4 x = vec4(c, 1.0);
	vec3 n = vec3(dot(grade[0], x), dot(grade[1], x), dot(grade[2], x));
	vec3 f = vec3(dot(grade[3], x), dot(grade[4], x), dot(grade[5], x));
	return mix(n, f, w);
}
vec4 shade() {
	vec4 c = texture2D(tex, vTexcoord) * tint;
	if (c.a < cutoff)
		discard;
	vec3 rgb = c.rgb;
	if (paint > 0.5) {
		vec3 lin = rgb * rgb;
		if (lin.g < 0.001225)
			lin = lin.r * red.rgb + lin.b * blue.rgb;
		rgb = sqrt(lin);
	}
	return vec4(graded(rgb * vColor.rgb, vColor.a), fade);
}
void main() { gl_FragColor = shade(); }
