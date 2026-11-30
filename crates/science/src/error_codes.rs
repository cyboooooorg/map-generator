//! The check of the error codes' display, shared by every crate's tests
//! (#803). The format itself is written up in the timeline README.

/// Checks the text of every variant of an error type: one row per
/// variant, `pattern => sample => text`.
///
/// The rows build both a `match` on the patterns, with no wildcard arm,
/// and the table of samples, so a new variant does not compile until it
/// has its row, sample and text included. Each sample must match its own
/// row's pattern and display `text` exactly. A variant that only carries
/// another error of the workspace displays that error's text, so its row
/// repeats the inner error's text.
#[doc(hidden)]
#[macro_export]
macro_rules! assert_error_codes {
    ($ty:ty { $( $pattern:pat => $sample:expr => $text:expr ),+ $(,)? }) => {{
        fn covered(error: &$ty) {
            match error {
                $( $pattern => (), )+
            }
        }
        $(
            let sample: $ty = $sample;
            covered(&sample);
            assert!(
                matches!(sample, $pattern),
                "{sample:?} is not a {}",
                stringify!($pattern)
            );
            assert_eq!(sample.to_string(), ::std::string::String::from($text));
        )+
    }};
}
