#version 100
// Generated from shaders/park_mask.frag.cg by tools/cg2gles.py. Do not edit.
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
varying vec2 vLightmapUv;
varying vec2 vFog;
uniform sampler2D albedo;
uniform sampler2D lightmap;
uniform vec4 tint;
uniform float scale;
uniform vec3 horizon;
uniform float cutoff;



uniform vec4 grade[6];
vec3 graded(vec3 c, float w) {
	vec4 x = vec4(c, 1.0);
	vec3 n = vec3(dot(grade[0], x), dot(grade[1], x), dot(grade[2], x));
	vec3 f = vec3(dot(grade[3], x), dot(grade[4], x), dot(grade[5], x));
	return mix(n, f, w);
}
vec4 shade() {
	vec4 a = texture2D(albedo, vUv) * tint;
	if (a.a < cutoff)
		discard;
	vec3 lm = texture2D(lightmap, vLightmapUv).rgb;
	vec3 x = lm * lm * a.rgb * a.rgb * scale;
	vec3 t = saturate(1.0 - x);
	vec3 tm = max(x * 0.25 + 0.75, 1.0) - t * t;
	vec3 c = saturate(sqrt(max(tm * 0.5, 0.0)) * 1.41);
	return vec4(graded(mix(horizon, c, vFog.x), vFog.y), 1.0);
}
void main() { gl_FragColor = shade(); }
