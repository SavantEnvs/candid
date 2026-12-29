#![no_main]
// .did text -> parse + check -> every binding generator and the pretty printer.
use candid::TypeEnv;
use std::str::FromStr;
use candid_parser::bindings::{javascript, motoko, rust, typescript};
use candid_parser::configs::Configs;
use candid_parser::syntax::{pretty_print, IDLMergedProg};
use candid_parser::{check_prog, IDLProg};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(s) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    let Ok(prog) = s.parse::<IDLProg>() else {
        return Corpus::Reject;
    };
    let mut env = TypeEnv::new();
    let Ok(actor) = check_prog(&mut env, &prog) else {
        return Corpus::Reject;
    };
    let merged = IDLMergedProg::new(prog);
    let _ = pretty_print(&merged);
    let _ = javascript::compile(&env, &actor);
    let _ = typescript::compile(&env, &actor, &merged);
    let _ = motoko::compile(&env, &actor, &merged);
    let config = rust::Config::new(Configs::from_str("").unwrap());
    let _ = rust::compile(&config, &env, &actor, &merged, rust::ExternalConfig::default());
    Corpus::Keep
});


