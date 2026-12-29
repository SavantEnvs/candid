#![no_main]
// .did text -> IDLProg parser -> type checker.
use candid::TypeEnv;
use candid_parser::{check_prog, IDLProg};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(s) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    if let Ok(prog) = s.parse::<IDLProg>() {
        let mut env = TypeEnv::new();
        let _ = check_prog(&mut env, &prog);
    }
    Corpus::Keep
});
