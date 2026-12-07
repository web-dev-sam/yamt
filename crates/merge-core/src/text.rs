use crate::MAX_TEXT_BYTES;

const BINARY_PROBE_LEN: usize = 8000;

/// Why bytes are not shown as text (risk RK6): the merge window's rule, which the conflict count shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhyNotText {
    /// A side holds a NUL within the bytes git probes.
    Binary,
    /// A side is over `MAX_TEXT_BYTES`.
    TooLarge,
    /// A side is not UTF-8.
    NonUtf8,
}

/// git's binary heuristic: a NUL within the first 8000 bytes (xdiff-interface.c `FIRST_FEW_BYTES`).
#[must_use]
pub fn is_binary(bytes: &[u8]) -> bool {
    let probe = bytes.get(..BINARY_PROBE_LEN).unwrap_or(bytes);
    probe.contains(&b'\0')
}

/// Three sides as texts: `Binary` when any side is, else `TooLarge` when any is over `MAX_TEXT_BYTES`, else
/// `NonUtf8` when any is not UTF-8. The order of the sides is kept.
pub fn decode_texts(sides: [Vec<u8>; 3]) -> Result<[String; 3], WhyNotText> {
    if sides.iter().any(|side| is_binary(side)) {
        return Err(WhyNotText::Binary);
    }
    if sides.iter().any(|side| side.len() > MAX_TEXT_BYTES) {
        return Err(WhyNotText::TooLarge);
    }
    let [base, local, remote] = sides;
    Ok([to_text(base)?, to_text(local)?, to_text(remote)?])
}

fn to_text(bytes: Vec<u8>) -> Result<String, WhyNotText> {
    String::from_utf8(bytes).map_err(|_| WhyNotText::NonUtf8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_one(side: Vec<u8>) -> Result<[String; 3], WhyNotText> {
        decode_texts([Vec::new(), side, Vec::new()])
    }

    #[test]
    fn nul_after_the_probe_window_is_still_text() {
        let mut bytes = vec![b'a'; BINARY_PROBE_LEN];
        bytes.push(b'\0');
        assert!(decode_one(bytes).is_ok());
        let mut bytes = vec![b'a'; BINARY_PROBE_LEN - 1];
        bytes.push(b'\0');
        assert_eq!(decode_one(bytes), Err(WhyNotText::Binary));
    }

    #[test]
    fn a_side_of_exactly_the_size_limit_decodes_and_one_byte_more_is_too_large() {
        assert!(decode_one(vec![b'a'; MAX_TEXT_BYTES]).is_ok());
        assert_eq!(
            decode_one(vec![b'a'; MAX_TEXT_BYTES + 1]),
            Err(WhyNotText::TooLarge)
        );
    }

    #[test]
    fn each_check_runs_across_all_sides_binary_then_too_large_then_non_utf8() {
        let latin1 = b"caf\xe9\n".to_vec();
        let binary = b"\0binary".to_vec();
        let too_large = vec![b'a'; MAX_TEXT_BYTES + 1];
        let binary_after_non_utf8 = [latin1.clone(), binary.clone(), Vec::new()];
        let too_large_after_non_utf8 = [latin1.clone(), Vec::new(), too_large.clone()];
        let binary_after_too_large = [too_large, Vec::new(), binary];
        assert_eq!(decode_texts(binary_after_non_utf8), Err(WhyNotText::Binary));
        assert_eq!(
            decode_texts(too_large_after_non_utf8),
            Err(WhyNotText::TooLarge)
        );
        assert_eq!(
            decode_texts(binary_after_too_large),
            Err(WhyNotText::Binary)
        );
        assert_eq!(
            decode_texts([Vec::new(), Vec::new(), latin1]),
            Err(WhyNotText::NonUtf8)
        );
    }

    #[test]
    fn decoded_texts_keep_the_order_of_the_sides() {
        let sides = [b"base".to_vec(), b"local".to_vec(), b"remote".to_vec()];
        assert_eq!(
            decode_texts(sides),
            Ok(["base".to_owned(), "local".to_owned(), "remote".to_owned()])
        );
    }
}
