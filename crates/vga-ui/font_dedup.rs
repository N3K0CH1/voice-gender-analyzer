/// Deduplicates bundled SIL OFL font binaries emitted by `slint-build` into generated `app.rs`.
///
/// `i-slint-compiler`'s `CodeFormatter` wraps lines at spaces past column 200 (`MAX_LINE_LENGTH`),
/// so deep checkout paths split `static SLINT_EMBEDDED_RESOURCE_N : & 'static [u8] = include_bytes ! ("...") ;`
/// across multiple lines (often placing `;` on the next line). Scanning full statements up to the
/// terminating `;` outside string literals handles both single-line and multi-line wrapped items
/// cleanly without leaving stray module-level semicolons.
pub fn deduplicate_slint_embedded_fonts(generated: &str) -> Result<String, String> {
    let mut matched = [false; 3];
    let mut patched = String::with_capacity(generated.len());
    let bytes = generated.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;

    while pos < len {
        let line_end = bytes[pos..]
            .iter()
            .position(|&b| b == b'\n')
            .map(|off| pos + off + 1)
            .unwrap_or(len);
        let line = &generated[pos..line_end];
        let trimmed = line.trim_start();

        if trimmed.starts_with("static SLINT_EMBEDDED_RESOURCE_") {
            // Find the statement's terminating `;` outside string literals across any wrapped lines.
            let mut scan = pos;
            let mut in_str = false;
            let mut escaped = false;
            let mut semi_pos = None;
            while scan < len {
                let b = bytes[scan];
                if in_str {
                    if escaped {
                        escaped = false;
                    } else if b == b'\\' {
                        escaped = true;
                    } else if b == b'"' {
                        in_str = false;
                    }
                } else if b == b'"' {
                    in_str = true;
                } else if b == b';' {
                    semi_pos = Some(scan);
                    break;
                }
                scan += 1;
            }

            if let Some(semi) = semi_pos {
                let stmt = &generated[pos..=semi];
                let replacement = if stmt.contains("include_bytes") {
                    if stmt.contains("Inter.ttf") {
                        matched[0] = true;
                        Some("::vga_tokens::FONT_INTER_BYTES")
                    } else if stmt.contains("JetBrainsMono.ttf") {
                        matched[1] = true;
                        Some("::vga_tokens::FONT_JETBRAINS_MONO_BYTES")
                    } else if stmt.contains("SpaceGrotesk.ttf") {
                        matched[2] = true;
                        Some("::vga_tokens::FONT_SPACE_GROTESK_BYTES")
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let (Some(eq_pos), Some(target_const)) = (stmt.find('='), replacement) {
                    patched.push_str(&stmt[..=eq_pos]);
                    patched.push(' ');
                    patched.push_str(target_const);
                    patched.push_str(" ;");
                    // Consume the rest of the line trailing the `;` (whitespace + newline) cleanly.
                    let mut next = semi + 1;
                    while next < len && matches!(bytes[next], b' ' | b'\t' | b'\r') {
                        next += 1;
                    }
                    if next < len && bytes[next] == b'\n' {
                        patched.push('\n');
                        next += 1;
                    }
                    pos = next;
                    continue;
                }
            }
        }

        patched.push_str(line);
        pos = line_end;
    }

    if !matched.iter().all(|&m| m) {
        return Err(format!(
            "Expected all 3 Slint embedded font resources (Inter, JetBrainsMono, SpaceGrotesk) in app.rs, matched={matched:?}"
        ));
    }
    Ok(patched)
}
