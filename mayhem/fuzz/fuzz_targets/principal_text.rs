#![no_main]
// Principal text (base32 + CRC) and raw-slice parsing; text form must round-trip.
use ic_principal::Principal;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        if let Ok(p) = Principal::from_text(s) {
            let t = p.to_text();
            assert_eq!(Principal::from_text(&t).unwrap(), p);
        }
    }
    if let Ok(p) = Principal::try_from_slice(data) {
        assert_eq!(Principal::from_text(p.to_text()).unwrap(), p);
        assert_eq!(p.as_slice(), data);
    }
});
