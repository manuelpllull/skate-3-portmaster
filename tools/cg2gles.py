#!/usr/bin/env python3
"""Converts the Vita's Cg shaders (shaders/*.cg) to GLSL ES 1.00 for the R36S / PortMaster build.

    python3 tools/cg2gles.py            # writes shaders/gles/<name>.glsl for every shaders/*.cg

The Cg here is regular: `void main(attributes, out varyings)` vertex shaders and
`float4 main(varyings) : COLOR` fragment shaders. The matrices are column-major GL data, which
vitaGL feeds to a Cg `float4x4`, so Cg's `mul(v, M)` is GLSL's `M * v`.
The renderer binds attributes by index and finds uniforms by name, so every name is kept.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "shaders"
OUT = SRC / "gles"

TYPES = [("float4x4", "mat4"), ("float2", "vec2"), ("float3", "vec3"), ("float4", "vec4")]

VERT_HEADER = """#version 100
// Generated from shaders/{name}.cg by tools/cg2gles.py. Do not edit.
precision highp float;
"""

FRAG_HEADER = """#version 100
// Generated from shaders/{name}.cg by tools/cg2gles.py. Do not edit.
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
"""

# Cg's saturate on every width the shaders use.
SATURATE = """float saturate(float x) { return clamp(x, 0.0, 1.0); }
vec2 saturate(vec2 x) { return clamp(x, 0.0, 1.0); }
vec3 saturate(vec3 x) { return clamp(x, 0.0, 1.0); }
vec4 saturate(vec4 x) { return clamp(x, 0.0, 1.0); }
"""


def strip_comments(text):
    return "\n".join(line.split("//")[0].rstrip() for line in text.splitlines())


def split_args(text):
    """Splits on top-level commas."""
    out, depth, cur = [], 0, ""
    for ch in text:
        if ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur)
    return [a.strip() for a in out]


def convert_mul(text):
    """mul(a, b) -> (b * a), innermost first, so nested calls resolve."""
    while True:
        m = None
        for m in re.finditer(r"\bmul\(", text):
            pass  # the last one: no `mul(` inside its arguments left to convert later
        if m is None:
            return text
        start = m.end()
        depth, i = 1, start
        while depth:
            depth += {"(": 1, ")": -1}.get(text[i], 0)
            i += 1
        args = split_args(text[start : i - 1])
        if len(args) != 2:
            sys.exit(f"mul with {len(args)} arguments: {text[m.start():i]}")
        a, b = args
        text = text[: m.start()] + f"({b} * {a})" + text[i:]


def convert_body(text):
    text = re.sub(r"(?<![\w.])(\d+\.\d*|\.\d+|\d+(?=[eE]))([eE][-+]?\d+)?f\b", lambda m: m.group(1) + (m.group(2) or ""), text)
    for cg, gl in TYPES:
        text = re.sub(rf"\b{cg}\b", gl, text)
    text = re.sub(r"\bfloat4x4\b", "mat4", text)
    text = re.sub(r"\(int\)(\w+(?:\.\w+)?)", r"int(\1)", text)
    text = re.sub(r"\btex2D\(", "texture2D(", text)
    text = re.sub(r"\blerp\(", "mix(", text)
    text = re.sub(r"\blinear\b", "lin4", text)
    return convert_mul(text)


def gl_type(cg):
    for a, b in TYPES:
        if cg == a:
            return b
    return cg


def convert_vertex(name, text):
    m = re.search(r"void main\((.*?)\)\s*\{", text, re.S)
    params = split_args(m.group(1))
    decls = []
    for p in params:
        p = re.sub(r"\s*:\s*\w+\s*$", "", p)  # the semantic
        if "gl_Position" in p:
            continue
        if re.search(r"\bout\b", p):
            kind, ident = re.sub(r"\bout\b\s*", "", p).split()
            decls.append(f"varying {gl_type(kind)} {ident};")
        else:
            kind, ident = p.split()
            decls.append(f"attribute {gl_type(kind)} {ident};")
    head = text[: m.start()]
    body = text[m.end() :]
    return head, decls, "void main() {" + body


def convert_fragment(name, text):
    m = re.search(r"float4 main\((.*?)\)\s*:\s*COLOR\s*\{", text, re.S)
    decls = []
    for p in split_args(m.group(1)):
        p = re.sub(r"\s*:\s*\w+\s*$", "", p)
        kind, ident = p.split()
        decls.append(f"varying {gl_type(kind)} {ident};")
    head = text[: m.start()]
    body = text[m.end() :]
    return head, decls, "vec4 shade() {" + body + "\nvoid main() { gl_FragColor = shade(); }"


def convert(path):
    stage = "vert" if ".vert." in path.name else "frag"
    name = path.name[: -len(".cg")]
    text = strip_comments(path.read_text())
    head, decls, main = (convert_vertex if stage == "vert" else convert_fragment)(name, text)
    parts = [(VERT_HEADER if stage == "vert" else FRAG_HEADER).format(name=name), SATURATE]
    parts += ["\n".join(decls), convert_body(head).strip(), convert_body(main).strip()]
    return name, "\n".join(p for p in parts if p).rstrip() + "\n"


def main():
    OUT.mkdir(exist_ok=True)
    for path in sorted(SRC.glob("*.cg")):
        name, glsl = convert(path)
        (OUT / f"{name}.glsl").write_text(glsl, newline="\n")
    print(f"{len(list(SRC.glob('*.cg')))} shaders -> {OUT}")


if __name__ == "__main__":
    main()
