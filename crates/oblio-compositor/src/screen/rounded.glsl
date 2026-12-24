// How much of this pixel is inside a box with round corners, from 0 to 1. The box: left, first row, width, height.
float inside(vec4 box, float radius) {
    vec2 middle = box.zw / 2.0;
    vec2 away = abs(gl_FragCoord.xy - box.xy - middle) - middle + radius;
    float distance = length(max(away, 0.0)) + min(max(away.x, away.y), 0.0) - radius;
    return clamp(0.5 - distance, 0.0, 1.0);
}
