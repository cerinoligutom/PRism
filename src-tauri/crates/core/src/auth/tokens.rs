//! What keeps an account signed in, and how it's written to the keychain.

use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

/// The tokens GitHub hands out when someone signs in.
#[derive(Debug, Deserialize)]
pub struct Credential {
    pub access_token: SecretString,
    /// Buys the next pair once the access token expires. Missing for a
    /// personal access token, which keeps working until GitHub rejects it.
    #[serde(default)]
    pub refresh_token: Option<SecretString>,
}

/// One keychain entry holds both tokens, so they can't get out of step.
#[derive(Serialize)]
struct Entry<'a> {
    access_token: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<&'a str>,
}

impl Credential {
    pub fn encode(&self) -> SecretString {
        let entry = Entry {
            access_token: self.access_token.expose_secret(),
            refresh_token: self
                .refresh_token
                .as_ref()
                .map(|token| token.expose_secret()),
        };
        serde_json::to_string(&entry)
            .expect("two strings always serialise")
            .into()
    }

    /// Entries from before PRism had GitHub sign-in hold a bare personal access
    /// token.
    pub fn decode(entry: SecretString) -> Self {
        match serde_json::from_str(entry.expose_secret()) {
            Ok(credential) => credential,
            Err(_) => Self {
                access_token: entry,
                refresh_token: None,
            },
        }
    }

    pub fn has_access_token(&self, token: &SecretString) -> bool {
        self.access_token.expose_secret() == token.expose_secret()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn credential(access: &str, refresh: Option<&str>) -> Credential {
        Credential {
            access_token: SecretString::from(access),
            refresh_token: refresh.map(SecretString::from),
        }
    }

    fn exposed(credential: &Credential) -> (&str, Option<&str>) {
        (
            credential.access_token.expose_secret(),
            credential
                .refresh_token
                .as_ref()
                .map(|token| token.expose_secret()),
        )
    }

    #[test]
    fn a_stored_credential_reads_back_the_same() {
        for (access, refresh) in [("gho_a", Some("ghr_b")), ("gho_a", None)] {
            let decoded = Credential::decode(credential(access, refresh).encode());

            assert_eq!(exposed(&decoded), (access, refresh));
        }
    }

    #[test]
    fn a_token_stored_before_github_sign_in_is_used_as_it_is() {
        // The last one is an old all-hex token that happens to be valid JSON.
        for token in ["ghp_a", "github_pat_b", "1234567890"] {
            let decoded = Credential::decode(SecretString::from(token));

            assert_eq!(exposed(&decoded), (token, None));
        }
    }

    #[test]
    fn debug_output_hides_both_tokens() {
        let debug = format!("{:?}", credential("gho_a", Some("ghr_b")));

        assert!(
            !debug.contains("gho_a") && !debug.contains("ghr_b"),
            "{debug}"
        );
    }
}
