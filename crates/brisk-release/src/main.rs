//! The owner's release tool.
//!
//! - `brisk-release keygen <private-key>`: makes the update key. The private key file must stay
//!   outside the repository; the printed line goes into crates/brisk/src/update_key.rs.
//! - `brisk-release sign <private-key> <latest.json>`: writes `<latest.json>.sig`.
//! - `brisk-release verify <public-key-hex> <latest.json>`: exit 0 if the signature verifies.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use rand::RngCore;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["keygen", key] => keygen(Path::new(key)),
        ["sign", key, json] => sign(Path::new(key), Path::new(json)),
        ["verify", public, json] => return verify(public, Path::new(json)),
        _ => Err("usage: brisk-release keygen <private-key> | sign <private-key> <latest.json> | verify <public-key-hex> <latest.json>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("brisk-release: {e}");
            ExitCode::from(2)
        }
    }
}

fn keygen(path: &Path) -> Result<(), String> {
    let mut seed = [0u8; 32];
    rand::rng().fill_bytes(&mut seed);
    let key = SigningKey::from_bytes(&seed);
    // create_new: an existing key is never overwritten.
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("can't create {}: {e}", path.display()))?;
    file.write_all(hex::encode(seed).as_bytes()).map_err(|e| e.to_string())?;
    println!("Private key written to {}. Keep it outside the repository, with a backup.", path.display());
    println!("Paste this line into crates/brisk/src/update_key.rs:");
    println!(
        "pub const UPDATE_PUBLIC_KEY: Option<[u8; 32]> = Some(hex32(\"{}\"));",
        hex::encode(key.verifying_key().to_bytes())
    );
    Ok(())
}

fn read_key(path: &Path) -> Result<SigningKey, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    let seed: [u8; 32] = hex::decode(text.trim())
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or("the private key file isn't 64 hex characters")?;
    Ok(SigningKey::from_bytes(&seed))
}

fn sig_path(json: &Path) -> PathBuf {
    let mut p = json.as_os_str().to_owned();
    p.push(".sig");
    PathBuf::from(p)
}

fn sign(key: &Path, json: &Path) -> Result<(), String> {
    let key = read_key(key)?;
    let bytes = std::fs::read(json).map_err(|e| format!("can't read {}: {e}", json.display()))?;
    let sig = key.sign(&bytes);
    std::fs::write(sig_path(json), format!("{}\n", hex::encode(sig.to_bytes()))).map_err(|e| e.to_string())
}

fn verify(public: &str, json: &Path) -> ExitCode {
    let ok = (|| -> Option<()> {
        let public: [u8; 32] = hex::decode(public.trim()).ok()?.try_into().ok()?;
        let key = VerifyingKey::from_bytes(&public).ok()?;
        let bytes = std::fs::read(json).ok()?;
        let sig_text = std::fs::read_to_string(sig_path(json)).ok()?;
        let sig: [u8; 64] = hex::decode(sig_text.trim()).ok()?.try_into().ok()?;
        key.verify_strict(&bytes, &Signature::from_bytes(&sig)).ok()
    })();
    if ok.is_some() {
        println!("signature OK");
        ExitCode::SUCCESS
    } else {
        eprintln!("signature does NOT verify");
        ExitCode::from(1)
    }
}
