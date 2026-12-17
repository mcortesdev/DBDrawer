use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use std::{env, error::Error, fs};

fn envelope(
    payload: &str,
    secret: &str,
    password: String,
    public: &str,
) -> Result<String, Box<dyn Error>> {
    let key = String::from_utf8(STANDARD.decode(secret.trim())?)?;
    let sk = minisign::SecretKeyBox::from_string(&key)?.into_secret_key(Some(password))?;
    let signature = minisign::sign(
        None,
        &sk,
        payload.as_bytes(),
        Some("DBDrawer native v1"),
        None,
    )?
    .to_string();
    PublicKey::from_base64(public.trim())?.verify(
        payload.as_bytes(),
        &Signature::decode(&signature)?,
        false,
    )?;
    Ok(serde_json::json!({"payload":payload,"signature":signature}).to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    let payload = fs::read_to_string("manifest.json")?;
    let signed = envelope(
        &payload,
        &env::var("TAURI_SIGNING_PRIVATE_KEY")?,
        env::var("TAURI_SIGNING_PRIVATE_KEY_PASSWORD").unwrap_or_default(),
        include_str!("../../../native/update.pub"),
    )?;
    if signed.len() > 1024 * 1024 {
        return Err("Manifiesto demasiado grande".into());
    }
    fs::write("native-latest.json", signed)?;
    Ok(())
}

#[test]
fn accepts_encrypted_key_with_empty_password() {
    // Las claves de Tauri siguen cifradas aunque la contraseña esté vacía.
    let pair = minisign::KeyPair::generate_encrypted_keypair(Some(String::new())).unwrap();
    let key = STANDARD.encode(pair.sk.to_box(None).unwrap().into_string());
    let public = pair.pk.to_base64();
    assert!(envelope("{}", &key, String::new(), &public).is_ok());
    assert!(envelope("{}", &key, "incorrecta".into(), &public).is_err());
}

#[test]
fn signed_payload_rejects_changes() {
    let pair = minisign::KeyPair::generate_encrypted_keypair(Some("demo".into())).unwrap();
    let key = STANDARD.encode(pair.sk.to_box(None).unwrap().into_string());
    let signed = envelope("{}", &key, "demo".into(), &pair.pk.to_base64()).unwrap();
    let data: serde_json::Value = serde_json::from_str(&signed).unwrap();
    let sig = Signature::decode(data["signature"].as_str().unwrap()).unwrap();
    let pk = PublicKey::from_base64(&pair.pk.to_base64()).unwrap();
    assert!(pk.verify(b"{}", &sig, false).is_ok());
    assert!(pk.verify(b"{ }", &sig, false).is_err());
}
