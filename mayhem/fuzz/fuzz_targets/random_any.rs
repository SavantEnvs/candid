#![no_main]
// Input = .did type text, NUL, random seed. candid_parser::random::any generates a value for each
// first-method argument type of the parsed service from the seed; the value must then survive an
// encode -> typed decode round trip.
use candid::types::TypeInner;
use candid::{IDLArgs, TypeEnv};
use candid_parser::configs::Configs;
use candid_parser::{check_prog, IDLProg};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Some(pos) = data.iter().position(|&b| b == 0) else {
        return Corpus::Reject;
    };
    let Ok(s) = std::str::from_utf8(&data[..pos]) else {
        return Corpus::Reject;
    };
    let seed = &data[pos + 1..];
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
    for (_, ty) in serv.iter() {
        let Ok(t) = env.trace_type(ty) else { continue };
        if let TypeInner::Func(f) = &*t {
            let configs: Configs = "".parse().unwrap();
            let Ok(args) = candid_parser::random::any(seed, configs, &env, &f.args, &None) else {
                continue;
            };
            let bytes = args.to_bytes().expect("generated value must encode");
            let _ = args.to_string();
            let back = IDLArgs::from_bytes_with_types(&bytes, &env, &f.args)
                .expect("encoded generated value must decode against its own types");
            let _ = back.to_bytes();
        }
    }
    Corpus::Keep
});
