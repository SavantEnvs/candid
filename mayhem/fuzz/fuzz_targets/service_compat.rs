#![no_main]
// Two .did services (split at the first NUL byte): subtype and equality checks.
use candid_parser::utils::{service_compatible, service_equal, CandidSource};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Some(pos) = data.iter().position(|&b| b == 0) else {
        return Corpus::Reject;
    };
    let (Ok(a), Ok(b)) = (
        std::str::from_utf8(&data[..pos]),
        std::str::from_utf8(&data[pos + 1..]),
    ) else {
        return Corpus::Reject;
    };
    let _ = service_compatible(CandidSource::Text(a), CandidSource::Text(b));
    let _ = service_equal(CandidSource::Text(a), CandidSource::Text(b));
    Corpus::Keep
});
