use flate2::read::ZlibDecoder;
use regex::Regex;
use std::io::Read;

/// Convert HTML into clean plain text by removing script/style blocks and tags.
pub fn extract_plain_text_from_html(html: &str) -> String {
    let re_script = Regex::new(r"(?is)<(script|style)[^>]*>.*?</(script|style)>").unwrap();
    let re_tags = Regex::new(r"(?s)<[^>]+>").unwrap();
    let re_ws = Regex::new(r"\s+").unwrap();

    let no_scripts = re_script.replace_all(html, " ");
    let no_tags = re_tags.replace_all(&no_scripts, " ");
    let decoded = no_tags
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&#39;", "'")
        .replace("&quot;", "\"");

    re_ws.replace_all(&decoded, " ").trim().to_string()
}

/// Extract readable text from an uploaded CV file (PDF, HTML, Markdown, TXT).
pub fn extract_cv_text(filename: &str, bytes: &[u8]) -> Result<String, String> {
    if bytes.is_empty() {
        return Err("Le fichier CV est vide.".to_string());
    }

    let lower_name = filename.to_lowercase();
    if lower_name.ends_with(".html") || lower_name.ends_with(".htm") {
        let html = String::from_utf8_lossy(bytes);
        return Ok(extract_plain_text_from_html(&html));
    }

    if lower_name.ends_with(".pdf") || bytes.starts_with(b"%PDF") {
        eprintln!("[PdfImport] Extraction PDF '{}' ({} octets)...", filename, bytes.len());
        let extracted = extract_pdf_text(bytes)?;
        eprintln!("[PdfImport] Succès: {} caractères extraits", extracted.len());
        return Ok(extracted);
    }

    let text = String::from_utf8_lossy(bytes).trim().to_string();
    if text.is_empty() {
        return Err("Aucun texte lisible trouvé dans le fichier.".to_string());
    }
    Ok(text)
}

/// Extract full text from a PDF using `pdf-extract` (supports FlateDecode, CIDFont, ToUnicode CMaps,
/// LinkedIn PDF exports, Word, Chrome Print-to-PDF), with a pure-Rust stream fallback.
pub fn extract_pdf_text(bytes: &[u8]) -> Result<String, String> {
    match pdf_extract::extract_text_from_mem(bytes) {
        Ok(text) => {
            let cleaned = normalize_pdf_output(&text);
            if cleaned.len() >= 15 {
                return Ok(cleaned);
            }
            eprintln!(
                "[PdfImport] pdf-extract a retourné un texte trop court ({} chars), tentative fallback.",
                cleaned.len()
            );
        }
        Err(err) => {
            eprintln!("[PdfImport] Erreur pdf-extract: {:?}, tentative fallback.", err);
        }
    }

    let fallback = extract_readable_pdf_strings(bytes);
    if fallback.len() >= 15 {
        return Ok(fallback);
    }

    Err(
        "Impossible d'extraire du texte de ce PDF (PDF scanné en image ?). Copiez-collez le texte de votre CV ci-dessous.".to_string(),
    )
}

fn normalize_pdf_output(raw: &str) -> String {
    let re_spaces = Regex::new(r"[ \t]+").unwrap();
    let re_newlines = Regex::new(r"\n{3,}").unwrap();
    let normalized = raw.replace('\r', "\n").replace('\u{0}', "");
    let lines: Vec<String> = normalized
        .lines()
        .map(|l| re_spaces.replace_all(l.trim(), " ").to_string())
        .collect();
    re_newlines
        .replace_all(&lines.join("\n"), "\n\n")
        .trim()
        .to_string()
}

/// Pure-Rust fallback extractor: decompresses FlateDecode streams and reads only `Tj`/`TJ` operators.
pub fn extract_readable_pdf_strings(bytes: &[u8]) -> String {
    let mut text_blocks = Vec::new();

    for stream in iter_pdf_streams(bytes) {
        let data = try_zlib_decompress(stream).unwrap_or_else(|| stream.to_vec());
        let chunk = extract_pdf_text_operators(&data);
        if !chunk.is_empty() {
            text_blocks.push(chunk);
        }
    }

    if text_blocks.is_empty() {
        let fallback = extract_pdf_text_operators(bytes);
        if !fallback.is_empty() {
            text_blocks.push(fallback);
        }
    }

    let re_ws = Regex::new(r"\s+").unwrap();
    re_ws.replace_all(&text_blocks.join(" "), " ").trim().to_string()
}

fn iter_pdf_streams(bytes: &[u8]) -> Vec<&[u8]> {
    let start_marker = b"stream";
    let end_marker = b"endstream";
    let mut streams = Vec::new();
    let mut pos = 0;

    while let Some(rel_start) = find_subslice(&bytes[pos..], start_marker) {
        let mut s = pos + rel_start + start_marker.len();
        if bytes.get(s) == Some(&b'\r') {
            s += 1;
        }
        if bytes.get(s) == Some(&b'\n') {
            s += 1;
        } else {
            pos = s;
            continue;
        }
        let Some(rel_end) = find_subslice(&bytes[s..], end_marker) else {
            break;
        };
        let mut e = s + rel_end;
        if e > s && bytes[e - 1] == b'\n' {
            e -= 1;
        }
        if e > s && bytes[e - 1] == b'\r' {
            e -= 1;
        }
        streams.push(&bytes[s..e]);
        pos = s + rel_end + end_marker.len();
    }

    streams
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn try_zlib_decompress(data: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = ZlibDecoder::new(data);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out).ok()?;
    (!out.is_empty()).then_some(out)
}

fn extract_pdf_text_operators(raw_bytes: &[u8]) -> String {
    let raw = String::from_utf8_lossy(raw_bytes);
    let re_tj = Regex::new(r"\(([^()\\]*(?:\\.[^()\\]*)*)\)\s*Tj").unwrap();
    let re_tj_arr = Regex::new(r"\[(.*?)\]\s*TJ").unwrap();
    let re_paren = Regex::new(r"\(([^()\\]*(?:\\.[^()\\]*)*)\)").unwrap();

    let mut out = Vec::new();
    for cap in re_tj.captures_iter(&raw) {
        if let Some(m) = cap.get(1) {
            push_clean_pdf_string(&mut out, m.as_str());
        }
    }
    for cap in re_tj_arr.captures_iter(&raw) {
        if let Some(arr) = cap.get(1) {
            for inner in re_paren.captures_iter(arr.as_str()) {
                if let Some(m) = inner.get(1) {
                    push_clean_pdf_string(&mut out, m.as_str());
                }
            }
        }
    }

    out.join(" ")
}

fn push_clean_pdf_string(out: &mut Vec<String>, raw: &str) {
    let unescaped = raw
        .replace("\\n", " ")
        .replace("\\r", " ")
        .replace("\\t", " ")
        .replace("\\(", "(")
        .replace("\\)", ")")
        .replace("\\\\", "\\");
    let trimmed = unescaped.trim();
    if trimmed.is_empty() {
        return;
    }
    let bad_markers = ["endstream", "endobj", "FlateDecode", "/Filter", "/Length"];
    if bad_markers.iter().any(|b| trimmed.contains(b)) {
        return;
    }
    let printable = trimmed
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || ",.;:!?-/@+'()&%€$".contains(*c))
        .count();
    let total = trimmed.chars().count().max(1);
    if (printable as f64 / total as f64) >= 0.85 {
        out.push(trimmed.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::io::Write;

    #[test]
    fn extracts_plain_text_without_scripts_or_tags() {
        let html = "<html><head><style>body{color:red}</style><script>alert(1)</script></head><body><h1>John Doe</h1><p>Rust &amp; Vue developer</p></body></html>";
        let plain = extract_plain_text_from_html(html);
        assert_eq!(plain, "John Doe Rust & Vue developer");
    }

    #[test]
    fn extracts_cv_text_from_markdown_and_pdf_strings() {
        let md = extract_cv_text("cv.md", b"Senior Rust Engineer\nParis").unwrap();
        assert!(md.contains("Senior Rust Engineer"));

        let fake_pdf = b"%PDF-1.4\nBT (Senior Rust Developer 6 years) Tj (Nuxt TypeScript API) Tj ET";
        let pdf_txt = extract_cv_text("resume.pdf", fake_pdf).unwrap();
        assert!(pdf_txt.contains("Senior Rust Developer"));
        assert!(pdf_txt.contains("Nuxt TypeScript API"));
    }

    #[test]
    fn decompresses_flatedecode_pdf_stream_without_binary_garbage() {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(b"BT /F1 12 Tf (Matthias Dieudonne - Senior Fullstack) Tj [(Rust) -20 (Nuxt)] TJ ET").unwrap();
        let compressed = encoder.finish().unwrap();

        let mut pdf = b"%PDF-1.4\n1 0 obj << /Filter /FlateDecode >>\nstream\n".to_vec();
        pdf.extend_from_slice(&compressed);
        pdf.extend_from_slice(b"\nendstream\nendobj\n");

        let extracted = extract_readable_pdf_strings(&pdf);
        assert!(extracted.contains("Matthias Dieudonne - Senior Fullstack"));
        assert!(extracted.contains("Rust"));
        assert!(extracted.contains("Nuxt"));
        assert!(!extracted.contains("endstream"));
        assert!(!extracted.contains("FlateDecode"));
    }
}
