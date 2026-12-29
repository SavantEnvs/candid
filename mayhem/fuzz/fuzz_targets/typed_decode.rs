#![no_main]
// Input = .did type text, NUL, binary message. Decodes the message against the
// parsed service's first method argument types (wire-type -> expected-type coercion).
use candid::{DecoderConfig, IDLArgs, TypeEnv};
use candid::types::TypeInner;
use candid_parser::{check_prog, IDLProg};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Some(pos) = data.iter().position(|&b| b == 0) else {
        return Corpus::Reject;
    };
    let Ok(s) = std::str::from_utf8(&data[..pos]) else {
        return Corpus::Reject;
    };
    let bytes = &data[pos + 1..];
    let Ok(prog) = s.parse::<IDLProg>() else {
        return Corpus::Reject;
    };
    let mut env = TypeEnv::new();
    let Ok(Some(actor)) = check_prog(&mut env, &prog) else {
        return Corpus::Reject;
    };
    let Ok(serv) = env.as_service(&actor) else {
        return Corpus::Reject;
    };
    let mut config = DecoderConfig::new();
    config.set_decoding_quota(1_000_000);
    config.set_skipping_quota(10_000);
    for (_, ty) in serv.iter() {
        let Ok(t) = env.trace_type(ty) else { continue };
        if let TypeInner::Func(f) = &*t {
            if let Ok(args) = IDLArgs::from_bytes_with_types_with_config(bytes, &env, &f.args, &config) {
                let _ = args.to_bytes();
            }
        }
    }
    Corpus::Keep
});
