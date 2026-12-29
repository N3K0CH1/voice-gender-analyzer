in vec2 v_uv;
out vec4 fragColor;

uniform vec2 u_res;
uniform float u_time;
uniform float u_energy;
uniform float u_mood;     // 0.0 Female Orchid .. 0.5 Balanced Iris .. 1.0 Male Sapphire
uniform float u_mood_mix; // 0.0 idle studio atmosphere .. 1.0 analyzed/live vocal mood
uniform float u_dark;
uniform float u_record;
uniform float u_focus;
uniform float u_alert;
uniform vec2 u_orb_center;
uniform vec2 u_parallax;
uniform vec2 u_mouse;
uniform float u_accent;
uniform vec3 u_atmo_a;
uniform vec3 u_atmo_b;
uniform vec3 u_atmo_c;
uniform float u_glow;

float sq(float x) { return x * x; }

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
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
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = rot * p * 2.02 + vec2(1.7, 9.2);
        a *= 0.5;
    }
    return v;
}

vec3 semanticMoodColor(float mood, float dark) {
    vec3 fCol = mix(vec3(0.859, 0.153, 0.467), vec3(0.957, 0.447, 0.714), dark);
    vec3 bCol = mix(vec3(0.486, 0.227, 0.929), vec3(0.655, 0.545, 0.980), dark);
    vec3 mCol = mix(vec3(0.145, 0.388, 0.922), vec3(0.376, 0.647, 0.980), dark);
    return mood <= 0.5
        ? mix(fCol, bCol, mood * 2.0)
        : mix(bCol, mCol, (mood - 0.5) * 2.0);
}

void main() {
    vec2 uv = v_uv;
    float aspect = u_res.x / max(u_res.y, 1.0);
    vec2 p = (uv - 0.5) * vec2(aspect, 1.0) + u_parallax * 0.012;
    float t = u_time * (0.14 + u_energy * 0.14);

    vec3 cA = u_atmo_a;
    vec3 cB = u_atmo_b;
    vec3 cC = u_atmo_c;
    vec3 voiceRgb = semanticMoodColor(clamp(u_mood, 0.0, 1.0), u_dark);
    if (u_mood_mix > 0.01) {
        cC = mix(cC, voiceRgb, u_mood_mix * 0.55);
    }
    if (u_alert > 0.005) {
        cA = mix(cA, vec3(0.96, 0.24, 0.36), u_alert * 0.64);
        cB = mix(cB, vec3(0.76, 0.11, 0.26), u_alert * 0.68);
        cC = mix(cC, vec3(1.00, 0.42, 0.36), u_alert * 0.56);
    }
    vec3 gold = vec3(0.961, 0.725, 0.259);

    // Domain-warped optical caustic field
    vec2 q = vec2(
        fbm(p * 1.45 + vec2(t * 0.6, -t * 0.35)),
        fbm(p * 1.45 + vec2(-t * 0.45, t * 0.5) + 4.1)
    );
    float warp = fbm(p * 1.9 + q * 1.65 + vec2(t * 0.25, -t * 0.2));
    float caustic = pow(clamp(1.0 - abs(warp * 2.0 - 1.0), 0.0, 1.0), 3.2);
    float ribbon2 = pow(clamp(1.0 - abs(fbm(p * 2.4 - q * 1.3 + t * 0.3) * 2.0 - 1.0), 0.0, 1.0), 4.0);

    // Hero energy pool & gold breakthrough wave locked dead-center to live Slint Vocal Core
    vec2 pUi = (uv - 0.5) * vec2(aspect, 1.0);
    vec2 heroCenter = (vec2(u_orb_center.x, 1.0 - u_orb_center.y) - 0.5) * vec2(aspect, 1.0);
    float dHero = length(pUi - heroCenter);
    float heroPool = exp(-dHero * dHero * mix(2.2, 1.15, u_focus));
    float errVig = smoothstep(0.32, 1.05, length((uv - 0.5) * vec2(1.12, 1.0)));

    // Cursor subtle specular wash (unshifted pUi matches screen cursor coordinates)
    vec2 mp = (vec2(u_mouse.x, 1.0 - u_mouse.y) - 0.5) * vec2(aspect, 1.0);
    float mousePool = exp(-dot(pUi - mp, pUi - mp) * 4.5);

    // Scarce Champagne Gold breakthrough ring
    float recWave = 0.0;
    if (u_record > 0.01) {
        float rr = (1.0 - u_record) * 1.45;
        recWave = exp(-sq((dHero - rr) * 8.5)) * u_record;
    }

    float grain = (hash21(gl_FragCoord.xy + fract(u_time) * 7.0) - 0.5);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    vec3 darkRes = vec3(0.0);
    if (dMix > 0.001) {
        // OBSIDIAN STUDIO: pure neutral obsidian floor + restrained optical caustics
        vec3 bg = mix(vec3(0.031, 0.035, 0.051), vec3(0.051, 0.059, 0.086), smoothstep(0.0, 1.0, uv.y));
        float energy = (0.28 + u_energy * 0.52 + u_focus * 0.36) * clamp(u_glow, 0.0, 1.5);

        vec3 causticTint = mix(cA, cB, clamp(q.x * 1.15, 0.0, 1.0));
        causticTint = mix(causticTint, cC, clamp(ribbon2 * (0.45 + u_energy * 0.35), 0.0, 0.85));

        bg += causticTint * (caustic * 0.105 + ribbon2 * 0.070) * energy * (0.42 + heroPool * 1.15);
        vec3 heroCol = mix(mix(cA, cB, 0.55), voiceRgb, u_mood_mix * 0.48);
        bg += heroCol * heroPool * (0.075 + u_energy * 0.082);
        bg += cA * mousePool * 0.026;
        bg += vec3(0.70, 0.78, 0.95) * exp(-sq((1.0 - uv.y) * 9.0)) * 0.024;
        float goldPool = exp(-dHero * dHero * 7.2);
        bg += gold * (recWave * 0.28 + goldPool * u_record * 0.13);
        if (u_alert > 0.005) {
            float errPulse = 0.85 + 0.15 * sin(u_time * 7.5);
            bg = mix(bg, vec3(0.095, 0.024, 0.038), u_alert * 0.38);
            bg += vec3(0.94, 0.16, 0.28) * heroPool * (0.105 * errPulse) * u_alert;
            bg += vec3(0.60, 0.06, 0.12) * errVig * 0.16 * u_alert;
        }
        bg += vec3(grain * 0.015);
        darkRes = clamp(bg, 0.0, 1.0);
    }

    vec3 lightRes = vec3(0.0);
    if (dMix < 0.999) {
        // PORCELAIN PAPER: warm archival paper + sunlit glass-prism caustics + watercolor wash
        vec3 paper = mix(vec3(0.945, 0.933, 0.902), vec3(0.976, 0.969, 0.951), smoothstep(0.0, 1.0, uv.y));
        float energy = (0.30 + u_energy * 0.44 + u_focus * 0.26) * clamp(u_glow, 0.0, 1.5);

        vec3 paperWhite = vec3(0.975, 0.969, 0.952);
        vec3 washA = mix(paperWhite, cA, u_accent < 0.5 ? 0.28 : (u_accent > 3.5 ? 0.14 : 0.30));
        vec3 washB = mix(paperWhite, cB, u_accent < 0.5 ? 0.22 : (u_accent > 3.5 ? 0.12 : 0.24));
        vec3 washC = mix(paperWhite, cC, u_accent < 0.5 ? 0.24 : (u_accent > 3.5 ? 0.12 : 0.26));

        float prismDiag = sin((p.x * 2.2 - p.y * 1.4) * 3.1 + q.x * 2.6 + t * 0.8) * 0.5 + 0.5;
        vec3 prismTint = mix(washA, mix(washB, washC, prismDiag), clamp(q.y, 0.0, 1.0));

        float inkMask = (caustic * 0.24 + heroPool * 0.30 + ribbon2 * 0.12) * energy;
        vec3 col = mix(paper, prismTint, clamp(inkMask * 0.72, 0.0, 0.42));

        col += vec3(1.0, 0.99, 0.96) * heroPool * 0.035;
        float goldPoolL = exp(-dHero * dHero * 6.5);
        col = mix(col, vec3(0.995, 0.94, 0.78), clamp((recWave * 0.40 + goldPoolL * u_record * 0.16), 0.0, 0.34));
        if (u_alert > 0.005) {
            float errPulse = 0.85 + 0.15 * sin(u_time * 7.5);
            col = mix(col, vec3(0.996, 0.902, 0.916), clamp((0.18 + heroPool * 0.24 * errPulse + errVig * 0.15) * u_alert, 0.0, 0.38));
        }
        float fiber = (vnoise(gl_FragCoord.xy * 0.35) - 0.5) * 0.012 + grain * 0.008;
        col += vec3(fiber);
        lightRes = clamp(col, 0.0, 1.0);
    }

    fragColor = vec4(mix(lightRes, darkRes, dMix), 1.0);
}
