//! Utility for determining if byte data is likely to be binary or text.

#[derive(Debug, PartialEq, Eq)]
pub enum ByteContent {
    Utf16Le,
    Utf16Be,
    Binary,
    Unknown,
}

// Heuristic check using null byte distribution plus a generic text-likeness
// heuristic. This prefers UTF-16 when many bytes are NUL and otherwise
// distinguishes between text-like and binary-like content.
impl ByteContent {
    pub const ANALYSIS_BYTES: usize = 1024;

    pub fn is_binary(&self) -> bool {
        matches!(self, Self::Binary)
    }

    pub fn analyze(bytes: &[u8]) -> Self {
        if bytes.len() < 2 {
            return Self::Unknown;
        }

        if is_known_binary_header(bytes) {
            return Self::Binary;
        }

        let limit = bytes.len().min(Self::ANALYSIS_BYTES);
        let mut even_null_count = 0usize;
        let mut odd_null_count = 0usize;
        let mut non_text_like_count = 0usize;

        for (i, &byte) in bytes[..limit].iter().enumerate() {
            if byte == 0 {
                if i % 2 == 0 {
                    even_null_count += 1;
                } else {
                    odd_null_count += 1;
                }
                // We intentionally don't increment non_text_like_count here
                // since, for UTF16, null bytes are a common part of text.
                continue;
            }

            let is_text_like = match byte {
                b'\t' | b'\n' | b'\r' | 0x0C => true,
                0x20..=0x7E => true,
                // Treat bytes that are likely part of UTF-8 or single-byte encodings as text-like.
                0x80..=0xBF | 0xC2..=0xF4 => true,
                _ => false,
            };

            if !is_text_like {
                non_text_like_count += 1;
            }
        }
        let total_null_count = even_null_count + odd_null_count;

        if total_null_count == 0 {
            // If there are no NUL bytes at all, this is overwhelmingly likely to be text.
            Self::Unknown
        } else if non_text_like_count * 100 >= limit * 8 {
            // If ≥8% of characters are non-text-like, this is likely to be binary.
            Self::Binary
        } else if total_null_count * 16 >= limit {
            // If ≥6.25% of characters are null, this is probably UTF16.
            if even_null_count > odd_null_count * 4 {
                Self::Utf16Be
            } else if odd_null_count > even_null_count * 4 {
                Self::Utf16Le
            } else {
                // There are about as many even nulls as odd, so
                // this is probably not UTF16 after all.
                Self::Binary
            }
        } else {
            // There are few nulls and the characters are
            // mostly text-like, this is most likely text.
            Self::Unknown
        }
    }
}

fn is_known_binary_header(bytes: &[u8]) -> bool {
    bytes.starts_with(b"%PDF-") // PDF
        || bytes.starts_with(b"PK\x03\x04") // ZIP local header
        || bytes.starts_with(b"PK\x05\x06") // ZIP end of central directory
        || bytes.starts_with(b"PK\x07\x08") // ZIP spanning/splitting
        || bytes.starts_with(b"\x89PNG\r\n\x1a\n") // PNG
        || bytes.starts_with(b"\xFF\xD8\xFF") // JPEG
        || bytes.starts_with(b"GIF87a") // GIF87a
        || bytes.starts_with(b"GIF89a") // GIF89a
}
