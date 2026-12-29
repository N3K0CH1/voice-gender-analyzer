in vec2 v_uv;
out vec4 fragColor;

uniform vec2 u_res;
uniform float u_aspect;
uniform float u_corner_frac;
uniform float u_time;
uniform float u_dark;
uniform float u_hc;
uniform vec3 u_atmo_a;
uniform vec3 u_atmo_b;
uniform float u_energy;
uniform float u_record;
uniform float u_alert;
uniform float u_goal_mode; // 0=none, 1=female, 2=male, 3=nonbinary
uniform vec2 u_goal_band;
uniform vec2 u_parallax;
uniform int u_star_count;
uniform vec4 u_star_pos[16]; // xy = pos, z = size, w = bitflags (1=in_goal, 2=is_baseline)
uniform vec4 u_star_col[16]; // rgb = color, w = brightness (>1.2 hovered/active sonar)

float sq(float x) { return x * x; }
float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

float hash21(vec2 p) {
    p = fract(p * vec2(234.34, 435.345));
    p += dot(p, p + 34.23);
    return fract(p.x * p.y);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i + vec2(0.0, 0.0)), hash21(i + vec2(1.0, 0.0)), u.x),
        mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
        u.y
    );
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 r = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = r * p * 2.06 + vec2(3.1, 7.4);
        a *= 0.5;
    }
    return v;
}

float sdSegment(vec2 p, vec2 a, vec2 b, out float segT) {
    vec2 pa = p - a, ba = b - a;
    segT = clamp(dot(pa, ba) / max(dot(ba, ba), 0.00001), 0.0, 1.0);
    return length(pa - ba * segT);
}

vec3 pinpointStars(
    vec2 uv, vec2 asp, float px, float scale, float density, float drift,
    vec2 par, float time, float seed, float darkMix
) {
    vec2 flow = vec2(time * drift, sin(time * 0.22 + seed) * 0.008);
    vec2 p = (uv + flow + par) * asp * scale + seed * 7.1;
    vec2 id = floor(p);
    vec2 gv = fract(p) - 0.5;
    float rnd = hash21(id + seed * 13.7);
    if (rnd < density) return vec3(0.0);
    vec2 offs = (vec2(hash21(id + 31.1), hash21(id + 73.9)) - 0.5) * 0.68;
    vec2 dv = (gv - offs) / scale;
    float d = length(dv);
    float mag = fract(rnd * 97.3);

    float rDot = mix(0.60, 1.30, 1.0 - mag) * px;
    float core = invStep(rDot + 0.62 * px, max(0.0, rDot - 0.35 * px), d);
    float tightHalo = exp(-d * d / max(rDot * rDot * 4.2, 0.0000005)) * 0.16;

    float glint = 0.0;
    if (mag < 0.16) {
        float gLen = rDot * 4.2;
        glint = (exp(-abs(dv.y) / (0.65 * px)) * exp(-abs(dv.x) / gLen)
               + exp(-abs(dv.x) / (0.65 * px)) * exp(-abs(dv.y) / gLen)) * 0.42;
    }
    float tw = 0.60 + 0.40 * sin(time * (2.2 + mag * 4.0) + rnd * 180.0);
    vec3 darkTint = mix(vec3(0.78, 0.91, 1.0), vec3(1.0, 0.94, 0.82), fract(rnd * 43.1));
    // In Light mode we subtract from warm white paper, so convert target dark-indigo / dark-amber
    // ink into subtractive absorption (1.0 - ink) instead of subtracting RGB directly (CMY negative!).
    vec3 lightInk = mix(vec3(0.18, 0.28, 0.56), vec3(0.56, 0.36, 0.14), fract(rnd * 43.1));
    vec3 lightAbsorb = 1.0 - lightInk;
    vec3 tint = mix(lightAbsorb, darkTint, darkMix);
    return tint * (core + tightHalo + glint) * tw * (0.50 + 0.50 * (1.0 - mag));
}

vec2 liveStarPos(int i, vec4 sp, float aspect, float time, vec2 parallax) {
    float fi = float(i);
    float spd = 0.75 + mod(fi, 5.0) * 0.14;
    float amp = 0.012;
    vec2 orbit = vec2(
        sin(time * spd + fi * 1.93) * (amp / max(aspect, 1.0)),
        cos(time * (spd * 0.86) + fi * 2.41) * amp
    );
    return sp.xy + orbit + parallax * vec2(0.010 / max(aspect, 1.0), 0.010);
}

vec3 meteorStreak(vec2 uvAsp, float aspect, float px, float time, float period, float phaseOff, vec3 mCol) {
    float tShift = time + phaseOff;
    float cyc = floor(tShift / period);
    float ft = fract(tShift / period);
    float dur = 0.42;
    if (ft >= dur) return vec3(0.0);
    float mp = ft / dur;
    float fadeM = sin(mp * 3.14159265);
    float sx0 = 0.08 + hash21(vec2(cyc, 1.7 + phaseOff)) * 0.62;
    float sy0 = 0.74 + hash21(vec2(cyc, 4.3 + phaseOff)) * 0.20;
    vec2 mDir = normalize(vec2(0.92, -0.26));
    vec2 head = vec2(sx0 * aspect, sy0) + mDir * (mp * (1.28 + 0.32 * hash21(vec2(cyc, 9.1))));
    vec2 tail = head - mDir * (0.38 * (0.35 + 0.65 * fadeM));
    float mSegT = 0.0;
    float md = sdSegment(uvAsp, tail, head, mSegT);
    float mLine = invStep(1.15 * px, 0.15 * px, md) * pow(max(mSegT, 0.0), 1.65) * fadeM;
    float mGlow = exp(-md * md / max(8.0 * px * px, 0.0000005)) * sq(mSegT) * fadeM * 0.32;
    float mHead = invStep(2.0 * px, 0.3 * px, length(uvAsp - head)) * fadeM;
    return mCol * (mLine * 1.15 + mGlow + mHead * 1.65);
}

void main() {
    vec2 uv = v_uv;
    float aspect = clamp(u_aspect, 1.2, 10.0);
    vec2 asp = vec2(aspect, 1.0);
    vec2 uvAsp = uv * asp;
    float px = 1.0 / max(u_res.y, 1.0);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    vec3 nebA = u_atmo_a;
    vec3 nebB = u_atmo_b;
    bool isHc = u_hc > 0.5;
    vec3 gold = isHc
        ? mix(vec3(0.443, 0.247, 0.071), vec3(1.0, 0.839, 0.400), dMix)
        : mix(vec3(0.561, 0.373, 0.0), vec3(0.961, 0.725, 0.259), dMix);
    vec3 goldHi = vec3(1.0, 0.945, 0.72);
    vec3 errCol = vec3(0.96, 0.22, 0.36);

    if (u_alert > 0.01) {
        nebA = mix(nebA, errCol, u_alert * 0.74);
        nebB = mix(nebB, vec3(0.74, 0.10, 0.26), u_alert * 0.78);
    }
    if (u_record > 0.02) {
        nebA = mix(nebA, gold, u_record * 0.72);
        nebB = mix(nebB, goldHi, u_record * 0.48);
    }

    // 1. Deep Observatory Void + Folded Aurora Silk Curtain (or crisp AAA flat surface in HC)
    vec3 col;
    if (isHc) {
        col = mix(vec3(1.0, 1.0, 1.0), vec3(0.024, 0.031, 0.047), dMix);
    } else {
        vec2 np = uv * vec2(aspect * 1.15, 2.25) + u_parallax * 0.04;
        float tNeb = u_time * (0.16 + u_energy * 0.18);
        float n1 = fbm(np + vec2(tNeb, -tNeb * 0.32));
        float n2 = fbm(np * 2.1 - vec2(tNeb * 0.85, tNeb * 0.40) + n1 * 1.45);
        float wave = sin(uv.x * 5.2 - u_time * 0.45) * 0.065 + (n1 - 0.5) * 0.12;
        float band = exp(-sq((uv.y - (0.48 + uv.x * 0.12 + wave)) * 4.2));
        float ridge1 = pow(clamp(1.0 - abs(n2 * 2.0 - 1.0), 0.0, 1.0), 5.5) * band;
        float ridge2 = pow(clamp(1.0 - abs(fbm(np * 3.1 + vec2(tNeb * 0.6, n2 * 1.3)) * 2.0 - 1.0), 0.0, 1.0), 6.5) * band;
        float auroraGain = 0.92 + u_energy * 0.42 + u_record * 0.40 + u_alert * 0.30;

        vec3 bgDark = mix(vec3(0.016, 0.021, 0.042), vec3(0.032, 0.040, 0.074), smoothstep(0.0, 1.0, uv.y));
        vec3 nebTint = mix(nebA, nebB, clamp(uv.x * 0.85 + n1 * 0.25, 0.0, 1.0));
        bgDark += nebTint * (band * 0.055 + ridge1 * 0.16 + ridge2 * 0.12) * auroraGain;
        bgDark *= 0.86 + 0.14 * smoothstep(0.0, 0.28, uv.y);

        vec3 bgLight = mix(vec3(0.950, 0.940, 0.914), vec3(0.984, 0.978, 0.962), smoothstep(0.0, 1.0, uv.y));
        vec3 lightNeb = mix(vec3(0.84, 0.90, 0.96), mix(nebA, nebB, uv.x) * 0.42 + 0.58, 0.50);
        bgLight = mix(bgLight, lightNeb, clamp((band * 0.12 + ridge1 * 0.22 + ridge2 * 0.16) * auroraGain, 0.0, 0.42));
        col = mix(bgLight, bgDark, dMix);
    }

    // Subtle Voice Goal Target Pitch Horizon Band across the Observatory Sky (exact 80..300 Hz star scale)
    if (u_goal_band.y > u_goal_band.x + 0.02) {
        float gLo = 0.16 + u_goal_band.x * 0.68;
        float gHi = 0.16 + u_goal_band.y * 0.68;
        vec3 gTint = isHc
            ? mix(vec3(0.357, 0.129, 0.714), vec3(0.796, 0.698, 1.0), dMix)
            : mix(vec3(0.486, 0.227, 0.929), vec3(0.655, 0.545, 0.980), dMix);
        if (u_goal_mode > 0.5 && u_goal_mode < 1.5) {
            gTint = isHc
                ? mix(vec3(0.514, 0.094, 0.263), vec3(1.0, 0.580, 0.808), dMix)
                : mix(vec3(0.745, 0.094, 0.392), vec3(0.957, 0.447, 0.714), dMix);
        } else if (u_goal_mode > 1.5 && u_goal_mode < 2.5) {
            gTint = isHc
                ? mix(vec3(0.114, 0.251, 0.686), vec3(0.502, 0.800, 1.0), dMix)
                : mix(vec3(0.114, 0.361, 0.839), vec3(0.376, 0.647, 0.980), dMix);
        }
        if (uv.y >= gLo && uv.y <= gHi) {
            col = mix(col, gTint, isHc ? 0.13 : mix(0.065, 0.085, dMix));
        }
        float gd = step(0.45, fract(uv.x * 58.0));
        float gl = max(invStep((isHc ? 1.5 : 1.0) * px, 0.15 * px, abs(uv.y - gLo)),
                       invStep((isHc ? 1.5 : 1.0) * px, 0.15 * px, abs(uv.y - gHi))) * gd;
        col = mix(col, gTint, gl * (isHc ? 0.76 : mix(0.30, 0.34, dMix)));
    }

    // 2. Razor-Sharp 1px Celestial Reticle + Counter-Rotating Astrolabe Rings + Sweeping Radar Beam
    vec2 cc = (uv - vec2(0.5, 0.50)) * asp;
    float cr = length(cc);
    vec3 gridCol = isHc
        ? mix(vec3(0.18, 0.22, 0.30), vec3(0.68, 0.74, 0.86), dMix)
        : mix(vec3(0.24, 0.30, 0.46), vec3(0.68, 0.82, 1.0), dMix);
    if (!isHc && u_record > 0.05) gridCol = mix(gridCol, gold, u_record * 0.72);

    float cell = 0.28;
    vec2 gMod = abs(fract((uvAsp - vec2(aspect * 0.5, 0.50)) / cell + 0.5) - 0.5) * cell;
    float chartLines = max(
        invStep(0.95 * px, 0.15 * px, gMod.x),
        invStep(0.95 * px, 0.15 * px, gMod.y)
    );
    if (isHc) {
        col = mix(col, gridCol, clamp(chartLines * 0.32, 0.0, 0.40));
    } else {
        float crossTick = (invStep(0.95 * px, 0.15 * px, gMod.x) * invStep(5.0 * px, 3.0 * px, gMod.y)
                         + invStep(0.95 * px, 0.15 * px, gMod.y) * invStep(5.0 * px, 3.0 * px, gMod.x));
        col = mix(col, gridCol, clamp(chartLines * 0.045 + crossTick * 0.11, 0.0, 0.22));

        float ring1 = invStep(1.05 * px, 0.15 * px, abs(cr - 0.34));
        float ring2 = invStep(1.05 * px, 0.15 * px, abs(cr - 0.70));
        float ring3 = invStep(1.05 * px, 0.15 * px, abs(cr - 1.14));
        float ring4 = invStep(1.05 * px, 0.15 * px, abs(cr - 1.60));
        float cAng = dot(cc, cc) > 1e-8 ? atan(cc.y, cc.x) : 0.0;
        float rotA = cAng - u_time * (0.14 + u_energy * 0.14);
        float rotB = cAng + u_time * (0.10 + u_energy * 0.10);
        float tickPhaseA = abs(fract(rotA * 60.0 / 6.2831853 + 0.5) - 0.5) / 60.0 * 6.2831853 * cr;
        float tickPhaseB = abs(fract(rotB * 72.0 / 6.2831853 + 0.5) - 0.5) / 72.0 * 6.2831853 * cr;
        float tickMask = invStep(0.95 * px, 0.15 * px, tickPhaseA) * invStep(0.022, 0.004, abs(cr - 0.70))
                       + invStep(0.95 * px, 0.15 * px, tickPhaseB) * invStep(0.022, 0.004, abs(cr - 1.14));
        float gridAlpha = (ring1 * 0.55 + ring2 * 0.85 + ring3 * 0.60 + ring4 * 0.35 + tickMask * 0.95) * 0.15;
        col = mix(col, gridCol, clamp(gridAlpha, 0.0, 0.38));

        float sweepSpd = 0.62 + u_energy * 0.68;
        float sweepAng = fract((cAng - u_time * sweepSpd) / 6.2831853);
        float beam = pow(clamp(1.0 - sweepAng * 5.6, 0.0, 1.0), 2.8) * invStep(1.26, 0.08, cr);
        float leadArcDist = sweepAng * 6.2831853 * cr;
        float leadLine = invStep(1.35 * px, 0.15 * px, leadArcDist) * invStep(1.20, 0.06, cr);
        vec3 sweepCol = u_record > 0.05 ? mix(nebA, goldHi, u_record) : nebA;
        float beamStr = 0.08 + u_energy * 0.05;
        col = mix(mix(col, sweepCol, clamp(beam * beamStr * 0.8 + leadLine * 0.35, 0.0, 0.32)),
                  col + sweepCol * (beam * beamStr + leadLine * 0.38), dMix);
    }

    // 3. Three Razor-Sharp Parallax Pinpoint Background Star Layers
    if (!isHc) {
        float sMult = 1.0 + u_energy * 1.4;
        vec3 sfFar  = pinpointStars(uv, asp, px, 24.0, 0.78, 0.007 * sMult, u_parallax * 0.007, u_time, 1.3, dMix);
        vec3 sfMid  = pinpointStars(uv, asp, px, 14.0, 0.81, 0.015 * sMult, u_parallax * 0.015, u_time, 5.7, dMix);
        vec3 sfNear = pinpointStars(uv, asp, px,  8.5, 0.87, 0.026 * sMult, u_parallax * 0.024, u_time, 11.2, dMix);
        vec3 starfield = sfFar * 0.58 + sfMid * 0.86 + sfNear * 1.0;
        col = mix(col - starfield * 0.38, col + starfield, dMix);
    }

    // 4. Dual Staggered 1px Shooting Stars
    if (!isHc) {
        float mRate = 1.0 + u_energy * 0.45;
        vec3 mCol1 = mix(vec3(0.18, 0.46, 0.80), mix(vec3(0.86, 0.97, 1.0), goldHi, u_record * 0.8), dMix);
        vec3 mCol2 = mix(vec3(0.45, 0.24, 0.72), nebA * 0.5 + 0.5, dMix);
        vec3 met1 = meteorStreak(uvAsp, aspect, px, u_time * mRate, 2.7, 0.4, mCol1);
        vec3 met2 = meteorStreak(uvAsp, aspect, px, u_time * mRate, 3.9, 2.0, mCol2);
        vec3 metLight = mix(col, mCol1, clamp(length(met1) * 0.55, 0.0, 0.85));
        metLight = mix(metLight, mCol2, clamp(length(met2) * 0.55, 0.0, 0.85));
        col = mix(metLight, col + met1 + met2, dMix);
    }

    // 5. Chronological Take Constellation Filaments + Zipping Acoustic Energy Packets
    for (int i = 0; i < 15; i++) {
        if (i + 1 >= u_star_count) break;
        vec4 a = u_star_pos[i];
        vec4 b = u_star_pos[i + 1];
        vec2 pa = (isHc ? a.xy : liveStarPos(i, a, aspect, u_time, u_parallax)) * asp;
        vec2 pb = (isHc ? b.xy : liveStarPos(i + 1, b, aspect, u_time, u_parallax)) * asp;
        float segT = 0.0;
        float d = sdSegment(uvAsp, pa, pb, segT);
        float line = invStep((isHc ? 2.0 : 1.15) * px, 0.2 * px, d);

        if (isHc) {
            vec3 lc = mix(vec3(0.06, 0.09, 0.16), vec3(0.89, 0.91, 0.96), dMix);
            col = mix(col, lc, line * 0.92);
        } else {
            float pSpeed = 0.52 + u_energy * 0.70;
            float pulsePos = fract(u_time * pSpeed + float(i) * 0.29);
            float dTail = pulsePos - segT;
            float packet = (dTail >= 0.0 && dTail < 0.26)
                ? exp(-dTail * 15.0) * smoothstep(0.0, 0.05, segT) * invStep(1.0, 0.95, segT)
                : 0.0;
            float headGlow = exp(-sq((segT - pulsePos) * 32.0)) * smoothstep(0.0, 0.05, segT) * invStep(1.0, 0.95, segT);
            float pulseLine = invStep(2.0 * px, 0.2 * px, d) * (packet * 0.92 + headGlow * 1.30);

            vec3 lc = mix(vec3(0.24, 0.32, 0.52), vec3(0.68, 0.84, 1.0), dMix);
            vec3 pc = mix(u_star_col[i + 1].rgb, vec3(1.0), 0.55 * dMix);
            col = mix(col, lc, line * (0.34 + 0.18 * dMix));
            col = mix(mix(col, pc, clamp(pulseLine * 0.78, 0.0, 1.0)), col + pc * pulseLine * 1.20, dMix);
        }
    }

    // 6. Take Stars (Crisp AAA Discs & Rings in HC vs JWST Diffraction Jewels in Normal mode)
    for (int i = 0; i < 16; i++) {
        if (i >= u_star_count) break;
        vec4 sp = u_star_pos[i];
        vec4 sc = u_star_col[i];
        vec2 liveP = isHc ? sp.xy : liveStarPos(i, sp, aspect, u_time, u_parallax);
        vec2 d = (uv - liveP) * asp;
        float dist = length(d);

        float bright = sc.w;
        float spFlags = floor(sp.w + 0.5);
        bool inGoal = mod(spFlags, 2.0) >= 0.5;
        bool isBaseline = spFlags >= 1.5;
        float boost = bright > 1.2 ? 1.28 : 1.0;
        float rCore = (2.10 + sp.z * 2.60) * px * boost;

        if (isHc) {
            vec3 hcInk = mix(vec3(0.0), vec3(1.0), dMix);
            float rDisc = rCore * 1.45;
            float outline = invStep(rDisc + 2.0 * px, rDisc + 0.6 * px, dist);
            float disc = invStep(rDisc + 0.6 * px, max(0.0, rDisc - 0.6 * px), dist);
            float nuc = invStep(rDisc * 0.36 + 0.4 * px, 0.0, dist);
            col = mix(col, hcInk, outline);
            col = mix(col, sc.rgb, disc);
            col = mix(col, hcInk, nuc * 0.90);
            if (inGoal || bright > 1.2) {
                float ringR = rDisc + 4.5 * px;
                float ring = invStep(1.8 * px, 0.3 * px, abs(dist - ringR));
                col = mix(col, inGoal ? gold : hcInk, ring);
            }
            if (isBaseline) {
                float dR = rDisc + 6.5 * px;
                float diam = invStep(1.8 * px, 0.3 * px, abs(abs(d.x) + abs(d.y) - dR));
                col = mix(col, hcInk, diam);
            }
        } else {
            float twinkle = 0.84 + 0.16 * sin(u_time * (2.8 + mod(float(i), 5.0) * 0.65) + float(i) * 2.17);
            float core = invStep(rCore + 0.80 * px, max(0.0, rCore - 0.55 * px), dist) * bright;
            float tightHalo = exp(-dist * dist / max(rCore * rCore * 8.0, 0.0000005)) * 0.62 * bright * twinkle;
            float softAura  = exp(-dist * dist / max(rCore * rCore * 28.0, 0.0000005)) * 0.11 * bright * twinkle;

            float spikeBreath = 0.88 + 0.22 * twinkle + u_energy * 0.16;
            float spikeLen = rCore * (8.0 + sp.z * 7.0) * boost * spikeBreath;
            float spikeThin = 0.82 * px;
            float spX = exp(-abs(d.y) / spikeThin) * exp(-abs(d.x) / spikeLen);
            float spY = exp(-abs(d.x) / spikeThin) * exp(-abs(d.y) / spikeLen);
            vec2 d45 = vec2(d.x + d.y, d.x - d.y) * 0.70710678;
            float diagLen = spikeLen * 0.45;
            float spDiag = (exp(-abs(d45.y) / (0.74 * px)) * exp(-abs(d45.x) / diagLen)
                          + exp(-abs(d45.x) / (0.74 * px)) * exp(-abs(d45.y) / diagLen)) * 0.40;
            float spikes = (spX + spY + spDiag) * 0.94 * bright * twinkle;

            vec3 starRgbDark = inGoal ? mix(sc.rgb, goldHi, 0.42) : sc.rgb;
            vec3 starRgbLight = inGoal ? gold : sc.rgb;
            vec3 darkStar = col + starRgbDark * (tightHalo + softAura + spikes * 0.96);
            darkStar = mix(darkStar, mix(starRgbDark, vec3(1.0), 0.88), clamp(core, 0.0, 1.0));
            float pin = invStep(rCore * 0.62 + 0.4 * px, 0.0, dist) * bright;
            darkStar += vec3(0.50) * pin;

            vec3 lightStar = mix(col, starRgbLight, clamp(tightHalo * 0.55 + spikes * 0.52, 0.0, 0.88));
            lightStar = mix(lightStar, mix(starRgbLight, vec3(0.08, 0.10, 0.18), 0.28), clamp(core, 0.0, 1.0));
            col = mix(lightStar, darkStar, dMix);

            // Crisp Champagne Gold Halo Ring around in-Goal takes
            if (inGoal) {
                float gRing = invStep(1.25 * px, 0.2 * px, abs(dist - rCore * 2.55));
                col = mix(mix(col, gold, clamp(gRing * 0.82, 0.0, 1.0)), col + goldHi * gRing * 0.92, dMix);
            }

            // Pinned A/B Baseline diamond reticle (parity with tiny-skia Observatory Sky!)
            if (isBaseline) {
                float dR = rCore + 6.5 * px;
                float diam = invStep(1.40 * px, 0.25 * px, abs(abs(d.x) + abs(d.y) - dR));
                col = mix(mix(col, nebA, clamp(diam * 0.86, 0.0, 1.0)), col + mix(nebA, vec3(1.0), 0.35) * diam * 0.92, dMix);
            }

            // Concentric true-circle sonar ping ripples on active/hovered take star
            if (bright > 1.2) {
                for (int rIdx = 0; rIdx < 2; rIdx++) {
                    float pulse = fract(u_time * 0.95 + float(rIdx) * 0.5);
                    float pr = rCore * 2.1 + pulse * 0.145;
                    float ring = invStep(1.20 * px, 0.15 * px, abs(dist - pr)) * pow(max(1.0 - pulse, 0.0), 1.25);
                    vec3 rc = mix(starRgbLight, vec3(1.0), 0.55 * dMix);
                    col = mix(mix(col, rc, clamp(ring * 0.80, 0.0, 1.0)), col + rc * ring * 1.15, dMix);
                }
            }
        }
    }

    // Exact 1px-antialiased rounded-corner SDF mask in physical display pixels
    vec2 halfBox = 0.5 * u_res;
    float cornerR = clamp(u_corner_frac * u_res.y, 0.0, halfBox.y);
    vec2 q = abs(v_uv * u_res - halfBox) - (halfBox - vec2(cornerR));
    float sdBox = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - cornerR;
    float cornerAlpha = invStep(0.65, -0.65, sdBox);

    fragColor = vec4(clamp(col, 0.0, 1.0), cornerAlpha);
}
