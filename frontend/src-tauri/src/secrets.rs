//! Windows DPAPI encryption is bound to the current Windows user.
const PREFIX: &str = "dpapi:v1:";

#[cfg(windows)]
fn crypt(value: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
    use windows::Win32::{Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN}, Foundation::{LocalFree, HLOCAL}};
    let input = CRYPT_INTEGER_BLOB { cbData: value.len().try_into().map_err(|_| "Credential is too large.")?, pbData: value.as_ptr() as *mut u8 };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        let result = if encrypt { CryptProtectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output) }
            else { CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output) };
        result.map_err(|_| "Windows could not access this credential. Re-enter the API key on this Windows account.")?;
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        Ok(bytes)
    }
}

pub fn protect(value: &str) -> Result<String, String> {
    #[cfg(windows)] { use base64::Engine; Ok(format!("{PREFIX}{}", base64::engine::general_purpose::STANDARD.encode(crypt(value.as_bytes(), true)?))) }
    #[cfg(not(windows))] { let _ = value; Err("Saved connection credentials currently require Windows secure storage.".into()) }
}

pub fn unprotect(value: &str) -> Result<String, String> {
    let Some(encoded) = value.strip_prefix(PREFIX) else { return Ok(value.into()); }; // Read legacy settings; encrypt on next save.
    #[cfg(windows)] { use base64::Engine; let bytes = base64::engine::general_purpose::STANDARD.decode(encoded).map_err(|_| "Saved credential is damaged.")?; String::from_utf8(crypt(&bytes, false)?).map_err(|_| "Saved credential is invalid.".into()) }
    #[cfg(not(windows))] { let _ = encoded; Err("This credential belongs to a Windows account. Re-enter it on this device.".into()) }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn credentials_round_trip_without_plaintext() {
        let encrypted = super::protect("synthetic-test-key").unwrap();
        assert!(!encrypted.contains("synthetic-test-key"));
        assert_eq!(super::unprotect(&encrypted).unwrap(), "synthetic-test-key");
        assert_eq!(super::unprotect("legacy-example").unwrap(), "legacy-example");
        assert!(super::unprotect("dpapi:v1:invalid").is_err());
    }
}
