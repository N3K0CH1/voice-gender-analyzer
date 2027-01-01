//! 16-language localization helpers, typed domain enums, and safe printf-template formatting.

pub use crate::i18n_data::{
    DS_COUNT, U_KEY_COUNT, VGA_APP_VERSION, VGA_LANG_CODES, VGA_LANG_NAMES, VGA_NUM_LANGS,
    X_EXT_COUNT, *,
};

use crate::i18n_data::{
    blob_str, VGA_COACH_ADVICE_IDX, VGA_CONF_TBL_IDX, VGA_DIAG_MALE_BASIC_IDX,
    VGA_DIAG_NOISE_REDUCED_IDX, VGA_DIAG_TBL_IDX, VGA_EXT_STRS_IDX, VGA_JOIN_AND_IDX,
    VGA_MD_LBL_IDX, VGA_MEAS_FMT_PITCH_BEG_IDX, VGA_PASSAGE_BODIES_IDX, VGA_PASSAGE_TITLES_IDX,
    VGA_PILLAR_MSG_IDX, VGA_PILLAR_NAME_IDX, VGA_PILLAR_NORMS_IDX, VGA_PILLAR_SIB_LOW_BW_IDX,
    VGA_RPT_FOOTER, VGA_SUM_CLUES_PFX_IDX, VGA_SUM_LINE1_IDX, VGA_SUM_PITCH_FMT_IDX,
    VGA_SUM_VTL_FMT_IDX, VGA_UI_STRS_IDX, VGA_VERDICT_TBL_IDX, VGA_WARN_TBL_IDX,
};

/// Typed supported UI language (0..15).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum Lang {
    #[default]
    En = 0,
    De = 1,
    Es = 2,
    Fr = 3,
    It = 4,
    Pt = 5,
    Nl = 6,
    Pl = 7,
    Ru = 8,
    Ja = 9,
    Zh = 10,
    Ko = 11,
    Tr = 12,
    Uk = 13,
    Sv = 14,
    Id = 15,
}

impl Lang {
    pub const ALL: [Self; VGA_NUM_LANGS] = [
        Self::En,
        Self::De,
        Self::Es,
        Self::Fr,
        Self::It,
        Self::Pt,
        Self::Nl,
        Self::Pl,
        Self::Ru,
        Self::Ja,
        Self::Zh,
        Self::Ko,
        Self::Tr,
        Self::Uk,
        Self::Sv,
        Self::Id,
    ];

    #[inline]
    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Self::En)
    }

    #[inline]
    pub fn from_str_lossy(lang: &str) -> Self {
        Self::from_index(lang_idx(lang))
    }

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub fn code(self) -> &'static str {
        VGA_LANG_CODES[self as usize]
    }

    #[inline]
    pub fn name(self) -> &'static str {
        VGA_LANG_NAMES[self as usize]
    }
}

/// Strictly opt-in voice coaching goal (empty / unset = privacy-locked).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum CoachingGoal {
    #[default]
    None,
    Female,
    Male,
    Nonbinary,
}

impl CoachingGoal {
    #[inline]
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim() {
            "female" => Self::Female,
            "male" => Self::Male,
            "nonbinary" => Self::Nonbinary,
            _ => Self::None,
        }
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Female => "female",
            Self::Male => "male",
            Self::Nonbinary => "nonbinary",
        }
    }

    #[inline]
    pub fn is_active(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// Explanation detail mode for Overview & Reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ExplanationMode {
    #[default]
    Combined,
    Beginner,
    Expert,
}

impl ExplanationMode {
    #[inline]
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim() {
            "beginner" => Self::Beginner,
            "expert" => Self::Expert,
            _ => Self::Combined,
        }
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Combined => "combined",
            Self::Beginner => "beginner",
            Self::Expert => "expert",
        }
    }
}

/// Zero-allocation locale/code resolver (e.g. `"de_DE.UTF-8"`, `"zh-CN"`, `"in_ID"`, `"ua"`) -> `[0..15]`.
pub fn lang_idx(lang: &str) -> usize {
    if lang.is_empty() {
        return 0;
    }
    let prefix = lang.split(['_', '-', '.', '@']).next().unwrap_or("");
    // Match up to 7 ASCII chars without allocating
    let mut end = 0usize;
    for (chars, (byte_i, ch)) in prefix.char_indices().enumerate() {
        if chars >= 7 {
            break;
        }
        end = byte_i + ch.len_utf8();
    }
    let p = &prefix[..end];
    if p.eq_ignore_ascii_case("in") {
        return 15; // Legacy ISO/Java Indonesian code "in" -> "id"
    }
    if p.eq_ignore_ascii_case("ua") {
        return 13; // Common alias "ua" -> "uk"
    }
    for (i, &code) in VGA_LANG_CODES.iter().enumerate() {
        if p.eq_ignore_ascii_case(code) {
            return i;
        }
    }
    0
}

#[inline]
pub fn normalize_lang(lang: &str) -> &'static str {
    VGA_LANG_CODES[lang_idx(lang)]
}

#[inline]
fn clamp_li(li: usize) -> usize {
    if li < VGA_NUM_LANGS { li } else { 0 }
}

pub fn ui_str(li: usize, key: usize) -> &'static str {
    if key >= U_KEY_COUNT {
        return "";
    }
    let idx = clamp_li(li);
    if key == U_RPT_FOOTER {
        return VGA_RPT_FOOTER[idx];
    }
    let s = blob_str(VGA_UI_STRS_IDX[key][idx]);
    if s.is_empty() {
        blob_str(VGA_UI_STRS_IDX[key][0])
    } else {
        s
    }
}

pub fn ext_str(li: usize, key: usize) -> &'static str {
    if key >= X_EXT_COUNT {
        return "";
    }
    let idx = clamp_li(li);
    let s = blob_str(VGA_EXT_STRS_IDX[key][idx]);
    if s.is_empty() {
        blob_str(VGA_EXT_STRS_IDX[key][0])
    } else {
        s
    }
}

#[inline]
pub fn desk_str(li: usize, key: usize) -> &'static str {
    if key >= DS_COUNT {
        return "";
    }
    ext_str(li, key)
}

#[inline]
pub fn det_key_str(li: usize, row: usize) -> &'static str {
    if row >= 14 {
        return "";
    }
    ext_str(li, X_DET_KEY_0 + row)
}

/// Look up `(title, what_to_do, exercise_title, exercise_steps)` for any `CoachAdvice` across all 16 languages.
#[inline]
pub fn coach_advice_texts(
    advice: CoachAdvice,
    li: usize,
) -> (&'static str, &'static str, &'static str, &'static str) {
    let idx = clamp_li(li);
    let ids = VGA_COACH_ADVICE_IDX[advice as usize][idx];
    (
        blob_str(ids[0]),
        blob_str(ids[1]),
        blob_str(ids[2]),
        blob_str(ids[3]),
    )
}

pub fn tr_verdict(code: &str, lang: &str) -> &'static str {
    let li = lang_idx(lang);
    let row = match code {
        "v_likely_f" => 0,
        "v_leaning_f" => 1,
        "v_likely_m" => 2,
        "v_leaning_m" => 3,
        _ => 4,
    };
    blob_str(VGA_VERDICT_TBL_IDX[row][li])
}

pub fn tr_conf(code: &str, lang: &str) -> &'static str {
    let li = lang_idx(lang);
    let row = match code {
        "c_high" => 0,
        "c_mod" => 1,
        _ => 2,
    };
    blob_str(VGA_CONF_TBL_IDX[row][li])
}

pub fn get_passage_title(lang: &str, idx: usize) -> &'static str {
    let li = lang_idx(lang);
    let p = if idx < 4 { idx } else { 3 };
    blob_str(VGA_PASSAGE_TITLES_IDX[p][li])
}

pub fn get_passage_body(lang: &str, idx: usize) -> &'static str {
    let li = lang_idx(lang);
    let p = if idx < 4 { idx } else { 3 };
    blob_str(VGA_PASSAGE_BODIES_IDX[p][li])
}

#[inline]
pub fn meas_fmt_pitch_beg(li: usize) -> &'static str {
    blob_str(VGA_MEAS_FMT_PITCH_BEG_IDX[clamp_li(li)])
}

#[inline]
pub fn pillar_name(idx: usize, li: usize) -> &'static str {
    if idx >= 5 {
        return "";
    }
    blob_str(VGA_PILLAR_NAME_IDX[idx][clamp_li(li)])
}

#[inline]
pub fn pillar_norms(idx: usize, li: usize) -> &'static str {
    if idx >= 5 {
        return "";
    }
    blob_str(VGA_PILLAR_NORMS_IDX[idx][clamp_li(li)])
}

#[inline]
pub fn pillar_msg(pillar: usize, slot: usize, li: usize) -> &'static str {
    if pillar >= 5 || slot >= 5 {
        return "";
    }
    blob_str(VGA_PILLAR_MSG_IDX[pillar][slot][clamp_li(li)])
}

#[inline]
pub fn pillar_sib_low_bw(li: usize) -> &'static str {
    blob_str(VGA_PILLAR_SIB_LOW_BW_IDX[clamp_li(li)])
}

#[inline]
pub fn sum_line1(li: usize) -> &'static str {
    blob_str(VGA_SUM_LINE1_IDX[clamp_li(li)])
}

#[inline]
pub fn sum_pitch_fmt(li: usize) -> &'static str {
    blob_str(VGA_SUM_PITCH_FMT_IDX[clamp_li(li)])
}

#[inline]
pub fn sum_vtl_fmt(li: usize) -> &'static str {
    blob_str(VGA_SUM_VTL_FMT_IDX[clamp_li(li)])
}

#[inline]
pub fn sum_clues_pfx(li: usize) -> &'static str {
    blob_str(VGA_SUM_CLUES_PFX_IDX[clamp_li(li)])
}

#[inline]
pub fn join_and(li: usize) -> &'static str {
    blob_str(VGA_JOIN_AND_IDX[clamp_li(li)])
}

#[inline]
pub fn warn_str(slot: usize, li: usize) -> &'static str {
    if slot >= 3 {
        return "";
    }
    blob_str(VGA_WARN_TBL_IDX[slot][clamp_li(li)])
}

#[inline]
pub fn diag_str(slot: usize, li: usize) -> &'static str {
    if slot >= 9 {
        return "";
    }
    blob_str(VGA_DIAG_TBL_IDX[slot][clamp_li(li)])
}

#[inline]
pub fn diag_male_basic(li: usize) -> &'static str {
    blob_str(VGA_DIAG_MALE_BASIC_IDX[clamp_li(li)])
}

#[inline]
pub fn diag_noise_reduced(li: usize) -> &'static str {
    blob_str(VGA_DIAG_NOISE_REDUCED_IDX[clamp_li(li)])
}

#[inline]
pub fn md_lbl(slot: usize, li: usize) -> &'static str {
    if slot >= 6 {
        return "";
    }
    blob_str(VGA_MD_LBL_IDX[slot][clamp_li(li)])
}

/// Argument enum for safe C-style `printf` template formatting across localized strings.
#[derive(Clone, Copy)]
pub enum FmtArg<'a> {
    Str(&'a str),
    Int(i64),
    Float(f64),
}

/// Safely format a C `printf`-style localized template (supporting `%%`, `%s`, `%d`, `%i`, `%u`,
/// `%f`, `%+f`, `%.Nf`, `%+.Nf`, `%g`, `%02d`) without any unsafe varargs or panics.
pub fn fmt_c_template(tmpl: &str, args: &[FmtArg<'_>]) -> String {
    let bytes = tmpl.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n + 32);
    let mut i = 0usize;
    let mut arg_idx = 0usize;

    while i < n {
        if bytes[i] != b'%' {
            if let Some(ch) = tmpl[i..].chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
            continue;
        }
        if i + 1 < n && bytes[i + 1] == b'%' {
            out.push('%');
            i += 2;
            continue;
        }
        let mut j = i + 1;
        let mut plus_sign = false;
        let mut zero_pad = false;
        while j < n && matches!(bytes[j], b'-' | b'+' | b'0' | b'#') {
            if bytes[j] == b'+' {
                plus_sign = true;
            } else if bytes[j] == b'0' {
                zero_pad = true;
            }
            j += 1;
        }
        let w_start = j;
        while j < n && bytes[j].is_ascii_digit() {
            j += 1;
        }
        let width: Option<usize> = if j > w_start {
            tmpl[w_start..j].parse::<usize>().ok().map(|w| w.min(64))
        } else {
            None
        };
        let mut prec: Option<usize> = None;
        if j < n && bytes[j] == b'.' {
            j += 1;
            let p_start = j;
            while j < n && bytes[j].is_ascii_digit() {
                j += 1;
            }
            prec = Some(if j > p_start {
                tmpl[p_start..j].parse::<usize>().unwrap_or(0).min(16)
            } else {
                0
            });
        }
        while j < n && matches!(bytes[j], b'l' | b'z' | b'h') {
            j += 1;
        }
        if j < n && matches!(bytes[j], b's' | b'd' | b'i' | b'u' | b'f' | b'g') {
            let conv = bytes[j];
            let arg = args.get(arg_idx).copied();
            arg_idx += 1;
            match (conv, arg) {
                (b's', Some(FmtArg::Str(s))) => {
                    out.push_str(&pad_formatted(s, width, false, false));
                }
                (b's', Some(FmtArg::Int(v))) => {
                    out.push_str(&pad_formatted(&v.to_string(), width, false, false));
                }
                (b's', Some(FmtArg::Float(v))) => {
                    let fv = if v.is_finite() && v != 0.0 { v } else { 0.0 };
                    let mut s = format!("{fv:.1}");
                    if s.starts_with('-') && s[1..].bytes().all(|b| b == b'0' || b == b'.') {
                        s = s[1..].to_string();
                    }
                    out.push_str(&pad_formatted(&s, width, false, false));
                }
                (b'd' | b'i', Some(FmtArg::Int(v))) => {
                    let s = match (plus_sign, zero_pad, width) {
                        (true, true, Some(w)) => format!("{v:+0w$}"),
                        (true, false, Some(w)) => format!("{v:+w$}"),
                        (true, _, None) => format!("{v:+}"),
                        (false, true, Some(w)) => format!("{v:0w$}"),
                        (false, false, Some(w)) => format!("{v:w$}"),
                        (false, _, None) => format!("{v}"),
                    };
                    out.push_str(&s);
                }
                (b'd' | b'i', Some(FmtArg::Float(v))) => {
                    let iv = if v.is_finite() { v.round() as i64 } else { 0 };
                    let s = match (plus_sign, zero_pad, width) {
                        (true, true, Some(w)) => format!("{iv:+0w$}"),
                        (true, false, Some(w)) => format!("{iv:+w$}"),
                        (true, _, None) => format!("{iv:+}"),
                        (false, true, Some(w)) => format!("{iv:0w$}"),
                        (false, false, Some(w)) => format!("{iv:w$}"),
                        (false, _, None) => format!("{iv}"),
                    };
                    out.push_str(&s);
                }
                (b'u', Some(FmtArg::Int(v))) => {
                    let uv = v as u64;
                    let s = match (zero_pad, width) {
                        (true, Some(w)) => format!("{uv:0w$}"),
                        (false, Some(w)) => format!("{uv:w$}"),
                        (_, None) => format!("{uv}"),
                    };
                    out.push_str(&s);
                }
                (b'u', Some(FmtArg::Float(v))) => {
                    let uv = if v.is_finite() && v > 0.0 {
                        v.round() as u64
                    } else {
                        0
                    };
                    let s = match (zero_pad, width) {
                        (true, Some(w)) => format!("{uv:0w$}"),
                        (false, Some(w)) => format!("{uv:w$}"),
                        (_, None) => format!("{uv}"),
                    };
                    out.push_str(&s);
                }
                (b'f', Some(FmtArg::Float(v))) => {
                    let fv = if v.is_finite() && v != 0.0 { v } else { 0.0 };
                    let p = prec.unwrap_or(6);
                    let mut s = if plus_sign {
                        format!("{fv:+.p$}")
                    } else {
                        format!("{fv:.p$}")
                    };
                    if s.starts_with('-') && s[1..].bytes().all(|b| b == b'0' || b == b'.') {
                        if plus_sign {
                            s = format!("+{}", &s[1..]);
                        } else {
                            s = s[1..].to_string();
                        }
                    }
                    out.push_str(&pad_formatted(&s, width, zero_pad, true));
                }
                (b'f', Some(FmtArg::Int(v))) => {
                    let fv = v as f64;
                    let p = prec.unwrap_or(0);
                    let s = if plus_sign {
                        format!("{fv:+.p$}")
                    } else {
                        format!("{fv:.p$}")
                    };
                    out.push_str(&pad_formatted(&s, width, zero_pad, true));
                }
                (b'g', Some(FmtArg::Float(v))) => {
                    let s = fmt_general_float(v, prec.unwrap_or(6), plus_sign);
                    out.push_str(&pad_formatted(&s, width, zero_pad, true));
                }
                (b'g', Some(FmtArg::Int(v))) => {
                    let s = fmt_general_float(v as f64, prec.unwrap_or(6), plus_sign);
                    out.push_str(&pad_formatted(&s, width, zero_pad, true));
                }
                _ => {}
            }
            i = j + 1;
        } else {
            out.push('%');
            i += 1;
        }
    }
    out
}

fn pad_formatted(s: &str, width: Option<usize>, zero_pad: bool, numeric: bool) -> String {
    let Some(w) = width else {
        return s.to_string();
    };
    let char_len = s.chars().count();
    if char_len >= w {
        return s.to_string();
    }
    let pad = w - char_len;
    let mut out = String::with_capacity(s.len() + pad);
    if numeric && zero_pad {
        if let Some(rest) = s.strip_prefix(['+', '-']) {
            out.push(s.as_bytes()[0] as char);
            for _ in 0..pad {
                out.push('0');
            }
            out.push_str(rest);
            return out;
        }
        for _ in 0..pad {
            out.push('0');
        }
        out.push_str(s);
    } else {
        for _ in 0..pad {
            out.push(' ');
        }
        out.push_str(s);
    }
    out
}

fn fmt_general_float(v: f64, sig_digits: usize, plus_sign: bool) -> String {
    let fv = if v.is_finite() && v != 0.0 { v } else { 0.0 };
    if fv == 0.0 {
        return if plus_sign {
            "+0".to_string()
        } else {
            "0".to_string()
        };
    }
    let p = sig_digits.max(1);
    let dec_sci = p - 1;
    let abs_v = fv.abs();
    let sign = if fv.is_sign_negative() {
        "-"
    } else if plus_sign {
        "+"
    } else {
        ""
    };
    // Follow ISO C99 §7.19.6.1p8: round to `p` significant digits in scientific form first so
    // the fixed-vs-scientific decision uses the post-rounding exponent `exp_post`.
    let raw_sci = format!("{abs_v:.dec_sci$e}");
    let Some((mant, exp_part)) = raw_sci.split_once('e') else {
        return format!("{sign}{raw_sci}");
    };
    let exp_post: i32 = exp_part.parse().unwrap_or(0);

    if exp_post < -4 || exp_post >= (p as i32) {
        let trimmed = if mant.contains('.') {
            mant.trim_end_matches('0').trim_end_matches('.')
        } else {
            mant
        };
        format!("{sign}{trimmed}e{exp_post:+03}")
    } else {
        let digits: String = mant.chars().filter(|&c| c != '.').collect();
        if exp_post >= 0 {
            let int_len = (exp_post as usize) + 1;
            let (int_part, frac_part) = if int_len <= digits.len() {
                digits.split_at(int_len)
            } else {
                (digits.as_str(), "")
            };
            let frac_trimmed = frac_part.trim_end_matches('0');
            if frac_trimmed.is_empty() {
                format!("{sign}{int_part}")
            } else {
                format!("{sign}{int_part}.{frac_trimmed}")
            }
        } else {
            let leading_zeros = (-exp_post - 1) as usize;
            let mut frac = String::with_capacity(leading_zeros + digits.len());
            for _ in 0..leading_zeros {
                frac.push('0');
            }
            frac.push_str(&digits);
            let frac_trimmed = frac.trim_end_matches('0');
            if frac_trimmed.is_empty() {
                format!("{sign}0")
            } else {
                format!("{sign}0.{frac_trimmed}")
            }
        }
    }
}
