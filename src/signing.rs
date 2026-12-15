// Signs the Apple profiles with the openssl command, the one of the Docker image
// The result is a DER encoded CMS/PKCS#7 SignedData that contains the profile
use rocket::tokio::task::spawn_blocking;
use std::env;
use std::io::Write;
use std::process::{Command, Stdio};

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct SigningConfig {
    pub cert: String,
    pub key: String,
    pub chain: Option<String>,
}

impl SigningConfig {
    // Ok(None): signing is not configured, Err: it is only configured in part
    pub fn from_env() -> Result<Option<SigningConfig>, String> {
        // Empty is the same as not set, a ConfigMap or an .env file can have empty values
        let get = |name: &str| env::var(name).ok().filter(|value| !value.is_empty());

        match (get("SIGN_CERT"), get("SIGN_KEY"), get("SIGN_CHAIN")) {
            (Some(cert), Some(key), chain) => Ok(Some(SigningConfig { cert, key, chain })),
            (None, None, None) => Ok(None),
            _ => Err("SIGN_CERT and SIGN_KEY must both be set".to_string()),
        }
    }

    // Blocking. The files are read each time, a renewed certificate needs no restart
    pub fn sign(&self, content: &[u8]) -> Result<Vec<u8>, String> {
        let mut command = Command::new("openssl");
        command
            .args(["cms", "-sign", "-binary", "-nodetach"])
            .args(["-outform", "DER", "-md", "sha256"])
            // Makes a key that has a passphrase fail, instead of asking for it
            .args(["-passin", "pass:"])
            .args(["-signer", &self.cert, "-inkey", &self.key]);
        match &self.chain {
            Some(chain) => command.args(["-certfile", chain]),
            // Include all the certificates of the file, it can be a full chain.
            // -nocerts: without it the first one is added twice, OpenSSL < 3.2 refuses that
            None => command.args(["-nocerts", "-certfile", &self.cert]),
        };

        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("can not run openssl: {}", e))?;
        // openssl reads all its input before it writes, this can not deadlock.
        // The pipe is closed at the end of the statement.
        let written = child.stdin.take().unwrap().write_all(content);
        let output = child
            .wait_with_output()
            .map_err(|e| format!("can not run openssl: {}", e))?;

        // Before the write error: openssl exits early when it can not use a file
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        written.map_err(|e| format!("can not write to openssl: {}", e))?;
        Ok(output.stdout)
    }
}

// None: not configured or failed, the profile has to be sent as it is
pub async fn sign_profile(profile: &str) -> Option<Vec<u8>> {
    let content = profile.as_bytes().to_vec();
    let result = match SigningConfig::from_env() {
        Ok(None) => return None,
        Ok(Some(config)) => spawn_blocking(move || config.sign(&content))
            .await
            .unwrap_or_else(|e| Err(e.to_string())),
        Err(e) => Err(e),
    };
    // Not error!(): Rocket hides it in release builds by default
    result
        .map_err(|e| eprintln!("Apple profile not signed: {}", e))
        .ok()
}

// Does a test signature, to show a configuration problem at startup
pub fn status() -> String {
    match SigningConfig::from_env() {
        Ok(None) => "disabled".to_string(),
        Ok(Some(config)) => match config.sign(b"test") {
            Ok(_) => "enabled".to_string(),
            Err(e) => format!("failed, the profiles will not be signed: {}", e),
        },
        Err(e) => format!("failed, the profiles will not be signed: {}", e),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    // A CA and a certificate issued by it, in a folder removed on drop
    pub struct TestCerts(PathBuf);

    impl TestCerts {
        pub fn new(name: &str) -> TestCerts {
            let dir = env::temp_dir().join(format!("sign-{}-{}", name, std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            let certs = TestCerts(dir);
            let new_key = "-newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes";
            certs.openssl(&format!(
                "req -x509 {new_key} -subj /CN=ca -keyout ca.key -out ca.pem"
            ));
            certs.openssl(&format!(
                "req {new_key} -subj /CN=leaf -keyout privkey.pem -out leaf.csr"
            ));
            certs.openssl(
                "x509 -req -in leaf.csr -CA ca.pem -CAkey ca.key -set_serial 2 -out cert.pem",
            );
            let chain = certs.read("cert.pem") + &certs.read("ca.pem");
            fs::write(certs.0.join("fullchain.pem"), chain).unwrap();
            certs
        }

        pub fn path(&self, file: &str) -> String {
            self.0.join(file).to_str().unwrap().to_string()
        }

        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }

        pub fn openssl(&self, args: &str) -> Vec<u8> {
            let output = Command::new("openssl")
                .args(args.split_whitespace())
                .current_dir(&self.0)
                .output()
                .expect("the tests need the openssl command");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "openssl {}: {}", args, stderr);
            output.stdout
        }

        // Checks the signature against the CA and returns the signed content
        pub fn verify(&self, signed: &[u8]) -> Vec<u8> {
            fs::write(self.0.join("signed.der"), signed).unwrap();
            self.openssl("cms -verify -binary -inform DER -in signed.der -CAfile ca.pem")
        }

        fn count_certs(&self, signed: &[u8]) -> usize {
            fs::write(self.0.join("signed.der"), signed).unwrap();
            let certs = self.openssl("pkcs7 -inform DER -in signed.der -print_certs");
            String::from_utf8(certs)
                .unwrap()
                .matches("BEGIN CERT")
                .count()
        }

        fn config(&self, cert: &str, key: &str, chain: Option<&str>) -> SigningConfig {
            SigningConfig {
                cert: self.path(cert),
                key: self.path(key),
                chain: chain.map(|file| self.path(file)),
            }
        }
    }

    impl Drop for TestCerts {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn test_from_env() {
        let from_env = |cert, key, chain| {
            temp_env::with_vars(
                vec![
                    ("SIGN_CERT", cert),
                    ("SIGN_KEY", key),
                    ("SIGN_CHAIN", chain),
                ],
                SigningConfig::from_env,
            )
        };
        let config = |chain: Option<&str>| SigningConfig {
            cert: "c".to_string(),
            key: "k".to_string(),
            chain: chain.map(str::to_string),
        };

        assert_eq!(Ok(None), from_env(None, None, None));
        assert_eq!(Ok(None), from_env(Some(""), Some(""), Some("")));
        assert_eq!(Ok(Some(config(None))), from_env(Some("c"), Some("k"), None));
        assert_eq!(
            Ok(Some(config(None))),
            from_env(Some("c"), Some("k"), Some(""))
        );
        assert_eq!(
            Ok(Some(config(Some("ch")))),
            from_env(Some("c"), Some("k"), Some("ch"))
        );
        assert!(from_env(Some("c"), None, None).is_err());
        assert!(from_env(None, Some("k"), None).is_err());
        assert!(from_env(None, None, Some("ch")).is_err());
    }

    #[test]
    fn test_sign() {
        let certs = TestCerts::new("sign");
        // The line endings must not change
        let content = "<plist>\n\r\né</plist>\n".as_bytes();

        for (cert, chain, expected_certs) in [
            ("cert.pem", None, 1),
            ("fullchain.pem", None, 2),
            ("cert.pem", Some("ca.pem"), 2),
            ("fullchain.pem", Some("ca.pem"), 2),
        ] {
            let signed = certs
                .config(cert, "privkey.pem", chain)
                .sign(content)
                .unwrap();
            // DER: an ASN.1 sequence, not the text of a PEM or S/MIME output
            assert_eq!(0x30, signed[0]);
            assert_eq!(content, certs.verify(&signed));
            assert_eq!(expected_certs, certs.count_certs(&signed));
        }
    }

    #[test]
    fn test_sign_errors() {
        let certs = TestCerts::new("errors");
        certs.openssl("ec -in privkey.pem -aes256 -passout pass:secret -out encrypted.pem");

        for (cert, key, chain) in [
            ("missing.pem", "privkey.pem", None),
            ("cert.pem", "missing.pem", None),
            ("cert.pem", "privkey.pem", Some("missing.pem")),
            // Not the key of the certificate
            ("cert.pem", "ca.key", None),
            // Not a certificate
            ("privkey.pem", "privkey.pem", None),
            ("cert.pem", "encrypted.pem", None),
        ] {
            let error = certs.config(cert, key, chain).sign(b"test").unwrap_err();
            assert!(!error.is_empty());
        }
    }
}
