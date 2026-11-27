#version 100
// Generated from shaders/car.frag.cg by tools/cg2gles.py. Do not edit.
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



uniform vec4 grade[6];
vec3 graded(vec3 c, float w) {
	vec4 x = vec4(c, 1.0);
	vec3 n = vec3(dot(grade[0], x), dot(grade[1], x), dot(grade[2], x));
	vec3 f = vec3(dot(grade[3], x), dot(grade[4], x), dot(grade[5], x));
	return mix(n, f, w);
}
vec4 shade() {
	vec4 c = texture2D(tex, vTexcoord) * tint;
	vec3 lin = c.rgb * c.rgb;
	if (lin.g < 0.001225)
		lin = lin.r * red.rgb + lin.b * blue.rgb;
	return vec4(graded(sqrt(lin) * vColor.rgb, vColor.a), 1.0);
}
void main() { gl_FragColor = shade(); }
