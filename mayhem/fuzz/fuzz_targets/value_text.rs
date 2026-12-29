#![no_main]
// Textual Candid values -> IDLArgs (lalrpop grammar + logos lexer), then encode/decode.
use candid::IDLArgs;
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(s) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    if let Ok(args) = candid_parser::parse_idl_args(s) {
        let _ = args.to_string();
        if let Ok(bytes) = args.to_bytes() {
            let _ = IDLArgs::from_bytes(&bytes);
        }
    }
    let _ = candid_parser::parse_idl_value(s);
    Corpus::Keep
});
