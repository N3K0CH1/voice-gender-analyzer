#!/usr/bin/env python3
"""Deterministic source-of-truth i18n compiler for Voice Gender & Acoustic Analyzer.

Reads human-editable JSON catalogs in crates/vga-core/i18n/{ui,ext,tables,coaching}.json
and crates/vga-core/i18n/ui_strings_manifest.json, and generates:
  1. crates/vga-core/src/i18n_data.rs (deduplicated zero-relocation STR_BLOB + u16 tables)
  2. crates/vga-ui/ui/ui_strings_gen.slint (Slint `export struct UiStrings`)
  3. crates/vga-ui/src/ui_strings_gen.rs (Rust `build_ui_strings()` mapper)

Usage:
    python3 scripts/gen_i18n.py          # regenerate all 3 generated files
    python3 scripts/gen_i18n.py --check  # exit non-zero if any generated file is out of date
"""

from __future__ import annotations

import json
import pathlib
import sys

LANGS = [
    "en", "de", "es", "fr", "it", "pt", "nl", "pl",
    "ru", "ja", "zh", "ko", "tr", "uk", "sv", "id",
]
LANG_NAMES = [
    "English", "Deutsch", "Español", "Français", "Italiano", "Português", "Nederlands", "Polski",
    "Русский", "日本語", "中文", "한국어", "Türkçe", "Українська", "Svenska", "Indonesia",
]
RPT_FOOTER_SUFFIX = [
    "  ·  by N3K0CH1",
    "  ·  von N3K0CH1",
    "  ·  por N3K0CH1",
    "  ·  par N3K0CH1",
    "  ·  di N3K0CH1",
    "  ·  por N3K0CH1",
    "  ·  door N3K0CH1",
    "  ·  autor: N3K0CH1",
    "  ·  автор: N3K0CH1",
    "  ·  Author: N3K0CH1",
    "  ·  作者 N3K0CH1",
    "  ·  제작 N3K0CH1",
    "  ·  geliştiren: N3K0CH1",
    "  ·  автор: N3K0CH1",
    "  ·  av N3K0CH1",
    "  ·  oleh N3K0CH1",
]


def rust_escape(s: str) -> str:
    out = []
    for ch in s:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20:
            out.append(f"\\u{{{ord(ch):x}}}")
        else:
            out.append(ch)
    return "".join(out)


class StringPool:
    def __init__(self) -> None:
        self.index: dict[str, int] = {}
        self.items: list[str] = []

    def intern(self, s: str) -> int:
        idx = self.index.get(s)
        if idx is None:
            idx = len(self.items)
            if idx > 65535:
                raise ValueError("StringPool exceeded u16 capacity (65535 unique strings)")
            self.index[s] = idx
            self.items.append(s)
        return idx

    def intern_16(self, mapping: dict[str, str], ctx: str) -> list[int]:
        row = []
        for lc in LANGS:
            if lc not in mapping:
                raise ValueError(f"Missing language '{lc}' in {ctx}")
            row.append(self.intern(mapping[lc]))
        return row


def fmt_1d(arr: list[int]) -> str:
    return "[" + ", ".join(str(x) for x in arr) + "]"


def generate(root: pathlib.Path) -> str:
    i18n_dir = root / "crates/vga-core/i18n"
    ui_cat = json.loads((i18n_dir / "ui.json").read_text(encoding="utf-8"))
    ext_cat = json.loads((i18n_dir / "ext.json").read_text(encoding="utf-8"))
    tables = json.loads((i18n_dir / "tables.json").read_text(encoding="utf-8"))
    coaching = json.loads((i18n_dir / "coaching.json").read_text(encoding="utf-8"))

    pool = StringPool()

    # Intern all tables in deterministic order
    ui_idx = [pool.intern_16(item["values"], f"ui:{item['key']}") for item in ui_cat]
    verdict_idx = [pool.intern_16(row, f"verdict[{i}]") for i, row in enumerate(tables["verdict"])]
    conf_idx = [pool.intern_16(row, f"conf[{i}]") for i, row in enumerate(tables["conf"])]
    passage_titles_idx = [pool.intern_16(row, f"passage_titles[{i}]") for i, row in enumerate(tables["passage_titles"])]
    passage_bodies_idx = [pool.intern_16(row, f"passage_bodies[{i}]") for i, row in enumerate(tables["passage_bodies"])]
    meas_fmt_pitch_beg_idx = pool.intern_16(tables["meas_fmt_pitch_beg"], "meas_fmt_pitch_beg")
    pillar_name_idx = [pool.intern_16(row, f"pillar_name[{i}]") for i, row in enumerate(tables["pillar_name"])]
    pillar_norms_idx = [pool.intern_16(row, f"pillar_norms[{i}]") for i, row in enumerate(tables["pillar_norms"])]
    pillar_msg_idx = [
        [pool.intern_16(slot, f"pillar_msg[{p}][{s}]") for s, slot in enumerate(p_slots)]
        for p, p_slots in enumerate(tables["pillar_msg"])
    ]
    pillar_sib_low_bw_idx = pool.intern_16(tables["pillar_sib_low_bw"], "pillar_sib_low_bw")
    sum_line1_idx = pool.intern_16(tables["sum_line1"], "sum_line1")
    sum_pitch_fmt_idx = pool.intern_16(tables["sum_pitch_fmt"], "sum_pitch_fmt")
    sum_vtl_fmt_idx = pool.intern_16(tables["sum_vtl_fmt"], "sum_vtl_fmt")
    sum_clues_pfx_idx = pool.intern_16(tables["sum_clues_pfx"], "sum_clues_pfx")
    join_and_idx = pool.intern_16(tables["join_and"], "join_and")

    coach_advice_idx = []
    for entry in coaching:
        vid = entry["id"]
        per_lang = []
        for lc in LANGS:
            ld = entry["langs"][lc]
            for field in ("title", "what_to_do", "exercise_title", "exercise_steps"):
                if not ld.get(field):
                    raise ValueError(f"Empty coaching field {vid}.{lc}.{field}")
            per_lang.append([
                pool.intern(ld["title"]),
                pool.intern(ld["what_to_do"]),
                pool.intern(ld["exercise_title"]),
                pool.intern(ld["exercise_steps"]),
            ])
        coach_advice_idx.append(per_lang)

    warn_idx = [pool.intern_16(row, f"warn[{i}]") for i, row in enumerate(tables["warn"])]
    diag_idx = [pool.intern_16(row, f"diag[{i}]") for i, row in enumerate(tables["diag"])]
    diag_male_basic_idx = pool.intern_16(tables["diag_male_basic"], "diag_male_basic")
    md_lbl_idx = [pool.intern_16(row, f"md_lbl[{i}]") for i, row in enumerate(tables["md_lbl"])]
    diag_noise_reduced_idx = pool.intern_16(tables["diag_noise_reduced"], "diag_noise_reduced")

    ds_list = ext_cat["ds"]
    x_list = ext_cat["x"]
    all_ext = ds_list + x_list
    ext_idx = [pool.intern_16(item["values"], f"ext:{item['key']}") for item in all_ext]

    # Build byte offsets for STR_BLOB
    offs: list[int] = [0]
    cur = 0
    for s in pool.items:
        cur += len(s.encode("utf-8"))
        offs.append(cur)

    lines: list[str] = [
        "// @generated by scripts/gen_i18n.py from crates/vga-core/i18n/*.json — DO NOT EDIT BY HAND.",
        "// Packed 16-language localization catalog (zero-relocation UTF-8 string pool + u16 index tables).",
        "",
        "pub const VGA_NUM_LANGS: usize = 16;",
        'pub const VGA_APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));',
        "",
        "// Primary UI string keys",
    ]
    for i, item in enumerate(ui_cat):
        lines.append(f"pub const {item['key']}: usize = {i};")
    lines.append(f"pub const U_KEY_COUNT: usize = {len(ui_cat)};")
    lines.append("")
    lines.append("// Extended UI & platform string keys")
    for i, item in enumerate(ds_list):
        lines.append(f"pub const {item['key']}: usize = {i};")
    lines.append(f"pub const DS_COUNT: usize = {len(ds_list)};")
    for j, item in enumerate(x_list):
        lines.append(f"pub const {item['key']}: usize = {len(ds_list) + j};")
    lines.append(f"pub const X_EXT_COUNT: usize = {len(all_ext)};")
    lines.append("")

    # CoachAdvice typed enum
    lines.append("/// Typed coaching advice catalog identifier (1:1 index into 16-language coaching table).")
    lines.append("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]")
    lines.append("#[repr(usize)]")
    lines.append("pub enum CoachAdvice {")
    for i, entry in enumerate(coaching):
        lines.append(f"    {entry['id']} = {i},")
    lines.append("}")
    lines.append("")
    lines.append("impl CoachAdvice {")
    lines.append(f"    pub const COUNT: usize = {len(coaching)};")
    lines.append(f"    pub const ALL: [Self; {len(coaching)}] = [")
    for entry in coaching:
        lines.append(f"        Self::{entry['id']},")
    lines.append("    ];")
    lines.append("}")
    lines.append("")

    codes_lit = ", ".join(f'"{c}"' for c in LANGS)
    names_lit = ", ".join(f'"{rust_escape(n)}"' for n in LANG_NAMES)
    lines.append(f"pub const VGA_LANG_CODES: [&str; 16] = [{codes_lit}];")
    lines.append(f"pub const VGA_LANG_NAMES: [&str; 16] = [{names_lit}];")
    lines.append("")
    lines.append("pub(crate) const VGA_RPT_FOOTER: [&str; 16] = [")
    for suf in RPT_FOOTER_SUFFIX:
        lines.append(
            f'    concat!("Voice Gender & Acoustic Analyzer v", env!("CARGO_PKG_VERSION"), "{rust_escape(suf)}"),'
        )
    lines.append("];")
    lines.append("")
    lines.append("#[inline]")
    lines.append("pub(crate) fn blob_str(id: u16) -> &'static str {")
    lines.append("    let i = id as usize;")
    lines.append("    let start = STR_OFFS[i] as usize;")
    lines.append("    let end = STR_OFFS[i + 1] as usize;")
    lines.append("    &STR_BLOB[start..end]")
    lines.append("}")
    lines.append("")

    # Chunk STR_BLOB cleanly (~160 chars per chunk)
    lines.append("static STR_BLOB: &str = concat!(")
    chunk_buf = ""
    for s in pool.items:
        esc = rust_escape(s)
        if chunk_buf and len(chunk_buf) + len(esc) > 160:
            lines.append(f'    "{chunk_buf}",')
            chunk_buf = esc
        else:
            chunk_buf += esc
    if chunk_buf:
        lines.append(f'    "{chunk_buf}",')
    lines.append(");")
    lines.append("")

    # Emit STR_OFFS
    lines.append(f"static STR_OFFS: [u32; {len(offs)}] = [")
    for i in range(0, len(offs), 16):
        chunk = ", ".join(str(x) for x in offs[i:i + 16])
        lines.append(f"    {chunk},")
    lines.append("];")
    lines.append("")

    def emit_2d(name: str, rows: list[list[int]]) -> None:
        lines.append(f"pub(crate) const {name}: [[u16; 16]; {len(rows)}] = [")
        for r in rows:
            lines.append(f"    {fmt_1d(r)},")
        lines.append("];")
        lines.append("")

    emit_2d("VGA_UI_STRS_IDX", ui_idx)
    emit_2d("VGA_VERDICT_TBL_IDX", verdict_idx)
    emit_2d("VGA_CONF_TBL_IDX", conf_idx)
    emit_2d("VGA_PASSAGE_TITLES_IDX", passage_titles_idx)
    emit_2d("VGA_PASSAGE_BODIES_IDX", passage_bodies_idx)
    lines.append(f"pub(crate) const VGA_MEAS_FMT_PITCH_BEG_IDX: [u16; 16] = {fmt_1d(meas_fmt_pitch_beg_idx)};")
    lines.append("")
    emit_2d("VGA_PILLAR_NAME_IDX", pillar_name_idx)
    emit_2d("VGA_PILLAR_NORMS_IDX", pillar_norms_idx)

    if len(pillar_msg_idx) != 5 or any(len(p) != 5 for p in pillar_msg_idx):
        raise ValueError(
            f"Expected 5x5 pillar_msg_idx shape, got {len(pillar_msg_idx)}x{[len(p) for p in pillar_msg_idx]}"
        )
    lines.append("pub(crate) const VGA_PILLAR_MSG_IDX: [[[u16; 16]; 5]; 5] = [")
    for p in pillar_msg_idx:
        lines.append("    [")
        for s in p:
            lines.append(f"        {fmt_1d(s)},")
        lines.append("    ],")
    lines.append("];")
    lines.append("")

    lines.append(f"pub(crate) const VGA_PILLAR_SIB_LOW_BW_IDX: [u16; 16] = {fmt_1d(pillar_sib_low_bw_idx)};")
    lines.append(f"pub(crate) const VGA_SUM_LINE1_IDX: [u16; 16] = {fmt_1d(sum_line1_idx)};")
    lines.append(f"pub(crate) const VGA_SUM_PITCH_FMT_IDX: [u16; 16] = {fmt_1d(sum_pitch_fmt_idx)};")
    lines.append(f"pub(crate) const VGA_SUM_VTL_FMT_IDX: [u16; 16] = {fmt_1d(sum_vtl_fmt_idx)};")
    lines.append(f"pub(crate) const VGA_SUM_CLUES_PFX_IDX: [u16; 16] = {fmt_1d(sum_clues_pfx_idx)};")
    lines.append(f"pub(crate) const VGA_JOIN_AND_IDX: [u16; 16] = {fmt_1d(join_and_idx)};")
    lines.append("")

    lines.append(f"pub(crate) const VGA_COACH_ADVICE_IDX: [[[u16; 4]; 16]; {len(coach_advice_idx)}] = [")
    for slot in coach_advice_idx:
        lines.append("    [")
        for lang_row in slot:
            lines.append(f"        {fmt_1d(lang_row)},")
        lines.append("    ],")
    lines.append("];")
    lines.append("")

    emit_2d("VGA_WARN_TBL_IDX", warn_idx)
    emit_2d("VGA_DIAG_TBL_IDX", diag_idx)
    lines.append(f"pub(crate) const VGA_DIAG_MALE_BASIC_IDX: [u16; 16] = {fmt_1d(diag_male_basic_idx)};")
    lines.append("")
    emit_2d("VGA_MD_LBL_IDX", md_lbl_idx)
    lines.append(f"pub(crate) const VGA_DIAG_NOISE_REDUCED_IDX: [u16; 16] = {fmt_1d(diag_noise_reduced_idx)};")
    lines.append("")
    emit_2d("VGA_EXT_STRS_IDX", ext_idx)

    return "\n".join(lines) + "\n"


def generate_ui_strings(root: pathlib.Path) -> tuple[str, str]:
    manifest_path = root / "crates/vga-core/i18n/ui_strings_manifest.json"
    entries = json.loads(manifest_path.read_text(encoding="utf-8"))

    # Load known symbol sets to catch typos and duplicate manifest fields early
    ui_json = json.loads((root / "crates/vga-core/i18n/ui.json").read_text(encoding="utf-8"))
    ext_json = json.loads((root / "crates/vga-core/i18n/ext.json").read_text(encoding="utf-8"))
    known_u = {item["key"] for item in ui_json}
    known_d = {item["key"] for item in ext_json["ds"]}
    known_x = {item["key"] for item in ext_json["x"]}

    seen_fields: set[str] = set()
    for item in entries:
        field = item["field"]
        if field in seen_fields:
            raise ValueError(f"Duplicate UiStrings field in manifest: {field}")
        seen_fields.add(field)

    # 1. Slint `UiStrings` struct
    slint_lines = [
        "// AUTO-GENERATED by scripts/gen_i18n.py from crates/vga-core/i18n/ui_strings_manifest.json",
        "// DO NOT EDIT DIRECTLY — run `python3 scripts/gen_i18n.py` after updating the manifest.",
        "",
        "export struct UiStrings {",
    ]
    for item in entries:
        slint_name = item["field"].replace("_", "-")
        slint_lines.append(f"    {slint_name}: string,")
    slint_lines.append("}")
    slint_out = "\n".join(slint_lines) + "\n"

    # 2. Rust `build_ui_strings()` mapper
    def parse_spec(spec: str) -> tuple[str, str]:
        if spec == "version":
            return ("ver", "VGA_APP_VERSION")
        if ":" not in spec:
            raise ValueError(
                f"Invalid ui_strings_manifest.json spec {spec!r} (expected 'kind:KEY' or 'version')"
            )
        kind, val = spec.split(":", 1)
        return (kind, val)

    imports: set[str] = set()
    body_lines: list[str] = []

    def rust_expr(spec: str) -> str:
        kind, val = parse_spec(spec)
        if kind == "u":
            if val not in known_u:
                raise ValueError(f"Unknown ui.json key `{val}` in ui_strings_manifest.json")
            imports.add(val)
            return f"u({val})"
        if kind == "d":
            if val not in known_d:
                raise ValueError(f"Unknown desktop ui.json key `{val}` in ui_strings_manifest.json")
            imports.add(val)
            return f"d({val})"
        if kind == "x":
            if val not in known_x:
                raise ValueError(f"Unknown ext.json key `{val}` in ui_strings_manifest.json")
            imports.add(val)
            return f"x({val})"
        if kind == "lit":
            return f'SharedString::from("{rust_escape(val)}")'
        if kind == "ver":
            imports.add("VGA_APP_VERSION")
            return "SharedString::from(VGA_APP_VERSION)"
        raise ValueError(f"Unknown UiStrings source spec: {spec}")

    for item in entries:
        field = item["field"]
        desk_expr = rust_expr(item["source"])
        if "android" in item:
            and_expr = rust_expr(item["android"])
            expr = f"if is_android {{ {and_expr} }} else {{ {desk_expr} }}"
        else:
            expr = desk_expr
        body_lines.append(f"        {field}: {expr},")

    rs_lines = [
        "// AUTO-GENERATED by scripts/gen_i18n.py from crates/vga-core/i18n/ui_strings_manifest.json",
        "// DO NOT EDIT DIRECTLY — run `python3 scripts/gen_i18n.py` after updating the manifest.",
        "",
        "use slint::SharedString;",
        "use vga_core::{",
        "    desk_str, ext_str, lang_idx, ui_str,",
    ]
    for sym in sorted(imports):
        rs_lines.append(f"    {sym},")
    rs_lines.extend([
        "};",
        "",
        "use crate::ui_model::UiPlatformProfile;",
        "use crate::UiStrings;",
        "",
        "pub fn build_ui_strings(lang: &str, profile: UiPlatformProfile) -> UiStrings {",
        "    let li = lang_idx(lang);",
        "    let u = |k: usize| SharedString::from(ui_str(li, k));",
        "    let d = |k: usize| SharedString::from(desk_str(li, k));",
        "    let x = |k: usize| SharedString::from(ext_str(li, k));",
        "    let is_android = profile == UiPlatformProfile::Android;",
        "    UiStrings {",
    ])
    rs_lines.extend(body_lines)
    rs_lines.extend([
        "    }",
        "}",
        "",
    ])
    return slint_out, "\n".join(rs_lines)


def main() -> int:
    root = pathlib.Path(__file__).resolve().parent.parent
    targets = [
        (root / "crates/vga-core/src/i18n_data.rs", generate(root)),
    ]
    ui_slint, ui_rs = generate_ui_strings(root)
    targets.append((root / "crates/vga-ui/ui/ui_strings_gen.slint", ui_slint))
    targets.append((root / "crates/vga-ui/src/ui_strings_gen.rs", ui_rs))

    if "--check" in sys.argv[1:]:
        stale = []
        for out_path, rendered in targets:
            current = out_path.read_text(encoding="utf-8") if out_path.is_file() else ""
            if current != rendered:
                stale.append(out_path.relative_to(root))
        if stale:
            print(
                "ERROR: Generated i18n files are out of sync with crates/vga-core/i18n/*.json:\n  - "
                + "\n  - ".join(str(p) for p in stale)
                + "\nRun: python3 scripts/gen_i18n.py",
                file=sys.stderr,
            )
            return 1
        print("OK: all generated i18n & UiStrings files match crates/vga-core/i18n/*.json")
        return 0
    for out_path, rendered in targets:
        out_path.write_text(rendered, encoding="utf-8")
        print(f"Generated {out_path} ({len(rendered):,} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
