use parley_vous_core::read::Validator;
use serde_json::json;

fn show(name: &str, record: serde_json::Value) {
    let v = Validator::shipped().validate(&record);
    println!("{name}: {v:?}");
}

fn main() {
    show(
        "golden-withheld-unknown",
        json!({
            "event":"receipt.outputs","t":1766091600002u64,"seq":6,"run":"01MA6F00000000000000000001",
            "outputs":[
                {"slot":"secret-out","path":"secrets/token.bin","op":"produce","state":"withheld"},
                {"slot":"uncertain-out","path":"build/report.json","op":"modify","state":"unknown"}
            ],
            "_schema":{"id":"parley-vous.receipt.outputs","version":"1.0.0"}
        }),
    );
    show(
        "sha256-beside-state",
        json!({
            "event":"receipt.outputs","t":1766091600010u64,"seq":11,"run":"01MA6F00000000000000000002",
            "outputs":[{"slot":"bad-1","path":"out.bin","op":"produce","sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","state":"withheld"}],
            "_schema":{"id":"parley-vous.receipt.outputs","version":"1.0.0"}
        }),
    );
    show(
        "complete-null",
        json!({
            "event":"receipt.outputs","t":1766091600011u64,"seq":12,"run":"01MA6F00000000000000000002",
            "outputs":[{"slot":"bad-2","path":"out.bin","op":"produce","state":"unknown"}],
            "complete": null,
            "_schema":{"id":"parley-vous.receipt.outputs","version":"1.0.0"}
        }),
    );
}
