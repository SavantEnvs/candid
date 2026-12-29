#![no_main]
// TOML-like generator configuration text -> Configs -> ConfigTree, applied by random::any
// (range/text/width/value/depth/size, scoped keys) to a fixed type with a fixed seed.
use candid::TypeEnv;
use candid_parser::configs::Configs;
use candid_parser::{check_prog, IDLProg};
use libfuzzer_sys::{fuzz_target, Corpus};

const DID: &str = "type L = opt record { v : nat8; next : L };\n\
    service : { f : (record { a : text; b : vec nat; c : opt int; d : variant { X : nat64; Y : text; Z }; e : L; p : principal; r : float64 }, blob) -> () };";
const SEED: [u8; 64] = [0x5a; 64];

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(s) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    let Ok(configs) = s.parse::<Configs>() else {
        return Corpus::Reject;
    };
    let prog: IDLProg = DID.parse().unwrap();
    let mut env = TypeEnv::new();
    let actor = check_prog(&mut env, &prog).unwrap().unwrap();
    let serv = env.as_service(&actor).unwrap();
    let (_, ty) = &serv[0];
    let t = env.trace_type(ty).unwrap();
    if let candid::types::TypeInner::Func(f) = &*t {
        let _ = candid_parser::random::any(&SEED, configs, &env, &f.args, &None);
    }
    Corpus::Keep
});
