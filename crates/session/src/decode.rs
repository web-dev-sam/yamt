use serde::Serialize;
use specta::Type;
use yamt_merge_core::WhyNotText;
pub(crate) use yamt_merge_core::{MAX_TEXT_BYTES, is_binary};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
pub enum Eol {
    Lf,
    CrLf,
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
pub enum UnsupportedReason {
    Binary,
    NonUtf8,
    TooLarge,
    LocalDeleted,
    RemoteDeleted,
    Symlink,
    Submodule,
}

pub(crate) fn decode_sides(sides: [Vec<u8>; 3]) -> Result<[String; 3], UnsupportedReason> {
    yamt_merge_core::decode_texts(sides).map_err(|why| match why {
        WhyNotText::Binary => UnsupportedReason::Binary,
        WhyNotText::TooLarge => UnsupportedReason::TooLarge,
        WhyNotText::NonUtf8 => UnsupportedReason::NonUtf8,
    })
}

pub(crate) fn detect_eol(text: &str) -> Eol {
    let line_breaks = text.matches('\n').count();
    let crlf_breaks = text.matches("\r\n").count();
    if crlf_breaks == 0 {
        Eol::Lf
    } else if crlf_breaks == line_breaks {
        Eol::CrLf
    } else {
        Eol::Mixed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eol_is_crlf_only_when_every_line_break_is_crlf() {
        assert_eq!(detect_eol(""), Eol::Lf);
        assert_eq!(detect_eol("a\nb"), Eol::Lf);
        assert_eq!(detect_eol("a\r\nb\r\n"), Eol::CrLf);
        assert_eq!(detect_eol("a\r\nb\n"), Eol::Mixed);
        assert_eq!(detect_eol("a\rb\n"), Eol::Lf);
    }

    #[test]
    fn each_reason_bytes_are_not_text_maps_to_its_unsupported_reason() {
        let binary = [b"\0".to_vec(), Vec::new(), Vec::new()];
        let too_large = [Vec::new(), vec![b'a'; MAX_TEXT_BYTES + 1], Vec::new()];
        let non_utf8 = [Vec::new(), Vec::new(), b"caf\xe9".to_vec()];
        assert_eq!(decode_sides(binary), Err(UnsupportedReason::Binary));
        assert_eq!(decode_sides(too_large), Err(UnsupportedReason::TooLarge));
        assert_eq!(decode_sides(non_utf8), Err(UnsupportedReason::NonUtf8));
    }
}
