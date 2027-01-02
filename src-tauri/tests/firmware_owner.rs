//! Exercise the shipped entry point and pipe protocol. Always force mock mode.
use serde_json::Value;
use std::{
    io::Write,
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};

#[test]
fn child_enforces_the_model_gate_and_stops_at_eof() {
    for model in ["1", "other"] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_control-center"))
            .arg("--firmware-owner")
            .env("CC_MOCK", model)
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(
                br#"{"Read":"Sensors"}
{"Write":{"Fan":"automatic"}}
{"Query":"Capabilities"}
"#,
            )
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        let messages: Vec<Value> = String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[1]["Ok"][18], 55);
        assert_eq!(messages[3]["Ok"].as_array().unwrap().len(), 256);
        if model == "other" {
            assert_eq!(messages[2]["Err"], "OtherLaptop");
        } else {
            assert_eq!(messages[2]["Ok"].as_array().unwrap().len(), 256);
        }
    }
}
