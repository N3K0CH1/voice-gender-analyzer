//! 16-language localization helpers and safe printf-template formatting.

pub use crate::i18n_data::*;

/// Resolve a language code or locale string (e.g. "de_DE.UTF-8", "zh-CN", "in_ID", "ua") to `[0..15]`.
pub fn lang_idx(lang: &str) -> usize {
    if lang.is_empty() {
        return 0;
    }
    let prefix = lang
        .split(['_', '-', '.', '@'])
        .next()
        .unwrap_or("")
        .chars()
        .take(7)
        .collect::<String>()
        .to_ascii_lowercase();
    if prefix == "in" {
        return 15; // Legacy ISO/Java Indonesian code "in" -> "id"
    }
    if prefix == "ua" {
        return 13; // Common alias "ua" -> "uk"
    }
    for (i, &code) in VGA_LANG_CODES.iter().enumerate() {
        if prefix == code {
            return i;
        }
    }
    0
}

pub fn normalize_lang(lang: &str) -> &'static str {
    VGA_LANG_CODES[lang_idx(lang)]
}

pub fn ui_str(li: usize, key: usize) -> &'static str {
    if key >= U_KEY_COUNT {
        return "";
    }
    let idx = if li < VGA_NUM_LANGS { li } else { 0 };
    let s = VGA_UI_STRS[key][idx];
    if s.is_empty() {
        VGA_UI_STRS[key][0]
    } else {
        s
    }
}

pub fn ext_str(li: usize, key: usize) -> &'static str {
    if key >= X_EXT_COUNT {
        return "";
    }
    let idx = if li < VGA_NUM_LANGS { li } else { 0 };
    let s = VGA_EXT_STRS[key][idx];
    if s.is_empty() {
        VGA_EXT_STRS[key][0]
    } else {
        s
    }
}

pub fn desk_str(li: usize, key: usize) -> &'static str {
    if key >= DS_COUNT {
        return "";
    }
    ext_str(li, key)
}

pub fn det_key_str(li: usize, row: usize) -> &'static str {
    if row >= 14 {
        return "";
    }
    ext_str(li, X_DET_KEY_0 + row)
}

pub fn coach_str(slot: usize, li: usize, field: usize) -> &'static str {
    if slot >= 12 || !(2..VGA_NUM_LANGS).contains(&li) || field >= 3 {
        return "";
    }
    VGA_COACH_TR[slot][li - 2][field]
}

pub fn coach_extra_str(slot: usize, li: usize, field: usize) -> &'static str {
    if slot >= 13 || !(2..VGA_NUM_LANGS).contains(&li) || field >= 3 {
        return "";
    }
    VGA_COACH_EXTRA_TR[slot][li - 2][field]
}

pub fn nb_dir_str(slot: usize, li: usize, field: usize) -> &'static str {
    if slot >= 5 || !(2..VGA_NUM_LANGS).contains(&li) || field >= 3 {
        return "";
    }
    VGA_NB_DIR_TR[slot][li - 2][field]
}

pub fn coach_dir2_str(slot: usize, li: usize, field: usize) -> &'static str {
    if slot >= 6 || !(2..VGA_NUM_LANGS).contains(&li) || field >= 3 {
        return "";
    }
    VGA_COACH_DIR2_TR[slot][li - 2][field]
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
    VGA_VERDICT_TBL[row][li]
}

pub fn tr_conf(code: &str, lang: &str) -> &'static str {
    let li = lang_idx(lang);
    let row = match code {
        "c_high" => 0,
        "c_mod" => 1,
        _ => 2,
    };
    VGA_CONF_TBL[row][li]
}

pub fn get_passage_title(lang: &str, idx: usize) -> &'static str {
    let li = lang_idx(lang);
    let p = if idx < 4 { idx } else { 3 };
    VGA_PASSAGE_TITLES[p][li]
}

pub fn get_passage_body(lang: &str, idx: usize) -> &'static str {
    let li = lang_idx(lang);
    let p = if idx < 4 { idx } else { 3 };
    VGA_PASSAGE_BODIES[p][li]
}

/// Argument enum for safe C-style `printf` template formatting across localized strings.
#[derive(Clone, Copy)]
pub enum FmtArg<'a> {
    Str(&'a str),
    Int(i64),
    Float(f64),
}

/// Safely format a C `printf`-style localized template (supporting `%%`, `%s`, `%d`, `%i`, `%u`,
/// `%f`, `%+f`, `%.Nf`, `%+.Nf`, `%02d`) without any unsafe varargs or panics.
pub fn fmt_c_template(tmpl: &str, args: &[FmtArg<'_>]) -> String {
    let bytes = tmpl.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n + 32);
    let mut i = 0usize;
    let mut arg_idx = 0usize;

    while i < n {
        if bytes[i] != b'%' {
            // Advance by full UTF-8 char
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
                (b's', Some(FmtArg::Str(s))) => out.push_str(s),
                (b's', Some(FmtArg::Int(v))) => out.push_str(&v.to_string()),
                (b's', Some(FmtArg::Float(v))) => {
                    let fv = if v.is_finite() && v != 0.0 { v } else { 0.0 };
                    let mut s = format!("{fv:.1}");
                    if s.starts_with('-') && s[1..].bytes().all(|b| b == b'0' || b == b'.') {
                        s = s[1..].to_string();
                    }
                    out.push_str(&s);
                }
                (b'd' | b'i' | b'u', Some(FmtArg::Int(v))) => {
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
                (b'd' | b'i' | b'u', Some(FmtArg::Float(v))) => {
                    let iv = if v.is_finite() { v.round() as i64 } else { 0 };
                    if plus_sign {
                        out.push_str(&format!("{iv:+}"));
                    } else {
                        out.push_str(&format!("{iv}"));
                    }
                }
                (b'f' | b'g', Some(FmtArg::Float(v))) => {
                    let fv = if v.is_finite() && v != 0.0 { v } else { 0.0 };
                    let p = prec.unwrap_or(6);
                    let mut s = if plus_sign {
                        format!("{fv:+.p$}")
                    } else {
                        format!("{fv:.p$}")
                    };
                    // Avoid "-0", "-0.0", "-0.000..." jitter while preserving '+' when plus_sign is set
                    if s.starts_with('-') && s[1..].bytes().all(|b| b == b'0' || b == b'.') {
                        if plus_sign {
                            s = format!("+{}", &s[1..]);
                        } else {
                            s = s[1..].to_string();
                        }
                    }
                    out.push_str(&s);
                }
                (b'f' | b'g', Some(FmtArg::Int(v))) => {
                    let fv = v as f64;
                    let p = prec.unwrap_or(0);
                    if plus_sign {
                        out.push_str(&format!("{fv:+.p$}"));
                    } else {
                        out.push_str(&format!("{fv:.p$}"));
                    }
                }
                _ => {}
            }
            i = j + 1;
        } else {
            // Standalone literal '%' (e.g. "100% Female")
            out.push('%');
            i += 1;
        }
    }
    out
}
