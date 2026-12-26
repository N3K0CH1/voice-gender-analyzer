in vec2 v_uv;
out vec4 fragColor;

uniform vec2 u_res;
uniform float u_time;
uniform float u_dark;

// Dead-center Champagne Gold Breakthrough Dual Refraction Shockwave + 32 Star Sparks
uniform float u_shock_p; // <0 inactive, 0..1 active
uniform vec2 u_shock_origin;
uniform float u_shock_gold;

// 4-Point Star Supernova Comet Arc (Vocal Core -> ✦ Voice Journey Rail Icon)
uniform float u_sup_p; // <0 inactive, 0..1 active
uniform vec2 u_sup_from;
uniform vec2 u_sup_to;
uniform vec3 u_sup_rgb;

// Magnetic Audio-Drop Portal Dust
uniform float u_drag;
uniform vec2 u_cursor;

float sq(float x) { return x * x; }
float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

vec2 quadBezier(vec2 a, vec2 c, vec2 b, float t) {
    float u = 1.0 - t;
    return u * u * a + 2.0 * u * t * c + t * t * b;
}

float hash11(float n) {
    return fract(sin(n * 127.1) * 43758.5453123);
}

vec4 overlayAccum(vec4 acc, vec3 darkRgb, vec3 lightRgb, float a, float dMix) {
    a = clamp(a, 0.0, 1.0);
    vec4 darkOut = vec4(acc.rgb + darkRgb * a, max(acc.a, a * 0.92));
    vec4 lightOut = vec4(lightRgb * a + acc.rgb * (1.0 - a), a + acc.a * (1.0 - a));
    return mix(lightOut, darkOut, dMix);
}

void main() {
    vec2 uv = vec2(v_uv.x, 1.0 - v_uv.y);
    float aspect = u_res.x / max(u_res.y, 1.0);
    vec2 asp = vec2(aspect, 1.0);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    vec4 acc = vec4(0.0);

    // 1. 4-Point Star Supernova Comet Arc (Vocal Core -> Voice Journey ✦ Rail Icon)
    if (u_sup_p >= 0.0 && u_sup_p <= 1.0) {
        float t = u_sup_p;
        float et = t < 0.5 ? 4.0 * t * t * t : 1.0 - pow(max(-2.0 * t + 2.0, 0.0), 3.0) * 0.5;
        // Sweep cleanly outward to the right-and-down when arcing from top-left Horizon Core to left rail ✦
        vec2 ctrl = u_sup_from.x < 0.26
            ? vec2(u_sup_from.x + 0.12, mix(u_sup_from.y, u_sup_to.y, 0.58))
            : vec2(mix(u_sup_from.x, u_sup_to.x, 0.48), min(u_sup_from.y, u_sup_to.y) - 0.15);
        float fadeEnd = 1.0 - smoothstep(0.86, 1.0, t);

        vec3 orchidDark = vec3(0.910, 0.475, 0.976);
        vec3 orchidLight = vec3(0.620, 0.110, 0.720);
        vec3 supLight = clamp(u_sup_rgb * 0.64, 0.0, 1.0);
        for (int s = 0; s < 18; s++) {
            float frac = float(s) / 18.0;
            float st = clamp(et - frac * 0.24, 0.0, 1.0);
            vec2 pt = quadBezier(u_sup_from, ctrl, u_sup_to, st);
            float d = length((uv - pt) * asp);
            float decay = pow(1.0 - frac, 1.45);
            float rad = 0.015 * (0.28 + 0.72 * decay);
            float glow = exp(-d * d / (rad * rad)) * decay * fadeEnd;
            vec3 tailDark = mix(mix(u_sup_rgb, orchidDark, frac * 0.85), vec3(1.0), 0.68 * decay);
            vec3 tailLight = mix(supLight, orchidLight, frac * 0.85);
            acc = overlayAccum(acc, tailDark, tailLight, glow * 0.92, dMix);
        }

        // Razor-sharp 4-point star flare on comet head
        vec2 headPt = quadBezier(u_sup_from, ctrl, u_sup_to, et);
        vec2 hd = (uv - headPt) * asp;
        float hdist = length(hd);
        float headCore = exp(-hdist * hdist / 0.00014) * fadeEnd;
        float spX = exp(-abs(hd.y) / 0.0024) * exp(-abs(hd.x) / 0.058);
        float spY = exp(-abs(hd.x) / 0.0024) * exp(-abs(hd.y) / 0.058);
        float flare = (spX + spY) * 0.95 * fadeEnd;
        acc = overlayAccum(
            acc,
            vec3(1.0, 0.98, 0.90),
            mix(supLight, vec3(0.06, 0.16, 0.44), 0.45),
            clamp(headCore + flare * 0.88, 0.0, 1.0),
            dMix
        );

        if (t < 0.28) {
            float ft = t / 0.28;
            float d0 = length((uv - u_sup_from) * asp);
            float ring0 = exp(-sq((d0 - ft * 0.11) * 72.0)) * (1.0 - ft);
            acc = overlayAccum(acc, vec3(1.0, 0.98, 1.0), supLight, ring0 * 0.90, dMix);
        }
        if (t > 0.72) {
            float ft = (t - 0.72) / 0.28;
            float d1 = length((uv - u_sup_to) * asp);
            float ring1 = exp(-sq((d1 - ft * 0.085) * 85.0)) * (1.0 - ft);
            acc = overlayAccum(
                acc,
                mix(u_sup_rgb, vec3(1.0), 0.6),
                mix(supLight, orchidLight, 0.5),
                ring1 * 0.94,
                dMix
            );
        }
    }

    // 2. Dead-Center Champagne Gold Breakthrough Dual Refraction Shockwave + 32 Star Sparks
    if (u_shock_p >= 0.0 && u_shock_p <= 1.0) {
        float t = u_shock_p;
        vec3 baseDark = u_shock_gold > 0.5 ? vec3(0.961, 0.725, 0.259) : vec3(0.957, 0.447, 0.714);
        vec3 hiDark   = u_shock_gold > 0.5 ? vec3(1.0, 0.955, 0.76)    : vec3(1.0, 0.88, 0.96);
        vec3 baseLight = u_shock_gold > 0.5 ? vec3(0.745, 0.470, 0.045) : vec3(0.753, 0.149, 0.520);
        vec3 hiLight   = u_shock_gold > 0.5 ? vec3(0.880, 0.590, 0.085) : vec3(0.88, 0.28, 0.62);

        float d = length((uv - u_shock_origin) * asp);
        float fade = pow(max(1.0 - t, 0.0), 1.15);
        float edgeVignette = smoothstep(0.0, 0.04, uv.x) * invStep(1.0, 0.96, uv.x)
                           * smoothstep(0.0, 0.04, uv.y) * invStep(1.0, 0.96, uv.y);
        float ringR = 0.06 + t * 0.74;
        float shockMain = exp(-sq((d - ringR) * 102.0)) * fade * edgeVignette;
        float shockInner = exp(-sq((d - ringR * 0.84) * 150.0)) * fade * 0.44 * edgeVignette;
        float shockGlow = exp(-sq((d - ringR) * 36.0)) * fade * 0.095 * edgeVignette;
        acc = overlayAccum(acc, baseDark, baseLight, shockGlow, dMix);
        acc = overlayAccum(acc, hiDark, hiLight, clamp(shockMain * 0.88 + shockInner * 0.60, 0.0, 1.0), dMix);

        for (int i = 0; i < 32; i++) {
            float fi = float(i);
            float ang = (fi / 32.0) * 6.2831853 + hash11(fi) * 0.28;
            float spd = 0.12 + hash11(fi + 13.7) * 0.30;
            vec2 dir = vec2(cos(ang), sin(ang));
            vec2 pos = u_shock_origin + (dir * spd * (1.0 - pow(max(1.0 - t, 0.0), 2.1)) + vec2(0.0, t * t * 0.045)) / asp;
            vec2 sd = (uv - pos) * asp;
            float pd = length(sd);
            float sFade = 1.0 - smoothstep(0.50, 1.0, t);
            float pr = 0.0038 * (1.0 - t * 0.55);
            float spark = exp(-pd * pd / max(pr * pr, 0.000004)) * sFade;
            float glint = (exp(-abs(sd.y) / 0.0012) * exp(-abs(sd.x) / 0.014)
                         + exp(-abs(sd.x) / 0.0012) * exp(-abs(sd.y) / 0.014)) * 0.56 * sFade;
            bool isHi = (i % 3) == 0;
            acc = overlayAccum(
                acc,
                isHi ? hiDark : baseDark,
                isHi ? hiLight : baseLight,
                clamp(spark * 0.96 + glint * 0.85, 0.0, 1.0),
                dMix
            );
        }
    }

    // 3. Magnetic Audio-Drop Portal Dust Spiraling Toward Cursor
    if (u_drag > 0.02) {
        for (int i = 0; i < 16; i++) {
            float fi = float(i);
            float ang = (fi / 16.0) * 6.2831853 + u_time * 0.75;
            float pull = fract(u_time * 0.62 + fi * 0.17);
            float rad = mix(0.28, 0.02, pull);
            vec2 pos = u_cursor + vec2(cos(ang), sin(ang)) * rad / asp;
            float pd = length((uv - pos) * asp);
            float g = exp(-pd * pd / 0.00008) * u_drag * sin(pull * 3.14159);
            vec3 dCol = (i % 2) == 0 ? vec3(0.22, 0.85, 0.96) : vec3(0.957, 0.447, 0.714);
            vec3 lCol = (i % 2) == 0 ? vec3(0.03, 0.46, 0.66) : vec3(0.76, 0.14, 0.48);
            acc = overlayAccum(acc, dCol, lCol, g * 0.84, dMix);
        }
    }

    fragColor = vec4(clamp(acc.rgb, 0.0, 1.0), clamp(acc.a, 0.0, 1.0));
}
