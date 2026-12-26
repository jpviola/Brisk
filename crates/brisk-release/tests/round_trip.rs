use std::process::Command;

fn tool() -> Command {
    Command::new(env!("CARGO_BIN_EXE_brisk-release"))
}

#[test]
fn keygen_sign_verify_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("k");
    let out = tool().arg("keygen").arg(&key).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let start = stdout.find("Some(hex32(\"").expect("prints the key line") + "Some(hex32(\"".len();
    let public = &stdout[start..start + 64];
    assert!(public.bytes().all(|b| b.is_ascii_hexdigit()), "{public}");
    assert_eq!(stdout.as_bytes()[start + 64], b'"');

    // Never overwrites a key.
    assert!(!tool().arg("keygen").arg(&key).status().unwrap().success());

    let json = dir.path().join("latest.json");
    std::fs::write(&json, br#"{"version":"0.2.0"}"#).unwrap();
    assert!(tool().arg("sign").arg(&key).arg(&json).status().unwrap().success());
    let sig = std::fs::read(dir.path().join("latest.json.sig")).unwrap();
    assert_eq!(sig.len(), 129);

    assert_eq!(tool().arg("verify").arg(public).arg(&json).status().unwrap().code(), Some(0));
    std::fs::write(&json, br#"{"version":"0.2.1"}"#).unwrap();
    assert_eq!(tool().arg("verify").arg(public).arg(&json).status().unwrap().code(), Some(1));
}
