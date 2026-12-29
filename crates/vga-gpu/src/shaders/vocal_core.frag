in vec2 v_uv;
out vec4 fragColor;

uniform float u_time;
uniform float u_energy;
uniform float u_mood;     // 0.0 Female Orchid .. 0.5 Balanced Iris .. 1.0 Male Sapphire
uniform float u_mood_mix; // 0.0 idle .. 1.0 active vocal take / live mic
uniform float u_dark;
uniform float u_hc;
uniform float u_record;
uniform float u_in_goal;
uniform float u_goal_arc; // 0.15..0.95 bezel sweep span
uniform float u_live;
uniform float u_analyzing;
uniform float u_alert;
uniform float u_alert_ag;
uniform vec3 u_atmo_a;
uniform vec3 u_atmo_b;
uniform vec3 u_atmo_c;
uniform int u_sat_count;
uniform vec4 u_sat_pos[5]; // xyz = 3D orbit pos, w = radius
uniform vec4 u_sat_col[5]; // rgb = semantic pillar color, w = 0.0 unmeasured / 0.5 measured / 1.0 highlighted
uniform float u_any_hover;

const float PI = 3.14159265359;
const float TAU = 6.28318530718;

float sq(float x) { return x * x; }
float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

vec3 aces(vec3 x) {
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

float gyroidField(vec3 p, float t) {
    p *= 3.0;
    float g1 = dot(sin(p + t * 0.62), cos(p.yzx - t * 0.46));
    float g2 = dot(sin(p * 1.95 - t * 0.98), cos(p.zxy * 1.95 + t * 0.74));
    return (g1 * 0.62 + g2 * 0.38);
}

mat2 rot2(float a) {
    float c = cos(a), s = sin(a);
    return mat2(c, -s, s, c);
}

void vocalSpectrum(float energy, float mood, float moodMix, out vec3 cA, out vec3 cB, out vec3 cC) {
    cA = u_atmo_a;
    cB = u_atmo_b;
    cC = u_atmo_c;

    // Blend smoothly toward live speaker psychoacoustic spectrum when analyzed or live!
    vec3 fA = vec3(0.976, 0.549, 0.796); // luminous rose
    vec3 fB = vec3(0.910, 0.475, 0.976); // orchid
    vec3 fC = vec3(0.560, 0.440, 0.985); // iris depth

    vec3 bA = vec3(0.655, 0.545, 0.980); // balanced violet
    vec3 bB = vec3(0.388, 0.400, 0.945); // indigo
    vec3 bC = vec3(0.133, 0.827, 0.933); // prism cyan

    vec3 mA = vec3(0.376, 0.647, 0.980); // sapphire
    vec3 mB = vec3(0.133, 0.827, 0.933); // ice cyan
    vec3 mC = vec3(0.388, 0.400, 0.945); // deep cobalt

    vec3 vA = mood <= 0.5 ? mix(fA, bA, mood * 2.0) : mix(bA, mA, (mood - 0.5) * 2.0);
    vec3 vB = mood <= 0.5 ? mix(fB, bB, mood * 2.0) : mix(bB, mB, (mood - 0.5) * 2.0);
    vec3 vC = mood <= 0.5 ? mix(fC, bC, mood * 2.0) : mix(bC, mC, (mood - 0.5) * 2.0);

    float mBlend = clamp(moodMix, 0.0, 1.0) * 0.80;
    cA = mix(cA, vA, mBlend);
    cB = mix(cB, vB, mBlend);
    cC = mix(cC, vC, mBlend);

    float wake = smoothstep(0.0, 0.35, energy);
    cA = mix(mix(vec3(0.58, 0.72, 0.90), cA, 0.65), cA, wake);
}

// Premultiplied Porter-Duff "src over dst" — guarantees 0% dark halo fringe on Porcelain Light!
vec4 overPma(vec4 dst, vec3 srcRgb, float srcA) {
    srcA = clamp(srcA, 0.0, 1.0);
    return vec4(srcRgb * srcA + dst.rgb * (1.0 - srcA), srcA + dst.a * (1.0 - srcA));
}

vec4 glowBlend(vec4 dst, vec3 rgb, float strength, float dark) {
    strength = clamp(strength, 0.0, 1.0);
    float d = clamp(dark, 0.0, 1.0);
    vec4 darkOut = vec4(dst.rgb + rgb * strength, max(dst.a, strength * 0.85));
    vec4 lightOut = overPma(dst, rgb, strength * 0.72);
    return mix(lightOut, darkOut, d);
}

void drawSatellites(vec2 p, vec2 coreCenter, bool frontPass, inout vec4 acc) {
    for (int i = 0; i < 5; i++) {
        if (i >= u_sat_count) break;
        vec4 sp = u_sat_pos[i];
        vec4 sc = u_sat_col[i];
        bool isFront = sp.z >= 0.0;
        if (isFront != frontPass) continue;

        bool isHi = sc.w > 0.75;
        bool isMeasured = sc.w > 0.25;
        float measDim = (u_hc > 0.5 || isMeasured) ? 1.0 : 0.48;
        float dimFactor = ((u_any_hover > 0.5 && !isHi) ? 0.42 : 1.0) * measDim;
        float depthScale = 1.0 + sp.z * 0.22;
        vec2 spos = sp.xy;
        float sr = sp.w * depthScale * (isHi ? 1.32 : 1.0);
        vec3 srgb = sc.rgb;

        // Curved filament connecting pillar satellite to Vocal Core
        vec2 toCore = coreCenter - spos;
        float len = max(length(toCore), 0.001);
        vec2 dir = toCore / len;
        vec2 perp = vec2(-dir.y, dir.x);
        float proj = clamp(dot(p - spos, dir) / len, 0.0, 1.0);
        vec2 curvePt = mix(spos, coreCenter, proj) + perp * sin(proj * PI) * 0.068;
        float dCurve = length(p - curvePt);

        float ds = length(p - spos);
        float bead = invStep(sr, sr * 0.58, ds);

        if (u_hc > 0.5) {
            vec3 hcInk = u_dark > 0.5 ? vec3(1.0) : vec3(0.0);
            float hcLine = invStep(0.014, 0.004, dCurve)
                         * smoothstep(0.0, 0.10, proj) * invStep(1.0, 0.28, proj);
            acc = overPma(acc, mix(srgb, hcInk, 0.22), hcLine * (isHi ? 0.96 : 0.72) * dimFactor);
            float rim = invStep(sr + 0.014, sr - 0.002, ds);
            acc = overPma(acc, hcInk, rim * dimFactor);
            acc = overPma(acc, srgb, bead * dimFactor);
            if (isHi) {
                float spotRing = invStep(0.016, 0.004, abs(ds - sr * 1.85));
                acc = overPma(acc, hcInk, spotRing * 0.96);
            }
        } else {
            float beads = 0.52 + 0.48 * sin(proj * 26.0 - u_time * (5.2 + u_energy * 3.5) + float(i) * 2.1);
            float streamMask = exp(-dCurve * dCurve * (isHi ? 1300.0 : 1950.0))
                             * smoothstep(0.0, 0.10, proj) * invStep(1.0, 0.28, proj);
            float streamIntensity = streamMask * (0.35 + 0.65 * beads) * (0.45 + 0.55 * min(u_energy + 0.25, 1.0)) * dimFactor;
            acc = glowBlend(acc, srgb, streamIntensity * (isHi ? 1.15 : (u_dark > 0.5 ? 0.88 : 0.76)), u_dark);

            // Glass satellite bead + pure-color halo (border-faded to prevent FBO quad edge clipping!) + bidirectional hover spotlight ring
            float borderFade = invStep(1.0, 0.90, max(abs(p.x), abs(p.y)));
            float halo = exp(-ds * ds / max(sr * sr * (isHi ? 8.5 : 5.8), 0.0001)) * dimFactor * borderFade;
            float spec = invStep(sr * 0.48, 0.0, length(p - spos - vec2(-sr * 0.28, sr * 0.28)));
            vec3 beadCol = mix(srgb, vec3(1.0), 0.30 + spec * 0.70);

            acc = glowBlend(acc, srgb, halo * (isHi ? 0.85 : (u_dark > 0.5 ? 0.55 : 0.34)), u_dark);
            if (isHi) {
                float spotRing = invStep(0.014, 0.003, abs(ds - sr * 1.85));
                acc = overPma(acc, mix(srgb, vec3(1.0), 0.45), spotRing * 0.92);
            }
            acc = overPma(acc, beadCol, bead * dimFactor);
        }
    }
}

void main() {
    vec2 p = (v_uv - 0.5) * 2.0; // [-1, 1]
    float coreR = 0.49;
    bool isHc = u_hc > 0.5;

    // Kinetic shudder when mic clips or audio error occurs (disabled in WCAG AAA High Contrast)
    vec2 errOffset = vec2(0.0);
    vec2 errTrail = vec2(0.0);
    float errAg = clamp(u_alert_ag, 0.0, 1.0);
    if (errAg > 0.005 && !isHc) {
        float et = u_time;
        float jx = sin(et * 10.5) * 0.42 + sin(et * 18.7 + 1.4) * 0.30 + cos(et * 31.1 + 0.7) * 0.16;
        float jy = cos(et * 11.9 + 0.5) * 0.42 + sin(et * 20.3 + 2.6) * 0.30 + sin(et * 33.7 + 1.9) * 0.16;
        errOffset = vec2(jx, jy) * 0.095 * errAg;

        float pt = et - 0.055;
        float px2 = sin(pt * 10.5) * 0.42 + sin(pt * 18.7 + 1.4) * 0.30 + cos(pt * 31.1 + 0.7) * 0.16;
        float py2 = cos(pt * 11.9 + 0.5) * 0.42 + sin(pt * 20.3 + 2.6) * 0.30 + sin(pt * 33.7 + 1.9) * 0.16;
        errTrail = vec2(px2, py2) * 0.095 * errAg;
    }

    vec2 pCore = p - errOffset;
    float rCore = length(pCore);
    vec2 pBezel = p - errOffset * 0.16;
    float rBezel = length(pBezel);

    vec3 cA, cB, cC;
    vocalSpectrum(u_energy, u_mood, u_mood_mix, cA, cB, cC);
    vec3 errA = vec3(0.988, 0.282, 0.388);
    vec3 errB = vec3(0.882, 0.114, 0.282);
    vec3 errC = vec3(1.000, 0.480, 0.340);
    if (u_alert > 0.005) {
        cA = mix(cA, errA, u_alert * 0.88);
        cB = mix(cB, errB, u_alert * 0.90);
        cC = mix(cC, errC, u_alert * 0.85);
    }
    vec3 gold = vec3(0.961, 0.725, 0.259);
    vec3 goldHi = vec3(1.0, 0.945, 0.72);
    vec3 emerald = vec3(0.204, 0.827, 0.600);

    vec4 acc = vec4(0.0);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    // 1. Soft optical caustic aura (dark) <-> sunlit rainbow prism cast shadow (light), border-faded to avoid FBO edge cuts
    float edgeFade = invStep(1.0, 0.88, max(abs(p.x), abs(p.y)));
    if (!isHc) {
        if (dMix > 0.001) {
            float aura = exp(-rCore * rCore * 3.5) * (0.34 + min(u_energy, 1.2) * 0.36 + u_alert * 0.24) * dMix * edgeFade;
            vec3 auraCol = mix(cA, cB, 0.5 + 0.5 * sin(u_time * 0.6 + pCore.x * 2.5));
            if (u_record > 0.05) auraCol = mix(auraCol, gold, u_record * 0.78);
            acc = glowBlend(acc, auraCol, aura, 1.0);
        }
        if (dMix < 0.999) {
            vec2 cOff = pCore - vec2(0.07, -0.09);
            float cDist = length(cOff);
            float shadow = exp(-cDist * cDist * 5.2) * (0.22 + u_alert * 0.08) * (1.0 - dMix) * edgeFade;
            float cAng = dot(cOff, cOff) > 1e-8 ? atan(cOff.y, cOff.x) : 0.0;
            float caustBand = sin(cDist * 18.0 - u_time * 1.4 + cAng * 2.0) * 0.5 + 0.5;
            vec3 prismCast = mix(cA, cB, caustBand);
            if (u_record > 0.05) prismCast = mix(prismCast, gold, u_record * 0.80);
            acc = overPma(acc, prismCast, shadow);
        }
    }

    // 2. Precision 60-tick graduated acoustic harmonic bezel + active Voice Goal arc
    float bezelR = 0.74;
    float ringBand = abs(rBezel - bezelR);
    float guideRing = invStep(isHc ? 0.014 : 0.0085, 0.0015, ringBand)
                    * (isHc ? 0.92 : (0.24 + u_alert * 0.14));
    vec3 tickCol = isHc
        ? mix(vec3(0.04, 0.05, 0.08), vec3(0.98, 0.99, 1.0), dMix)
        : mix(vec3(0.22, 0.26, 0.36), vec3(0.84, 0.90, 0.98), dMix);
    if (u_alert > 0.005 && !isHc) {
        tickCol = mix(tickCol, errA, u_alert * 0.45);
    }
    acc = overPma(acc, tickCol, guideRing);

    float ang = dot(pBezel, pBezel) > 1e-8 ? atan(pBezel.y, pBezel.x) : 0.0;
    float normAng = fract((ang + PI * 0.5) / TAU);
    float cwAng = fract((PI * 0.5 - ang) / TAU);
    float tickIdx = normAng * 60.0;
    float tickDist = abs(fract(tickIdx + 0.5) - 0.5) / 60.0 * TAU * bezelR;
    bool isMajor = (int(floor(tickIdx + 0.5)) % 5) == 0;
    float tickHalfLen = isMajor ? 0.044 : 0.021;
    float tickMask = invStep(isMajor ? 0.0068 : 0.0044, 0.0015, tickDist)
                   * invStep(tickHalfLen + 0.006, tickHalfLen - 0.004, ringBand);
    float tickAlpha = tickMask * (isHc ? (isMajor ? 0.96 : 0.62) : (isMajor ? 0.48 : 0.24));
    acc = overPma(acc, tickCol, tickAlpha);

    // Goal Alignment / Acoustic Confidence Arc (12 o'clock clockwise, or spinning 0.35 arc while analyzing)
    float arcSpan = u_analyzing > 0.5 ? 0.35 : clamp(u_goal_arc, 0.18, 0.96);
    float arcAng = u_analyzing > 0.5 ? fract(cwAng - u_time * 0.4456) : cwAng;
    float arcMask = invStep(isHc ? 0.020 : 0.014, 0.003, ringBand)
                  * smoothstep(0.0, 0.018, arcAng)
                  * invStep(arcSpan + 0.018, arcSpan - 0.010, arcAng);
    vec3 hcGoldCol = mix(vec3(0.443, 0.247, 0.071), vec3(1.0, 0.839, 0.400), dMix);
    vec3 hcErrCol = mix(vec3(0.533, 0.075, 0.216), vec3(1.0, 0.549, 0.620), dMix);
    vec3 hcEmCol = mix(vec3(0.024, 0.306, 0.231), vec3(0.400, 0.941, 0.714), dMix);
    vec3 arcCol = isHc
        ? (u_record > 0.15
            ? hcGoldCol
            : (u_alert > 0.15
                ? hcErrCol
                : (u_in_goal > 0.5 && u_mood_mix > 0.5
                    ? hcEmCol
                    : u_atmo_a)))
        : (u_record > 0.05
            ? mix(emerald, gold, u_record)
            : (u_in_goal > 0.5
                ? mix(cA, emerald, clamp(arcAng / max(arcSpan, 0.01), 0.0, 1.0) * 0.78)
                : mix(cA, cC, clamp(arcAng / max(arcSpan, 0.01), 0.0, 1.0))));
    if (u_alert > 0.05 && !isHc) {
        arcCol = mix(arcCol, errA, u_alert * 0.85);
    }
    acc = overPma(acc, arcCol, arcMask * (isHc ? 1.0 : 0.94));
    if (!isHc) {
        float headDist = abs(arcAng - arcSpan);
        float arcHead = exp(-sq(headDist * 38.0)) * invStep(0.032, 0.004, ringBand);
        acc = glowBlend(acc, mix(arcCol, vec3(1.0), 0.52), arcHead, u_dark);
    }

    // Live Mic rhythmic acoustic sonar ring
    if (u_live > 0.5 && !isHc) {
        float lf = fract(u_time * 0.65);
        float lr = 0.54 + lf * 0.38;
        float lp = exp(-sq((rBezel - lr) * 30.0)) * (1.0 - lf) * (0.45 + min(u_energy, 1.0) * 0.50);
        acc = glowBlend(acc, u_record > 0.05 ? gold : cA, lp * 0.65, u_dark);
    }

    // Clipping Alert rapid crimson sonar pulse + kinetic afterimage wake
    if (errAg > 0.005 && u_alert > 0.05 && !isHc) {
        float ef = fract(u_time * 1.35);
        float er = 0.56 + ef * 0.38;
        float ep = exp(-sq((rBezel - er) * 32.0)) * (1.0 - ef) * u_alert * errAg;
        acc = glowBlend(acc, errA, ep * 0.74, u_dark);

        float rTr = length(p - errTrail);
        float wakeRing = invStep(coreR + 0.03, coreR - 0.10, rTr) * smoothstep(coreR * 0.35, coreR * 0.95, rTr);
        acc = glowBlend(acc, errA, wakeRing * 0.34 * errAg, u_dark);
    }

    // Back-hemisphere satellites (behind Vocal Core!)
    drawSatellites(p, errOffset, false, acc);

    // 3. RAYMARCHED 3D BLOWN-GLASS OPTICAL VOCAL CORE (ACES Filmic Obsidian <-> Porcelain Paperweight)
    if (rCore < coreR + 0.025) {
        float edgeAA = invStep(coreR + 0.012, coreR - 0.006, rCore);
        if (isHc) {
            vec3 hcBg = mix(vec3(0.96, 0.98, 1.0), vec3(0.03, 0.04, 0.07), dMix);
            vec3 hcSemCol = u_mood <= 0.38
                ? mix(vec3(0.514, 0.094, 0.263), vec3(1.0, 0.580, 0.808), dMix)
                : (u_mood >= 0.62
                    ? mix(vec3(0.114, 0.251, 0.686), vec3(0.502, 0.800, 1.0), dMix)
                    : mix(vec3(0.357, 0.129, 0.714), vec3(0.769, 0.710, 0.992), dMix));
            vec3 hcCore = u_record > 0.25
                ? hcGoldCol
                : (u_alert > 0.15
                    ? hcErrCol
                    : (u_mood_mix > 0.5
                        ? hcSemCol
                        : mix(vec3(0.047, 0.290, 0.431), vec3(0.404, 0.910, 0.976), dMix)));
            float innerRing = invStep(0.030, 0.004, abs(rCore - coreR * 0.62));
            float outerRim = invStep(0.046, 0.008, abs(rCore - (coreR - 0.014)));
            vec3 hcRim = mix(vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0), dMix);
            vec3 hcCol = mix(hcBg, hcCore, invStep(coreR * 0.85, coreR * 0.18, rCore) * 0.88);
            hcCol = mix(hcCol, hcRim, clamp(innerRing * 0.55 + outerRim, 0.0, 1.0));
            acc = overPma(acc, hcCol, edgeAA);
        } else {
            float z2 = max(coreR * coreR - rCore * rCore, 0.0);
            float z = sqrt(z2);
            vec3 N = normalize(vec3(pCore, z));
            vec3 V = vec3(0.0, 0.0, 1.0);
            vec3 L1 = normalize(vec3(-0.46, 0.62, 0.63));
            vec3 L2 = normalize(vec3(0.64, -0.44, 0.62));
            float NoV = clamp(dot(N, V), 0.0, 1.0);

            vec3 accum = vec3(0.0);
            float densSum = 0.0;
            vec3 rayDir = refract(-V, N, 1.0 / 1.42);
            vec3 pos = vec3(pCore / coreR, z / coreR);
            float eClamped = min(u_energy, 1.25);
            float spin = u_time * (0.44 + eClamped * 1.05 + u_alert * 1.50);

            for (int s = 0; s < 10; s++) {
                float ft = (float(s) + 0.5) / 10.0;
                vec3 sp = pos + rayDir * (ft * 1.38);
                sp.xz = rot2(spin * 0.62) * sp.xz;
                sp.xy = rot2(spin * 0.25 + ft * 0.65) * sp.xy;
                float g = gyroidField(sp, u_time * (0.58 + eClamped * 0.85 + u_alert * 1.30));
                float ribbon = pow(exp(-abs(g) * (4.7 - min(eClamped + u_alert * 0.5, 1.0) * 0.45)), 1.45);
                float heart = exp(-dot(sp, sp) * 2.5) * (0.24 + min(eClamped + u_alert * 0.6, 1.1) * 0.30);

                vec3 tint = mix(cA, cB, clamp(sp.y * 0.68 + 0.5, 0.0, 1.0));
                tint = mix(tint, cC, clamp(ribbon * 0.72 + sp.x * 0.42, 0.0, 1.0));
                if (u_record > 0.02) {
                    float goldMix = u_record * mix(0.32, 0.62, dMix);
                    tint = mix(tint, mix(gold, goldHi, ribbon * 0.72), goldMix);
                }

                float w = (ribbon * 0.84 + heart * 0.30) * (1.0 - ft * 0.32);
                accum += tint * w;
                densSum += w;
            }
            float fillFactor = clamp(densSum * 0.40, 0.0, 0.88);
            vec3 ribbonCol = accum / max(densSum, 0.38);

            vec3 H1 = normalize(L1 + V);
            vec3 H2 = normalize(L2 + V);
            float specMain = pow(max(dot(N, H1), 0.0), 96.0);
            float specSharp = pow(max(dot(N, H1), 0.0), 300.0);
            float specRim = pow(max(dot(N, H2), 0.0), 28.0);

            vec3 dispRim = vec3(
                pow(1.0 - NoV, 2.7),
                pow(1.0 - NoV, 3.4),
                pow(1.0 - NoV, 4.2)
            ) * mix(mix(cA, cC, 0.48), goldHi, u_record);

            float errFlicker = 1.0 + 0.14 * sin(u_time * 18.0) * u_alert;
            vec3 darkSphere = vec3(0.0);
            if (dMix > 0.001) {
                vec3 obsidianCore = mix(vec3(0.018, 0.024, 0.056), vec3(0.075, 0.014, 0.028), u_alert * 0.75);
                float plasmaGain = (0.68 + min(eClamped + u_alert * 0.55, 1.15) * 0.44) * errFlicker;
                darkSphere = mix(obsidianCore, ribbonCol * plasmaGain, fillFactor * (0.64 + 0.24 * NoV));
                darkSphere *= mix(0.68, 1.0, smoothstep(0.0, 0.34, NoV));
                darkSphere += dispRim * (0.64 + min(eClamped + u_alert * 0.5, 1.0) * 0.24);
                darkSphere += vec3(0.94, 0.98, 1.0) * (specMain * 0.42 + specSharp * 0.88);
                darkSphere += mix(cC, gold, u_record) * specRim * 0.22;
                darkSphere = aces(darkSphere * 1.12);
            }
            vec3 lightSphere = vec3(0.0);
            if (dMix < 0.999) {
                vec3 crystalBase = mix(vec3(0.94, 0.965, 1.0), vec3(0.99, 0.91, 0.93), u_alert * 0.65);
                vec3 deepInk = mix(cA * 0.76, cB * 0.84, 0.5) * 0.88;
                vec3 inkSwirl = mix(deepInk, ribbonCol * 0.94 * errFlicker, 0.74);
                lightSphere = mix(crystalBase, inkSwirl, clamp(fillFactor * 0.84 + 0.14 * (1.0 - NoV), 0.0, 0.85));
                lightSphere *= mix(0.76, 1.0, smoothstep(0.02, 0.30, NoV));
                lightSphere += dispRim * 0.42;
                lightSphere += vec3(1.0) * (specMain * 0.62 + specSharp * 1.0);
                lightSphere = clamp(lightSphere, 0.0, 1.0);
            }
            vec3 sphereCol = mix(lightSphere, darkSphere, dMix);

            float rimLine = invStep(0.042, 0.0, abs(rCore - (coreR - 0.010)));
            vec3 rimTint = mix(mix(vec3(0.86, 0.95, 1.0), vec3(1.0, 0.72, 0.76), u_alert * 0.80), goldHi, u_record);
            sphereCol += rimTint * rimLine * mix(0.55, 0.38, dMix);

            acc = overPma(acc, clamp(sphereCol, 0.0, 1.0), edgeAA);
        }
    }

    // 4. Scarce Champagne Gold expanding corona ring
    if (u_record > 0.02 && !isHc) {
        float rr = coreR + (1.0 - u_record) * 0.42;
        float ring = exp(-sq((rCore - rr) * 62.0)) * u_record;
        acc = glowBlend(acc, goldHi, ring, u_dark);
    }

    // Front-hemisphere satellites (in front of Vocal Core!)
    drawSatellites(p, errOffset, true, acc);

    // Un-premultiply straight RGBA for Slint 1.19 FemtoVG BorrowedOpenGLTexture;
    // fill transparent texels with theme surface tint so bilinear filtering never creates dark Light-mode fringes!
    float outA = clamp(acc.a, 0.0, 1.0);
    vec3 emptyRgb = mix(vec3(0.96, 0.95, 0.93), vec3(0.03, 0.04, 0.06), dMix);
    vec3 outRgb = outA > 0.0005 ? clamp(acc.rgb / outA, 0.0, 1.0) : emptyRgb;
    fragColor = vec4(outRgb, outA);
}
