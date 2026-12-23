#!/usr/bin/env python3
"""Compiles win_main.c -> ELF at 0x140000000 (--emit-relocs) and packs a full ASLR PE32+ Windows x86-64 .exe."""
import pathlib
import struct
import subprocess
import sys
import tempfile
from collections import defaultdict

BASE_ADDR = 0x140000000
SECT_ALIGN = 0x1000
FILE_ALIGN = 0x200

def align_up(val: int, align: int) -> int:
    return (val + align - 1) & ~(align - 1)

def parse_elf_and_relocs(elf_path: str):
    raw = pathlib.Path(elf_path).read_bytes()
    (
        e_ident, e_type, e_machine, e_version, e_entry, e_phoff, e_shoff,
        e_flags, e_ehsize, e_phentsize, e_phnum, e_shentsize, e_shnum, e_shstrndx
    ) = struct.unpack_from("<16sHHIQQQIHHHHHH", raw, 0)
    assert e_ident[:4] == b"\x7fELF", "Not an ELF binary"

    shdrs = []
    for i in range(e_shnum):
        off = e_shoff + i * e_shentsize
        sh = struct.unpack_from("<IIQQQQIIQQ", raw, off)
        shdrs.append({
            "idx": i,
            "sh_name": sh[0], "sh_type": sh[1], "sh_flags": sh[2],
            "sh_addr": sh[3], "sh_offset": sh[4], "sh_size": sh[5],
            "sh_link": sh[6], "sh_info": sh[7], "sh_addralign": sh[8],
            "sh_entsize": sh[9],
        })

    strtab = raw[shdrs[e_shstrndx]["sh_offset"] : shdrs[e_shstrndx]["sh_offset"] + shdrs[e_shstrndx]["sh_size"]]
    def get_name(idx: int) -> str:
        end = strtab.find(b"\x00", idx)
        return strtab[idx:end].decode("ascii", errors="replace")

    sections = {}
    syms = {}
    reloc_rvas_dir64 = []
    func_ranges = []
    text_idx = -1

    for i, sh in enumerate(shdrs):
        sh["name"] = get_name(sh["sh_name"])
        if sh["name"] == ".text":
            text_idx = i

    for sh in shdrs:
        name = sh["name"]
        if (sh["sh_flags"] & 0x2) and sh["sh_size"] > 0:  # SHF_ALLOC
            data = b"" if sh["sh_type"] == 8 else raw[sh["sh_offset"] : sh["sh_offset"] + sh["sh_size"]]
            sections[name] = {
                "name": name,
                "addr": sh["sh_addr"],
                "size": sh["sh_size"],
                "type": sh["sh_type"],
                "flags": sh["sh_flags"],
                "data": data,
            }
        elif sh["sh_type"] == 2:  # SHT_SYMTAB
            s_str = raw[shdrs[sh["sh_link"]]["sh_offset"] : shdrs[sh["sh_link"]]["sh_offset"] + shdrs[sh["sh_link"]]["sh_size"]]
            n_syms = sh["sh_size"] // sh["sh_entsize"]
            for s in range(n_syms):
                soff = sh["sh_offset"] + s * sh["sh_entsize"]
                st_name, st_info, st_other, st_shndx, st_value, st_size = struct.unpack_from("<IBBHQQ", raw, soff)
                if st_name:
                    e = s_str.find(b"\x00", st_name)
                    sname = s_str[st_name:e].decode("ascii", errors="replace")
                    syms[sname] = st_value
                if (st_info & 0x0F) == 2 and st_shndx == text_idx and st_size > 0:
                    func_ranges.append((st_value - BASE_ADDR, st_size))
        elif sh["sh_type"] == 4:  # SHT_RELA (--emit-relocs)
            target_sec = shdrs[sh["sh_info"]]
            tname = target_sec["name"]
            if tname not in (".text", ".rdata", ".data"):
                continue
            n_rel = sh["sh_size"] // sh["sh_entsize"]
            for r in range(n_rel):
                roff = sh["sh_offset"] + r * sh["sh_entsize"]
                r_offset, r_info, r_addend = struct.unpack_from("<QQq", raw, roff)
                r_type = r_info & 0xFFFFFFFF
                if r_type == 1:  # R_X86_64_64 (absolute 64-bit VMA pointer)
                    reloc_rvas_dir64.append(r_offset - BASE_ADDR)
                elif r_type in (0, 2, 4, 9, 41, 42):
                    # NONE / PC32 / PLT32 / GOTPCREL / GOTPCRELX / REX_GOTPCRELX -> all RIP-relative in code
                    pass
                else:
                    raise RuntimeError(f"Unexpected relocation type {r_type} in {tname} at {r_offset:#x}")

    func_ranges.sort()
    return e_entry, sections, syms, sorted(set(reloc_rvas_dir64)), func_ranges

def encode_pe_reloc_section(dir64_rvas):
    if not dir64_rvas:
        # Emit minimal valid 12-byte dummy block if zero relocs exist
        return struct.pack("<IIHH", 0x1000, 12, 0, 0)
    pages = defaultdict(list)
    for rva in dir64_rvas:
        pages[rva & ~0xFFF].append(rva & 0xFFF)
    out = bytearray()
    for page_rva in sorted(pages):
        offs = sorted(pages[page_rva])
        entries = [(10 << 12) | off for off in offs]  # IMAGE_REL_BASED_DIR64 = 10
        if len(entries) % 2 == 1:
            entries.append(0)  # IMAGE_REL_BASED_ABSOLUTE padding for 4-byte alignment
        block_size = 8 + len(entries) * 2
        out += struct.pack("<II", page_rva, block_size)
        for ent in entries:
            out += struct.pack("<H", ent)
    return bytes(out)

def _render_icon_dib(sz: int) -> bytes:
    """Render supersampled studio radiance squircle + resonance arcs + 5 harmonic capsules into 32-bit BGRA ICO DIB."""
    import math
    xor_buf = bytearray(sz * sz * 4)
    stride_and = ((sz + 31) // 32) * 4
    and_buf = bytearray(sz * stride_and)

    def clamp01(v: float) -> float:
        return 0.0 if v < 0.0 else (1.0 if v > 1.0 else v)

    def blend(dr: float, dg: float, db: float, sr: float, sg: float, sb: float, a: float):
        a = clamp01(a)
        ia = 1.0 - a
        return (dr * ia + sr * a, dg * ia + sg * a, db * ia + sb * a)

    def add_glow(dr: float, dg: float, db: float, sr: float, sg: float, sb: float, a: float):
        a = clamp01(a)
        return (
            255.0 - (255.0 - dr) * (1.0 - (sr / 255.0) * a),
            255.0 - (255.0 - dg) * (1.0 - (sg / 255.0) * a),
            255.0 - (255.0 - db) * (1.0 - (sb / 255.0) * a),
        )

    def sd_rounded_box(px: float, py: float, cx: float, cy: float, hx: float, hy: float, r: float) -> float:
        qx = abs(px - cx) - hx + r
        qy = abs(py - cy) - hy + r
        ox = max(qx, 0.0)
        oy = max(qy, 0.0)
        return math.hypot(ox, oy) + min(max(qx, qy), 0.0) - r

    show_arcs = (sz >= 26)
    if show_arcs:
        bars = (
            (18.6, 2.20,  6.8, (255.0, 154.0, 212.0), (236.0,  64.0, 150.0), (255.0,  77.0, 166.0)),
            (25.3, 2.20, 13.4, (245.0, 182.0, 255.0), (168.0,  85.0, 247.0), (192.0, 110.0, 255.0)),
            (32.0, 2.45, 19.2, (245.0, 255.0, 252.0), ( 45.0, 212.0, 191.0), ( 89.0, 232.0, 198.0)),
            (38.7, 2.20, 13.4, (172.0, 220.0, 255.0), ( 99.0, 102.0, 241.0), ( 96.0, 165.0, 250.0)),
            (45.4, 2.20,  6.8, (132.0, 216.0, 255.0), ( 37.0, 104.0, 238.0), ( 56.0, 189.0, 248.0)),
        )
    else:
        bars = (
            (14.0, 2.15,  7.5, (255.0, 154.0, 212.0), (236.0,  64.0, 150.0), (255.0,  77.0, 166.0)),
            (23.0, 2.15, 14.5, (245.0, 182.0, 255.0), (168.0,  85.0, 247.0), (192.0, 110.0, 255.0)),
            (32.0, 2.35, 20.5, (245.0, 255.0, 252.0), ( 45.0, 212.0, 191.0), ( 89.0, 232.0, 198.0)),
            (41.0, 2.15, 14.5, (172.0, 220.0, 255.0), ( 99.0, 102.0, 241.0), ( 96.0, 165.0, 250.0)),
            (50.0, 2.15,  7.5, (132.0, 216.0, 255.0), ( 37.0, 104.0, 238.0), ( 56.0, 189.0, 248.0)),
        )

    ss = 3 if sz <= 32 else 2
    inv_ss2 = 1.0 / (ss * ss)
    px_scale = (sz * ss) / 64.0
    aa = 0.85 / px_scale
    half_ang = 0.52
    sc_x = math.cos(half_ang)
    sc_y = math.sin(half_ang)

    for py_i in range(sz):
        for px_i in range(sz):
            acc_r = acc_g = acc_b = acc_a = 0.0
            for sy in range(ss):
                y = (py_i * ss + sy + 0.5) / px_scale
                for sx in range(ss):
                    x = (px_i * ss + sx + 0.5) / px_scale
                    d_outer = sd_rounded_box(x, y, 32.0, 32.0, 29.8, 29.8, 15.0)
                    cov = clamp01(0.5 - d_outer / (2.0 * aa))
                    if cov <= 0.001:
                        continue

                    vy = clamp01(y / 64.0)
                    cr = 22.0 + (10.0 - 22.0) * vy
                    cg = 26.0 + (12.0 - 26.0) * vy
                    cb = 46.0 + (22.0 - 46.0) * vy

                    dp = 1.0 - clamp01(math.hypot(x - 11.5, y - 13.0) / 43.0)
                    db_rad = 1.0 - clamp01(math.hypot(x - 52.5, y - 51.0) / 43.0)
                    dc = 1.0 - clamp01(math.hypot(x - 32.0, y - 32.0) / 26.0)
                    cr, cg, cb = add_glow(cr, cg, cb, 255.0, 72.0, 160.0, dp * dp * 0.64)
                    cr, cg, cb = add_glow(cr, cg, cb, 48.0, 164.0, 255.0, db_rad * db_rad * 0.64)
                    cr, cg, cb = add_glow(cr, cg, cb, 139.0, 110.0, 255.0, dc * dc * 0.24)

                    d_ring = abs(math.hypot(x - 32.0, y - 32.0) - 24.4)
                    if d_ring < 1.0:
                        cr, cg, cb = add_glow(cr, cg, cb, 220.0, 232.0, 255.0, (1.0 - d_ring) * 0.08)

                    if show_arcs:
                        for side, c0, c1, gcol in (
                            (-1.0, (246.0, 88.0, 170.0), (255.0, 192.0, 228.0), (255.0, 77.0, 166.0)),
                            (+1.0, (52.0, 164.0, 255.0), (188.0, 234.0, 255.0), (56.0, 189.0, 248.0)),
                        ):
                            dx = (x - 32.0) * side
                            dy = abs(y - 32.0)
                            ang = math.atan2(dy, dx)
                            if ang <= half_ang:
                                u_arc = ang / half_ang
                                ht = 1.30 * (1.0 - 0.38 * u_arc * u_arc)
                                d_arc = abs(math.hypot(dx, dy) - 24.4) - ht
                            else:
                                u_arc = 1.0
                                ht = 1.30 * 0.62
                                d_arc = math.hypot(dx - 24.4 * sc_x, dy - 24.4 * sc_y) - ht
                            if d_arc < 5.5:
                                u2 = u_arc * u_arc
                                aglow = math.exp(-max(0.0, d_arc) * 0.62) * 0.26 * (1.0 - 0.35 * u2)
                                acov = clamp01(0.5 - d_arc / (2.0 * aa)) * (1.0 - 0.12 * u2)
                                cr, cg, cb = add_glow(cr, cg, cb, gcol[0], gcol[1], gcol[2], aglow)
                                if acov > 0.0:
                                    ar = c1[0] + (c0[0] - c1[0]) * u2
                                    ag = c1[1] + (c0[1] - c1[1]) * u2
                                    ab = c1[2] + (c0[2] - c1[2]) * u2
                                    cr, cg, cb = blend(cr, cg, cb, ar, ag, ab, acov)

                    for bx, bhw, bhh, ctop, cbot, cglow in bars:
                        db = sd_rounded_box(x, y, bx, 32.0, bhw, bhh, bhw)
                        if db < 6.5:
                            bglow = math.exp(-max(0.0, db) * 0.55) * 0.28
                            cr, cg, cb = add_glow(cr, cg, cb, cglow[0], cglow[1], cglow[2], bglow)
                            bcov = clamp01(0.5 - db / (2.0 * aa))
                            if bcov > 0.0:
                                bt = clamp01((y - (32.0 - bhh)) / (2.0 * bhh))
                                br = ctop[0] + (cbot[0] - ctop[0]) * bt
                                bg = ctop[1] + (cbot[1] - ctop[1]) * bt
                                bb = ctop[2] + (cbot[2] - ctop[2]) * bt
                                gleam = (1.0 - clamp01(bt / 0.35)) * (1.0 - clamp01(abs(x - bx) / bhw) * 0.5) * 0.28
                                br, bg, bb = blend(br, bg, bb, 255.0, 255.0, 255.0, gleam)
                                cr, cg, cb = blend(cr, cg, cb, br, bg, bb, bcov)

                    bw_half = 0.72 if sz >= 32 else 1.15
                    d_rim = abs(d_outer + bw_half) - bw_half
                    rim_cov = clamp01(0.5 - d_rim / (2.0 * aa))
                    if rim_cov > 0.0:
                        gt = clamp01(((x - 3.0) + (y - 3.0) * 0.85) / 106.0)
                        if gt < 0.5:
                            u = gt * 2.0
                            rr = 252.0 + (148.0 - 252.0) * u
                            rg = 96.0 + (112.0 - 96.0) * u
                            rb = 174.0 + (255.0 - 174.0) * u
                        else:
                            u = (gt - 0.5) * 2.0
                            rr = 148.0 + (62.0 - 148.0) * u
                            rg = 112.0 + (182.0 - 112.0) * u
                            rb = 255.0
                        top_spec = (1.0 - clamp01((y - 2.2) / 12.0)) * 0.38
                        rr, rg, rb = blend(rr, rg, rb, 255.0, 255.0, 255.0, top_spec)
                        cr, cg, cb = blend(cr, cg, cb, rr, rg, rb, rim_cov * 0.88)

                    acc_r += cr * cov
                    acc_g += cg * cov
                    acc_b += cb * cov
                    acc_a += cov

            if acc_a > 0.002:
                r_f = acc_r / acc_a
                g_f = acc_g / acc_a
                b_f = acc_b / acc_a
                a_byte = max(0, min(255, int(round(acc_a * inv_ss2 * 255.0))))
            else:
                r_f = g_f = b_f = 0.0
                a_byte = 0

            row = (sz - 1 - py_i)
            idx = (row * sz + px_i) * 4
            xor_buf[idx] = max(0, min(255, int(round(b_f))))
            xor_buf[idx + 1] = max(0, min(255, int(round(g_f))))
            xor_buf[idx + 2] = max(0, min(255, int(round(r_f))))
            xor_buf[idx + 3] = a_byte
            if a_byte < 128:
                and_buf[row * stride_and + (px_i // 8)] |= (0x80 >> (px_i % 8))

    bih = struct.pack(
        "<IIIHHIIIIII",
        40, sz, sz * 2, 1, 32, 0, len(xor_buf), 0, 0, 0, 0,
    )
    return bih + bytes(xor_buf) + bytes(and_buf)


def _ver_node(key: str, val_bytes: bytes, wtype: int, val_len: int, children: bytes = b"") -> bytes:
    """Build an aligned PE VS_VERSION_INFO tree node."""
    hdr = bytearray(struct.pack("<HHH", 0, val_len, wtype))
    hdr += (key + "\x00").encode("utf-16le")
    while len(hdr) % 4 != 0:
        hdr.append(0)
    hdr += val_bytes
    if children:
        while len(hdr) % 4 != 0:
            hdr.append(0)
        hdr += children
    struct.pack_into("<H", hdr, 0, len(hdr))
    return bytes(hdr)


def _read_pe_version_tuple() -> tuple:
    """Parse VGA_APP_VERSION from core/vga_i18n.h into a 4-part Win32 PE version tuple (maj, min, pat, 0)."""
    import re
    base_dir = pathlib.Path(__file__).resolve().parent.parent
    i18n_h = base_dir / "core" / "vga_i18n.h"
    if i18n_h.is_file():
        m = re.search(r'#define\s+VGA_APP_VERSION\s+"v?(\d+)\.(\d+)\.(\d+)"', i18n_h.read_text(encoding="utf-8"))
        if m:
            return (int(m.group(1)), int(m.group(2)), int(m.group(3)), 0)
    raise RuntimeError(f"Could not parse VGA_APP_VERSION from {i18n_h}")


def build_version_info_blob() -> bytes:
    """Build standard Win32 VS_VERSION_INFO binary resource (RT_VERSION ID 1)."""
    maj, mn, pat, bld = _read_pe_version_tuple()
    ver_ms = ((maj & 0xFFFF) << 16) | (mn & 0xFFFF)
    ver_ls = ((pat & 0xFFFF) << 16) | (bld & 0xFFFF)
    ver_str = f"{maj}.{mn}.{pat}.{bld}"
    fixed = struct.pack(
        "<IIIIIIIIIIIII",
        0xFEEF04BD,  # dwSignature
        0x00010000,  # dwStrucVersion
        ver_ms,      # dwFileVersionMS
        ver_ls,      # dwFileVersionLS
        ver_ms,      # dwProductVersionMS
        ver_ls,      # dwProductVersionLS
        0x0000003F,  # dwFileFlagsMask
        0x00000000,  # dwFileFlags
        0x00040004,  # dwFileOS = VOS_NT_WINDOWS32
        0x00000001,  # dwFileType = VFT_APP
        0x00000000,  # dwFileSubtype
        0, 0,
    )
    strings = [
        ("CompanyName", "N3K0CH1"),
        ("FileDescription", "Voice Gender & Acoustic Analyzer"),
        ("FileVersion", ver_str),
        ("InternalName", "VoiceGenderAnalyzer"),
        ("LegalCopyright", "Copyright (C) 2026 N3K0CH1"),
        ("OriginalFilename", "VoiceGenderAnalyzer-windows-x86_64.exe"),
        ("ProductName", "Voice Gender & Acoustic Analyzer"),
        ("ProductVersion", ver_str),
    ]
    st_children = bytearray()
    for sk, sv in strings:
        if st_children:
            while len(st_children) % 4 != 0:
                st_children.append(0)
        vb = (sv + "\x00").encode("utf-16le")
        st_children += _ver_node(sk, vb, 1, len(vb) // 2)
    str_table = _ver_node("040904B0", b"", 1, 0, bytes(st_children))
    str_file_info = _ver_node("StringFileInfo", b"", 1, 0, str_table)
    var_node = _ver_node("Translation", struct.pack("<HH", 0x0409, 0x04B0), 0, 4)
    var_file_info = _ver_node("VarFileInfo", b"", 1, 0, var_node)
    children = bytearray(str_file_info)
    while len(children) % 4 != 0:
        children.append(0)
    children += var_file_info
    return _ver_node("VS_VERSION_INFO", fixed, 0, len(fixed), bytes(children))


def build_manifest_blob() -> bytes:
    """Build standard Windows 10/11 asInvoker UTF-8 application manifest (RT_MANIFEST ID 1)."""
    maj, mn, pat, bld = _read_pe_version_tuple()
    ver_str = f"{maj}.{mn}.{pat}.{bld}"
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\r\n'
        '<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">\r\n'
        f'  <assemblyIdentity version="{ver_str}" processorArchitecture="amd64" '
        'name="N3K0CH1.VoiceGenderAnalyzer" type="win32"/>\r\n'
        '  <description>Voice Gender &amp; Acoustic Analyzer</description>\r\n'
        '  <asmv3:application xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">\r\n'
        '    <asmv3:windowsSettings>\r\n'
        '      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>\r\n'
        '      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2,PerMonitor</dpiAwareness>\r\n'
        '    </asmv3:windowsSettings>\r\n'
        '  </asmv3:application>\r\n'
        '  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">\r\n'
        '    <security>\r\n'
        '      <requestedPrivileges>\r\n'
        '        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>\r\n'
        '      </requestedPrivileges>\r\n'
        '    </security>\r\n'
        '  </trustInfo>\r\n'
        '  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">\r\n'
        '    <application>\r\n'
        '      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>\r\n'
        '      <supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>\r\n'
        '      <supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"/>\r\n'
        '      <supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"/>\r\n'
        '    </application>\r\n'
        '  </compatibility>\r\n'
        '</assembly>\r\n'
    ).encode("utf-8")


def build_pe_rsrc_section(rsrc_rva: int) -> bytes:
    """Build valid PE .rsrc section with RT_ICON (3), RT_GROUP_ICON (14), RT_VERSION (16), RT_MANIFEST (24)."""
    dib64 = _render_icon_dib(64)
    dib48 = _render_icon_dib(48)
    dib32 = _render_icon_dib(32)
    dib16 = _render_icon_dib(16)
    grp = bytearray(struct.pack("<HHH", 0, 1, 4))
    grp += struct.pack("<BBBBHHIH", 64, 64, 0, 0, 1, 32, len(dib64), 1)
    grp += struct.pack("<BBBBHHIH", 48, 48, 0, 0, 1, 32, len(dib48), 2)
    grp += struct.pack("<BBBBHHIH", 32, 32, 0, 0, 1, 32, len(dib32), 3)
    grp += struct.pack("<BBBBHHIH", 16, 16, 0, 0, 1, 32, len(dib16), 4)
    ver_bytes = build_version_info_blob()
    man_bytes = build_manifest_blob()

    # Sorted ascending by Type ID, then Name/ID
    tree = [
        (3, [(1, dib64), (2, dib48), (3, dib32), (4, dib16)]),
        (14, [(1, bytes(grp))]),
        (16, [(1, ver_bytes)]),
        (24, [(1, man_bytes)]),
    ]

    def rsrc_dir(n_id: int) -> bytes:
        return struct.pack("<IIHHHH", 0, 0, 0, 0, 0, n_id)

    off = 16 + len(tree) * 8
    type_dir_offs = []
    for _, items in tree:
        type_dir_offs.append(off)
        off += 16 + len(items) * 8

    lang_dir_offs = []
    for _, items in tree:
        for _ in items:
            lang_dir_offs.append(off)
            off += 24  # 16 dir header + 8 entry

    data_entry_off = off
    total_leaves = sum(len(items) for _, items in tree)
    blob_cursor = data_entry_off + total_leaves * 16

    out = bytearray()
    # Level 1: Type Directory
    out += rsrc_dir(len(tree))
    for (tid, _), td_off in zip(tree, type_dir_offs):
        out += struct.pack("<II", tid, 0x80000000 | td_off)

    # Level 2: ID Directories
    leaf_idx = 0
    for _, items in tree:
        out += rsrc_dir(len(items))
        for rid, _ in items:
            out += struct.pack("<II", rid, 0x80000000 | lang_dir_offs[leaf_idx])
            leaf_idx += 1

    # Level 3: Language Directories (0x0409 US English)
    for k in range(total_leaves):
        out += rsrc_dir(1) + struct.pack("<II", 0x0409, data_entry_off + k * 16)

    # Data Entries + Blobs
    assert len(out) == data_entry_off
    blobs_buf = bytearray()
    for _, items in tree:
        for _, blob in items:
            while len(blobs_buf) % 4 != 0:
                blobs_buf.append(0)
            blob_rva = rsrc_rva + blob_cursor + len(blobs_buf)
            out += struct.pack("<IIII", blob_rva, len(blob), 0, 0)
            blobs_buf += blob
    while len(blobs_buf) % 4 != 0:
        blobs_buf.append(0)

    out += blobs_buf
    return bytes(out)


def encode_pdata_section(func_ranges: list, text_rva: int, text_size: int, unwind_rva: int) -> bytes:
    """Encode sorted non-overlapping 12-byte x64 RUNTIME_FUNCTION entries (.pdata)."""
    text_end = text_rva + text_size
    out = bytearray()
    prev_end = text_rva
    for idx, (s_rva, f_sz) in enumerate(func_ranges):
        if s_rva < text_rva or s_rva >= text_end:
            continue
        start = max(s_rva, prev_end)
        end = s_rva + f_sz
        if idx + 1 < len(func_ranges):
            nxt_s = func_ranges[idx + 1][0]
            if end > nxt_s:
                end = nxt_s
        if end > text_end:
            end = text_end
        if end > start:
            out += struct.pack("<III", start, end, unwind_rva)
            prev_end = end
    return bytes(out)


def calc_pe_checksum(data: bytes) -> int:
    """Compute standard PE32+ image checksum (matching Imagehlp CheckSumMappedFile)."""
    chk = 0
    n = len(data)
    for i in range(0, n - (n & 1), 2):
        chk += data[i] | (data[i + 1] << 8)
        chk = (chk & 0xFFFF) + (chk >> 16)
    if n & 1:
        chk += data[-1]
        chk = (chk & 0xFFFF) + (chk >> 16)
    chk = (chk & 0xFFFF) + (chk >> 16)
    return (chk + n) & 0xFFFFFFFF


CANONICAL_DOS_STUB = bytes.fromhex(
    "4d5a90000300000004000000ffff0000b8000000000000004000000000000000"
    "0000000000000000000000000000000000000000000000000000000080000000"
    "0e1fba0e00b409cd21b8014ccd21546869732070726f6772616d2063616e6e6f"
    "742062652072756e20696e20444f53206d6f64652e0d0d0a2400000000000000"
)


def build_pe32plus(out_exe: str, e_entry: int, sections: dict, syms: dict, dir64_rvas: list) -> None:
    order = [".text", ".rdata", ".pdata", ".data", ".bss", ".idata"]
    pe_sects = []
    for name in order:
        if name not in sections:
            continue
        s = sections[name]
        rva = s["addr"] - BASE_ADDR
        assert rva >= 0x1000 and (rva % SECT_ALIGN) == 0, f"Bad RVA {rva:#x} for {name}"
        if name == ".text":
            chars = 0x60000020  # CNT_CODE | MEM_EXECUTE | MEM_READ
        elif name in (".rdata", ".pdata", ".idata"):
            chars = 0x40000040  # CNT_INITIALIZED_DATA | MEM_READ
        elif name == ".data":
            chars = 0xC0000040  # CNT_INITIALIZED_DATA | MEM_READ | MEM_WRITE
        elif name == ".bss":
            chars = 0xC0000080  # CNT_UNINITIALIZED_DATA | MEM_READ | MEM_WRITE
        else:
            chars = 0x40000040
        pe_sects.append({
            "name": name,
            "rva": rva,
            "vsize": s["size"],
            "data": s["data"],
            "chars": chars,
        })

    # Place .rsrc and .reloc right after .idata on 4KB boundaries
    rsrc_rva = align_up(pe_sects[-1]["rva"] + pe_sects[-1]["vsize"], SECT_ALIGN)
    rsrc_bytes = build_pe_rsrc_section(rsrc_rva)
    pe_sects.append({
        "name": ".rsrc",
        "rva": rsrc_rva,
        "vsize": len(rsrc_bytes),
        "data": rsrc_bytes,
        "chars": 0x40000040,  # CNT_INITIALIZED_DATA | MEM_READ
    })

    last_end = align_up(pe_sects[-1]["rva"] + pe_sects[-1]["vsize"], SECT_ALIGN)
    reloc_bytes = encode_pe_reloc_section(dir64_rvas)
    pe_sects.append({
        "name": ".reloc",
        "rva": last_end,
        "vsize": len(reloc_bytes),
        "data": reloc_bytes,
        "chars": 0x42000040,  # CNT_INITIALIZED_DATA | MEM_DISCARDABLE | MEM_READ
    })

    n_sects = len(pe_sects)
    headers_raw_end = 0x80 + 4 + 20 + 240 + 40 * n_sects
    size_of_headers = align_up(headers_raw_end, FILE_ALIGN)
    assert size_of_headers <= 0x1000

    cursor = size_of_headers
    for ps in pe_sects:
        if ps["name"] == ".bss":
            ps["raw_ptr"] = 0
            ps["raw_size"] = 0
        else:
            ps["raw_ptr"] = cursor
            ps["raw_size"] = align_up(len(ps["data"]), FILE_ALIGN)
            cursor += ps["raw_size"]

    last = pe_sects[-1]
    size_of_image = align_up(last["rva"] + last["vsize"], SECT_ALIGN)

    size_of_code = sum(ps["raw_size"] for ps in pe_sects if ps["name"] == ".text")
    size_of_init = sum(
        ps["raw_size"] for ps in pe_sects if ps["name"] in (".rdata", ".pdata", ".data", ".idata", ".rsrc", ".reloc")
    )
    size_of_uninit = sum(align_up(ps["vsize"], SECT_ALIGN) for ps in pe_sects if ps["name"] == ".bss")

    entry_rva = e_entry - BASE_ADDR
    base_of_code = pe_sects[0]["rva"]
    pdata_sect = next((ps for ps in pe_sects if ps["name"] == ".pdata"), None)
    pdata_rva = pdata_sect["rva"] if pdata_sect else 0
    pdata_size = pdata_sect["vsize"] if pdata_sect else 0
    idata_rva = syms["__idata_start"] - BASE_ADDR
    idata_dir_size = syms["__idata_dir_end"] - syms["__idata_start"]
    iat_rva = syms["__iat_start"] - BASE_ADDR
    iat_size = syms["__iat_end"] - syms["__iat_start"]
    reloc_rva = pe_sects[-1]["rva"]
    reloc_size = len(reloc_bytes)

    assert len(CANONICAL_DOS_STUB) == 0x80
    dos = bytearray(CANONICAL_DOS_STUB)

    coff = struct.pack(
        "<4sHHIIIHH",
        b"PE\x00\x00",
        0x8664,       # AMD64
        n_sects,
        0x691B6500,   # TimeDateStamp
        0, 0,
        240,          # SizeOfOptionalHeader
        0x0226,       # EXECUTABLE_IMAGE | LINE_NUMS_STRIPPED | LARGE_ADDRESS_AWARE | DEBUG_STRIPPED
    )

    opt_fixed = struct.pack(
        "<HBBIIIIIQIIHHHHHHIIIIHHQQQQII",
        0x020B,          # PE32+
        2, 47,           # GNU ld 2.47
        size_of_code,
        size_of_init,
        size_of_uninit,
        entry_rva,
        base_of_code,
        BASE_ADDR,
        SECT_ALIGN,
        FILE_ALIGN,
        6, 0,
        1, 0,
        6, 0,
        0,
        size_of_image,
        size_of_headers,
        0,               # CheckSum (filled after assembling)
        2,               # Windows GUI
        0x0160,          # HIGH_ENTROPY_VA | DYNAMIC_BASE | NX_COMPAT
        0x400000,        # Stack Reserve 4 MB
        0x100000,        # Stack Commit 1 MB
        0x200000,
        0x10000,
        0,
        16,
    )
    assert len(opt_fixed) == 112

    dirs = bytearray(16 * 8)
    struct.pack_into("<II", dirs, 1 * 8, idata_rva, idata_dir_size)   # Import Directory
    struct.pack_into("<II", dirs, 2 * 8, rsrc_rva, len(rsrc_bytes))    # Resource Directory
    struct.pack_into("<II", dirs, 3 * 8, pdata_rva, pdata_size)        # Exception Directory (.pdata)
    struct.pack_into("<II", dirs, 5 * 8, reloc_rva, reloc_size)        # Base Relocation Directory
    struct.pack_into("<II", dirs, 12 * 8, iat_rva, iat_size)           # IAT Directory

    sh_bytes = bytearray()
    for ps in pe_sects:
        nm = ps["name"].encode("ascii")[:8].ljust(8, b"\x00")
        sh_bytes += struct.pack(
            "<8sIIIIIIHHI",
            nm,
            ps["vsize"],
            ps["rva"],
            ps["raw_size"],
            ps["raw_ptr"],
            0, 0, 0, 0,
            ps["chars"],
        )

    hdr = bytearray(dos + coff + opt_fixed + dirs + sh_bytes)
    assert len(hdr) <= size_of_headers
    hdr.extend(b"\x00" * (size_of_headers - len(hdr)))

    out_buf = bytearray(hdr)
    for ps in pe_sects:
        if ps["raw_size"] > 0:
            assert len(out_buf) == ps["raw_ptr"]
            out_buf.extend(ps["data"])
            pad = ps["raw_size"] - len(ps["data"])
            if pad > 0:
                out_buf.extend(b"\x00" * pad)

    pe_csum = calc_pe_checksum(out_buf)
    struct.pack_into("<I", out_buf, 0x80 + 4 + 20 + 64, pe_csum)
    pathlib.Path(out_exe).write_bytes(out_buf)
    print(f"Built Windows PE32+ executable: {out_exe} ({len(out_buf)} bytes, {len(out_buf)/1024:.1f} KB, CheckSum={pe_csum:#x}, {len(dir64_rvas)} ASLR relocs)")

def main():
    import os
    scripts_dir = pathlib.Path(__file__).resolve().parent
    base_dir = scripts_dir.parent
    out_exe = pathlib.Path(os.environ.get("VGA_WIN_OUT", str(base_dir / "VoiceGenderAnalyzer-windows-x86_64.exe")))
    out_exe.parent.mkdir(parents=True, exist_ok=True)
    gcc_inc = subprocess.check_output(["gcc", "-print-file-name=include"]).decode().strip()

    win_c = base_dir / "desktop" / "win" / "win_main.c"
    inc_flags = [
        "-I" + str(base_dir / "desktop" / "win" / "win_inc"),
        "-I" + str(base_dir / "core"),
        "-I" + str(base_dir / "core" / "third_party"),
        "-I" + str(base_dir / "desktop" / "ui"),
        "-I" + str(base_dir / "desktop" / "win"),
    ]
    idata_script = scripts_dir / "gen_win_idata.py"

    with tempfile.TemporaryDirectory(prefix="vga_winbuild_") as td:
        td_p = pathlib.Path(td)
        idata_s = td_p / "win_idata.s"
        idata_o = td_p / "win_idata.o"
        main_o = td_p / "win_main.o"
        win_ld = td_p / "win.ld"
        elf_out = td_p / "vga_win.elf"

        subprocess.check_call([sys.executable, str(idata_script), str(idata_s)])
        subprocess.check_call(["as", "--64", str(idata_s), "-o", str(idata_o)])

        subprocess.check_call([
            "gcc", "-O2", "-msse2", "-mfpmath=sse",
            "-mabi=ms", "-fno-shrink-wrap", "-ffreestanding", "-fPIE",
            "-fstack-clash-protection",
            "-fno-stack-protector", "-mno-red-zone", "-fno-asynchronous-unwind-tables",
            "-Wall", "-Wextra", "-Wno-unused-parameter",
            "-Wframe-larger-than=2048", "-Werror=frame-larger-than=2048",
            "-nostdinc",
            *inc_flags,
            "-isystem", gcc_inc,
            "-c", str(win_c), "-o", str(main_o),
        ])

        def write_ld(pdata_sz: int) -> None:
            win_ld.write_text(f"""
ENTRY(mainCRTStartup)
SECTIONS {{
    . = 0x140001000;
    .text   : ALIGN(4096) {{ *(.text.startup .text.startup.*) *(.text .text.*) }}
    .rdata  : ALIGN(4096) {{
        *(.rodata .rodata.* .data.rel.ro .data.rel.ro.* .got .got.*)
        . = ALIGN(4);
        __unwind_info = .;
        BYTE(1); BYTE(0); BYTE(0); BYTE(0);
    }}
    .pdata  : ALIGN(4096) {{
        __pdata_start = .;
        LONG(0);
        . = __pdata_start + {pdata_sz};
    }}
    .data   : ALIGN(4096) {{ *(.data .data.*) }}
    .bss    : ALIGN(4096) {{ *(.bss .bss.* COMMON) }}
    .idata  : ALIGN(4096) {{ *(.idata) }}
    /DISCARD/ : {{ *(.comment) *(.note*) *(.eh_frame*) *(.got.plt) }}
}}
""", encoding="utf-8")

        # Pass 1: link to discover exact .text function count & .pdata byte length
        write_ld(12)
        subprocess.check_call([
            "ld", "-m", "elf_x86_64", "--emit-relocs", "-T", str(win_ld), "--build-id=none",
            str(main_o), str(idata_o), "-o", str(elf_out),
        ])
        _, secs1, syms1, _, fr1 = parse_elf_and_relocs(str(elf_out))
        pdata_preview = encode_pdata_section(
            fr1, secs1[".text"]["addr"] - BASE_ADDR, secs1[".text"]["size"], syms1["__unwind_info"] - BASE_ADDR
        )
        pdata_sz = max(12, len(pdata_preview))

        # Pass 2: link with exact .pdata size so all RVAs match 1:1
        write_ld(pdata_sz)
        subprocess.check_call([
            "ld", "-m", "elf_x86_64", "--emit-relocs", "-T", str(win_ld), "--build-id=none",
            str(main_o), str(idata_o), "-o", str(elf_out),
        ])
        e_entry, sections, syms, dir64_rvas, func_ranges = parse_elf_and_relocs(str(elf_out))
        pdata_bytes = encode_pdata_section(
            func_ranges,
            sections[".text"]["addr"] - BASE_ADDR,
            sections[".text"]["size"],
            syms["__unwind_info"] - BASE_ADDR,
        )
        assert len(pdata_bytes) == pdata_sz, f"Mismatch pdata {len(pdata_bytes)} vs {pdata_sz}"
        sections[".pdata"]["data"] = pdata_bytes
        print("ELF sections:", {k: (hex(v["addr"]), hex(v["size"])) for k, v in sections.items()})
        build_pe32plus(str(out_exe), e_entry, sections, syms, dir64_rvas)

if __name__ == "__main__":
    main()
