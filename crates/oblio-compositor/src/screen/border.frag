// The border: what's inside the outer box, but not inside the inner one.
precision highp float;

uniform float alpha;
uniform vec4 color;
uniform vec4 outer;
uniform vec4 inner;
uniform float outer_radius;
uniform float inner_radius;

//_ROUNDED_

void main() {
    // Where a round corner covers only a part of a pixel, the border goes under it, so nothing behind shines through.
    float ring = inside(inner, inner_radius) > 0.999 ? 0.0 : inside(outer, outer_radius);
    gl_FragColor = vec4(color.rgb, 1.0) * color.a * ring * alpha;
}
