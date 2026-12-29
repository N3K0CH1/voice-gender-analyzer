in vec2 v_uv;
out vec4 fragColor;

uniform float u_time;
uniform float u_dark;
uniform float u_hc;
uniform float u_record;
uniform float u_alert;
uniform float u_aspect;
uniform float u_goal_mode; // 0=none, 1=female, 2=male, 3=nonbinary
uniform vec2 u_goal_band;  // (low_norm, high_norm) in 0..1
uniform float u_samples[64]; // 0..1 pitch norm, <0 = unvoiced gap

float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

vec4 overW(vec4 dst, vec3 rgb, float a) {
    a = clamp(a, 0.0, 1.0);
    return vec4(rgb * a + dst.rgb * (1.0 - a), a + dst.a * (1.0 - a));
}

// Catmull-Rom interpolation that cleanly returns < 0.0 across unvoiced gaps
float samplePitchCubic(float x) {
    float idx = clamp(x, 0.0, 1.0) * 63.0;
    int i1 = int(floor(idx));
    int i2 = min(i1 + 1, 63);
    float y1 = u_samples[i1];
    float y2 = u_samples[i2];
    if (y1 < 0.0 || y2 < 0.0) {
        return -1.0;
    }
    int i0 = max(i1 - 1, 0);
    int i3 = min(i1 + 2, 63);
    float y0 = u_samples[i0] >= 0.0 ? u_samples[i0] : y1;
    float y3 = u_samples[i3] >= 0.0 ? u_samples[i3] : y2;
    float t = fract(idx);
    float t2 = t * t;
    float t3 = t2 * t;
    float v = 0.5 * ((2.0 * y1)
        + (-y0 + y2) * t
        + (2.0 * y0 - 5.0 * y1 + 4.0 * y2 - y3) * t2
        + (-y0 + 3.0 * y1 - 3.0 * y2 + y3) * t3);
    return clamp(v, 0.0, 1.0);
}

vec3 pitchHeightColor(float yNorm, float dMix) {
    vec3 lowC = mix(vec3(0.145, 0.388, 0.922), vec3(0.376, 0.647, 0.980), dMix);
    vec3 midC = mix(vec3(0.486, 0.227, 0.929), vec3(0.655, 0.545, 0.980), dMix);
    vec3 hiC  = mix(vec3(0.859, 0.153, 0.467), vec3(0.957, 0.447, 0.714), dMix);
    return yNorm <= 0.48
        ? mix(lowC, midC, yNorm / 0.48)
        : mix(midC, hiC, (yNorm - 0.48) / 0.52);
}

void main() {
    vec2 uv = v_uv;
    float padX = 0.032;
    float padRight = 0.072; // Clear space for crisp right-edge Slint 90/165/260 Hz markers + lead beacon
    float plotW = 1.0 - padX - padRight;
    float padBot = 0.10;
    float padTop = 0.12;
    float plotH = 1.0 - padBot - padTop;
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));
    bool isHc = u_hc > 0.5;

    vec4 acc = vec4(0.0);
    vec3 gold = isHc
        ? mix(vec3(0.443, 0.247, 0.071), vec3(1.0, 0.839, 0.400), dMix)
        : mix(vec3(0.561, 0.373, 0.0), vec3(0.961, 0.725, 0.259), dMix);
    vec3 emerald = isHc
        ? mix(vec3(0.024, 0.306, 0.231), vec3(0.400, 0.941, 0.714), dMix)
        : mix(vec3(0.016, 0.471, 0.341), vec3(0.204, 0.827, 0.600), dMix);

    // 1. Shaded Voice Goal Target Pitch Band
    float bandLo = padBot + clamp(u_goal_band.x, 0.0, 1.0) * plotH;
    float bandHi = padBot + clamp(u_goal_band.y, 0.0, 1.0) * plotH;
    vec3 bandCol = emerald;
    if (u_goal_mode > 0.5 && u_goal_mode < 1.5) {
        bandCol = isHc
            ? mix(vec3(0.514, 0.094, 0.263), vec3(1.0, 0.580, 0.808), dMix)
            : mix(vec3(0.745, 0.094, 0.392), vec3(0.957, 0.447, 0.714), dMix);
    } else if (u_goal_mode > 1.5 && u_goal_mode < 2.5) {
        bandCol = isHc
            ? mix(vec3(0.114, 0.251, 0.686), vec3(0.502, 0.800, 1.0), dMix)
            : mix(vec3(0.114, 0.361, 0.839), vec3(0.376, 0.647, 0.980), dMix);
    } else if (u_goal_mode > 2.5) {
        bandCol = isHc
            ? mix(vec3(0.357, 0.129, 0.714), vec3(0.796, 0.698, 1.0), dMix)
            : mix(vec3(0.486, 0.227, 0.929), vec3(0.655, 0.545, 0.980), dMix);
    }
    if (u_record > 0.05) {
        bandCol = mix(bandCol, gold, u_record * 0.75);
    }
    if (uv.y >= bandLo && uv.y <= bandHi) {
        acc = overW(acc, bandCol, isHc ? 0.16 : mix(0.11, 0.14, dMix));
    }
    float dash = step(0.42, fract(uv.x * 54.0));
    float bLineLo = invStep(isHc ? 0.018 : 0.012, 0.002, abs(uv.y - bandLo)) * dash;
    float bLineHi = invStep(isHc ? 0.018 : 0.012, 0.002, abs(uv.y - bandHi)) * dash;
    acc = overW(acc, bandCol, max(bLineLo, bLineHi) * (isHc ? 0.90 : mix(0.38, 0.45, dMix)));

    // 2. Subtle horizontal instrument gridlines aligned to 90 / 165 / 260 Hz (70..320 Hz scale)
    float guideFracs[3];
    guideFracs[0] = 0.08;
    guideFracs[1] = 0.38;
    guideFracs[2] = 0.76;
    for (int g = 0; g < 3; g++) {
        float gy = padBot + plotH * guideFracs[g];
        float gDash = step(0.55, fract(uv.x * 38.0));
        float gln = invStep(0.009, 0.001, abs(uv.y - gy)) * gDash;
        vec3 gCol = isHc
            ? mix(vec3(0.15, 0.18, 0.24), vec3(0.75, 0.80, 0.90), dMix)
            : mix(vec3(0.24, 0.28, 0.38), vec3(0.85, 0.90, 1.0), dMix);
        acc = overW(acc, gCol, gln * (isHc ? 0.42 : mix(0.09, 0.08, dMix)));
    }

    // 3. Catmull-Rom glowing live pitch curve with silky unvoiced gap taper
    float sx = clamp((uv.x - padX) / plotW, 0.0, 1.0);
    float pVal = samplePitchCubic(sx);
    if (pVal >= 0.0 && uv.x >= padX && uv.x <= padX + plotW) {
        float idxF = sx * 63.0;
        int i1 = int(floor(idxF));
        int i2 = min(i1 + 1, 63);
        float frac = fract(idxF);
        float gapFade = 1.0;
        if (i1 > 0 && u_samples[i1 - 1] < 0.0) {
            gapFade = min(gapFade, smoothstep(0.0, 0.85, frac));
        }
        if (i2 < 63 && u_samples[i2 + 1] < 0.0) {
            gapFade = min(gapFade, invStep(1.0, 0.15, frac));
        }

        float curveY = padBot + pVal * plotH;
        vec3 strokeCol = isHc
            ? mix(vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0), dMix)
            : pitchHeightColor(pVal, dMix);
        if (u_alert > 0.05 && u_record <= 0.05) {
            vec3 aCol = isHc
                ? mix(vec3(0.533, 0.075, 0.216), vec3(1.0, 0.549, 0.620), dMix)
                : vec3(0.961, 0.263, 0.380);
            strokeCol = mix(strokeCol, aCol, isHc ? 0.90 : u_alert * 0.65);
        }
        if (u_record > 0.05) {
            strokeCol = mix(strokeCol, gold, isHc ? 0.85 : u_record * mix(0.28, 0.45, dMix));
        }

        float dy = abs(uv.y - curveY);
        if (isHc) {
            float line = invStep(0.032, 0.008, dy) * gapFade;
            acc = overW(acc, strokeCol, line);
        } else {
            // Translucent area wash below curve (strictly edge0 < edge1)
            if (uv.y >= padBot && uv.y <= curveY) {
                float vGrad = smoothstep(padBot, max(curveY, padBot + 0.001), uv.y);
                float shimmer = 0.88 + 0.12 * sin(uv.x * 16.0 - u_time * 3.5);
                float fillA = pow(max(vGrad, 0.0), 1.7) * mix(0.16, 0.30, dMix) * shimmer * gapFade;
                acc = overW(acc, strokeCol, fillA);
            }

            float halo = exp(-dy * dy * 380.0) * mix(0.20, 0.46, dMix) * gapFade;
            float line = invStep(0.026, 0.006, dy) * gapFade;
            vec4 haloDark = vec4(acc.rgb + strokeCol * halo, max(acc.a, halo * 0.82));
            vec4 haloLight = overW(acc, strokeCol, halo * 0.62);
            acc = mix(haloLight, haloDark, dMix);
            acc = overW(acc, mix(strokeCol, vec3(1.0), mix(0.08, 0.32, dMix)), line);
        }
    }

    // Apply horizontal edge vignette to grid/band/curve BEFORE painting the lead beacon dot
    float edgeFade = smoothstep(0.0, 0.045, uv.x) * invStep(1.0, 0.96, uv.x);
    acc *= edgeFade;

    // 4. Live lead beacon dot on the rightmost voiced sample (uses real display aspect so dot stays circular!)
    float lastVal = -1.0;
    float lastIdx = 63.0;
    for (int i = 63; i >= 0; i--) {
        if (u_samples[i] >= 0.0) {
            lastVal = u_samples[i];
            lastIdx = float(i);
            break;
        }
    }
    if (lastVal >= 0.0) {
        float asp = clamp(u_aspect, 2.5, 14.0);
        vec2 tip = vec2(padX + (lastIdx / 63.0) * plotW, padBot + lastVal * plotH);
        vec2 dTip = (uv - tip) * vec2(asp, 1.0);
        float rTip = length(dTip);
        if (isHc) {
            float tipRim = invStep(0.080, 0.048, rTip);
            float tipDot = invStep(0.056, 0.024, rTip);
            vec3 tipInk = mix(vec3(0.0), vec3(1.0), dMix);
            vec3 tipCol = u_record > 0.05 ? gold : bandCol;
            acc = overW(acc, tipInk, tipRim);
            acc = overW(acc, tipCol, tipDot);
        } else {
            float tipHalo = exp(-rTip * rTip * 20.0) * mix(0.32, 0.74, dMix);
            float tipDot = invStep(0.064, 0.022, rTip);
            vec3 tipCol = u_record > 0.05 ? gold : pitchHeightColor(lastVal, dMix);
            vec4 tipDark = vec4(acc.rgb + tipCol * tipHalo, max(acc.a, tipHalo * 0.72));
            vec4 tipLight = overW(acc, tipCol, tipHalo * 0.64);
            acc = mix(tipLight, tipDark, dMix);
            acc = overW(acc, mix(tipCol, vec3(1.0), 0.50), tipDot);
        }
    }

    float outA = clamp(acc.a, 0.0, 1.0);
    vec3 emptyRgb = mix(vec3(0.96, 0.95, 0.93), vec3(0.03, 0.04, 0.06), dMix);
    vec3 outRgb = outA > 0.0005 ? clamp(acc.rgb / outA, 0.0, 1.0) : emptyRgb;
    fragColor = vec4(outRgb, outA);
}
