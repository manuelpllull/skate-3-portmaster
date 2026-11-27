#version 100
// Generated from shaders/skin_hair.vert.cg by tools/cg2gles.py. Do not edit.
precision highp float;

float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }

attribute vec3 aPosition;
attribute vec3 aNormal;
attribute vec2 aTexcoord;
attribute vec4 aJoints;
attribute vec4 aWeights;
attribute vec2 aTexcoord1;
varying vec2 vTexcoord;
varying vec2 vTexcoord1;
varying vec4 vColor;
uniform mat4 viewproj;
uniform mat4 bones[40];
uniform vec3 lightDir;
uniform vec2 light;
uniform vec2 gradeDepth;


uniform vec4 rows[9];
uniform vec4 mode;
uniform vec3 sh[9];
uniform vec3 eye;


vec3 retailLight(vec3 n, vec3 world) {
	vec3 vd = normalize(eye - world);
	float ndl = dot(n, lightDir);
	if (mode.y > 0.5) {
		float fres = pow(1.0 - saturate(dot(n, vd)), max(rows[2].w, 1.0));
		vec3 hl = rows[1].rgb * (saturate(ndl * 0.75 + 0.25) + rows[5].w * 0.25) + rows[6].rgb * fres * saturate(ndl * 1.75 + 0.25);
		return hl * 0.5;
	}
	vec3 v = n * rows[7].y;
	vec3 irr = saturate(sh[0] + v.x * sh[1] + v.y * sh[2] + v.z * sh[3] + v.x * v.z * sh[4] + v.z * v.y * sh[5]
		+ v.y * v.x * sh[6] + (3.0 * v.z * v.z - 1.0) * sh[7] + (v.x * v.x - v.y * v.y) * sh[8]);
	vec3 lit = rows[1].rgb * saturate(ndl) + irr * rows[5].w;
	float fb = 1.0 - saturate(dot(n, vd));
	float rfres = pow(max(fb, 1e-6), rows[0].z);
	vec3 rd = normalize(lightDir * vec3(-1.0, 0.2, -1.0) - vd);
	lit += saturate(rfres * saturate(dot(n, rd))) * rows[6].rgb;
	return lit * 0.5;
}
void main() {
	vec4 p = vec4(aPosition, 1.0);
	vec4 n = vec4(aNormal, 0.0);
	mat4 b0 = bones[int(aJoints.x)];
	mat4 b1 = bones[int(aJoints.y)];
	mat4 b2 = bones[int(aJoints.z)];
	mat4 b3 = bones[int(aJoints.w)];
	vec4 world = (b0 * p) * aWeights.x + (b1 * p) * aWeights.y
	             + (b2 * p) * aWeights.z + (b3 * p) * aWeights.w;
	vec3 normal = ((b0 * n) * aWeights.x + (b1 * n) * aWeights.y
	               + (b2 * n) * aWeights.z + (b3 * n) * aWeights.w).xyz;
	gl_Position = (viewproj * vec4(world.xyz, 1.0));
	float lit = light.x + light.y * max(dot(normalize(normal), lightDir), 0.0);
	vec3 l = mode.x > 0.5 ? retailLight(normalize(normal), world.xyz) : vec3(lit, lit, lit);

	vColor = vec4(l, saturate((gl_Position.w - gradeDepth.x) * gradeDepth.y));
	vTexcoord = aTexcoord;
	vTexcoord1 = aTexcoord1;
}
