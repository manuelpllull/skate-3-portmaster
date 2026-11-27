#version 100
// Generated from shaders/skin_decal.frag.cg by tools/cg2gles.py. Do not edit.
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
varying vec2 vTexcoord1;
varying vec4 vColor;
uniform sampler2D tex;
uniform sampler2D decal;
uniform vec4 tint;
uniform vec3 decalU;
uniform vec3 decalV;
uniform float decalMode;

uniform vec4 grade[6];
vec3 graded(vec3 c, float w) {
	vec4 x = vec4(c, 1.0);
	vec3 n = vec3(dot(grade[0], x), dot(grade[1], x), dot(grade[2], x));
	vec3 f = vec3(dot(grade[3], x), dot(grade[4], x), dot(grade[5], x));
	return mix(n, f, w);
}

uniform vec2 tone;
vec3 shaded(vec3 albedo, vec3 light) {
	if (tone.y < 0.5)
		return albedo * light;
	vec3 x = albedo * albedo * light * tone.x;
	vec3 t = saturate(1.0 - x);
	vec3 tm = max(x * 0.25 + 0.75, 1.0) - t * t;
	return saturate(sqrt(max(tm * 0.5, 0.0)) * 1.41);
}
vec4 shade() {
	vec4 c = texture2D(tex, vTexcoord) * tint;
	vec3 uv = vec3(vTexcoord1, 1.0);
	vec2 d = vec2(dot(uv, decalU), dot(uv, decalV));
	vec4 t = texture2D(decal, d);
	float inside = step(0.0, d.x) * step(d.x, 1.0) * step(0.0, d.y) * step(d.y, 1.0);
	float cover = t.a * inside;
	vec3 tattoo = c.rgb * (1.0 + (t.rgb - 1.0) * cover);
	vec3 logo = mix(c.rgb, t.rgb, cover);
	c.rgb = mix(tattoo, logo, decalMode);
	return vec4(graded(shaded(c.rgb, vColor.rgb), vColor.a), 1.0);
}
void main() { gl_FragColor = shade(); }
