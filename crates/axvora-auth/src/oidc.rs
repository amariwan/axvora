//! OpenID Connect discovery and JWKS verification.
//!
//! This module deliberately contains no HTTP client. An application fetches
//! the discovery document and the JWKS with the transport it already has, then
//! supplies them through [`JwksSource`]. That keeps AXVORA provider-neutral
//! and keeps token validation testable without a network.
//!
//! Security rules enforced here:
//!
//! - Only algorithms explicitly allowed by the verifier are accepted. `none`
//!   and HMAC algorithms are rejected by default, preventing algorithm
//!   confusion when a JWKS contains asymmetric keys.
//! - Issuer, audience, expiry, and subject are validated.
//! - An unknown `kid` triggers at most one JWKS refresh per configured
//!   interval, so hostile tokens cannot force unbounded fetches.
//! - A failed fetch never falls back to an unsigned or weaker path.

use std::sync::RwLock;
use std::time::{Duration, Instant};

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde::Deserialize;

use crate::{AuthError, AuthenticationMethod, JwtClaims, Principal, TokenVerifier};

/// OpenID Connect provider metadata (the subset AXVORA needs).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OidcDiscovery {
    /// Exact issuer identifier; it must match the `iss` claim.
    pub issuer: String,
    /// Endpoint where the browser authenticates.
    pub authorization_endpoint: String,
    /// Endpoint that exchanges codes for tokens.
    pub token_endpoint: String,
    /// Endpoint serving the JSON Web Key Set.
    pub jwks_uri: String,
    #[serde(default)]
    pub userinfo_endpoint: Option<String>,
    #[serde(default)]
    pub end_session_endpoint: Option<String>,
    #[serde(default)]
    pub scopes_supported: Vec<String>,
    #[serde(default)]
    pub response_types_supported: Vec<String>,
    #[serde(default)]
    pub code_challenge_methods_supported: Vec<String>,
    /// Advertised support for OIDC back-channel logout.
    #[serde(default)]
    pub backchannel_logout_supported: Option<bool>,
    /// Advertised support for `sid` in back-channel logout tokens.
    #[serde(default)]
    pub backchannel_logout_session_supported: Option<bool>,
}

impl OidcDiscovery {
    /// Parses provider metadata, rejecting documents without an issuer or
    /// JWKS location.
    pub fn from_json(json: &str) -> Result<Self, AuthError> {
        let discovery: Self = serde_json::from_str(json)
            .map_err(|error| AuthError::ProviderMetadata(error.to_string()))?;
        if discovery.issuer.trim().is_empty() {
            return Err(AuthError::ProviderMetadata(
                "issuer must not be empty".to_owned(),
            ));
        }
        if discovery.jwks_uri.trim().is_empty() {
            return Err(AuthError::ProviderMetadata(
                "jwks_uri must not be empty".to_owned(),
            ));
        }
        Ok(discovery)
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    pub fn jwks_uri(&self) -> &str {
        &self.jwks_uri
    }
}

/// One JSON Web Key. Only signing keys are accepted.
#[derive(Clone, Debug, Deserialize)]
struct RawJwk {
    kty: String,
    #[serde(default)]
    kid: Option<String>,
    #[serde(default)]
    alg: Option<String>,
    #[serde(default, rename = "use")]
    intended_use: Option<String>,
    #[serde(default)]
    n: Option<String>,
    #[serde(default)]
    e: Option<String>,
    #[serde(default)]
    crv: Option<String>,
    #[serde(default)]
    x: Option<String>,
    #[serde(default)]
    y: Option<String>,
}

/// A parsed JSON Web Key Set.
#[derive(Clone, Debug, Default)]
pub struct JwkSet {
    keys: Vec<RawJwk>,
}

impl JwkSet {
    /// Parses a JWKS document.
    pub fn from_json(json: &str) -> Result<Self, AuthError> {
        #[derive(Deserialize)]
        struct Document {
            #[serde(default)]
            keys: Vec<RawJwk>,
        }
        let document: Document = serde_json::from_str(json)
            .map_err(|error| AuthError::ProviderMetadata(error.to_string()))?;
        Ok(Self {
            keys: document.keys,
        })
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Finds a usable verification key for the requested algorithm.
    ///
    /// A key is usable when it is a signing key, its declared algorithm (if
    /// any) matches, its type matches the algorithm family, and its `kid`
    /// matches when the token names one.
    pub fn decoding_key(&self, kid: Option<&str>, algorithm: Algorithm) -> Option<DecodingKey> {
        let mut candidates = self.keys.iter().filter(|key| {
            key.intended_use
                .as_deref()
                .is_none_or(|intended| intended == "sig")
                && key
                    .alg
                    .as_deref()
                    .is_none_or(|declared| matches_algorithm(declared, algorithm))
                && key_matches_algorithm(key, algorithm)
        });
        match kid {
            Some(kid) => candidates
                .find(|key| key.kid.as_deref() == Some(kid))
                .and_then(|key| build_key(key, algorithm)),
            None => {
                let first = candidates.next()?;
                // Without a kid, ambiguity is unsafe: only a single usable key
                // may be selected.
                if candidates.next().is_some() {
                    return None;
                }
                build_key(first, algorithm)
            }
        }
    }
}

fn matches_algorithm(declared: &str, algorithm: Algorithm) -> bool {
    match declared.to_ascii_uppercase().as_str() {
        "RS256" => algorithm == Algorithm::RS256,
        "RS384" => algorithm == Algorithm::RS384,
        "RS512" => algorithm == Algorithm::RS512,
        "PS256" => algorithm == Algorithm::PS256,
        "PS384" => algorithm == Algorithm::PS384,
        "PS512" => algorithm == Algorithm::PS512,
        "ES256" => algorithm == Algorithm::ES256,
        "ES384" => algorithm == Algorithm::ES384,
        _ => false,
    }
}

fn key_matches_algorithm(key: &RawJwk, algorithm: Algorithm) -> bool {
    match algorithm {
        Algorithm::RS256
        | Algorithm::RS384
        | Algorithm::RS512
        | Algorithm::PS256
        | Algorithm::PS384
        | Algorithm::PS512 => key.kty == "RSA" && key.n.is_some() && key.e.is_some(),
        Algorithm::ES256 | Algorithm::ES384 => {
            let expected_curve = if algorithm == Algorithm::ES256 {
                "P-256"
            } else {
                "P-384"
            };
            key.kty == "EC"
                && key.crv.as_deref() == Some(expected_curve)
                && key.x.is_some()
                && key.y.is_some()
        }
        _ => false,
    }
}

fn build_key(key: &RawJwk, algorithm: Algorithm) -> Option<DecodingKey> {
    match algorithm {
        Algorithm::RS256
        | Algorithm::RS384
        | Algorithm::RS512
        | Algorithm::PS256
        | Algorithm::PS384
        | Algorithm::PS512 => {
            DecodingKey::from_rsa_components(key.n.as_deref()?, key.e.as_deref()?).ok()
        }
        Algorithm::ES256 | Algorithm::ES384 => {
            DecodingKey::from_ec_components(key.x.as_deref()?, key.y.as_deref()?).ok()
        }
        _ => None,
    }
}

/// Supplies the current JWKS. Implementations use whatever HTTP transport the
/// application already depends on; they must surface failures instead of
/// returning an empty set.
pub trait JwksSource: Send + Sync {
    fn fetch(&self) -> Result<JwkSet, AuthError>;
}

/// Fixed key set, useful for tests and static deployments.
#[derive(Clone, Debug)]
pub struct StaticJwks(pub JwkSet);

impl JwksSource for StaticJwks {
    fn fetch(&self) -> Result<JwkSet, AuthError> {
        Ok(self.0.clone())
    }
}

struct Cache {
    keys: Option<JwkSet>,
    last_refresh: Option<Instant>,
    fetches: u64,
}

/// Verifies JWTs against a rotating JWKS.
pub struct OidcVerifier<S: JwksSource> {
    issuer: String,
    audience: Vec<String>,
    algorithms: Vec<Algorithm>,
    source: S,
    cache: RwLock<Cache>,
    minimum_refresh_interval: Duration,
    leeway: u64,
}

impl<S: JwksSource> OidcVerifier<S> {
    /// Creates a verifier for an issuer and its expected audiences.
    ///
    /// The default algorithm allow-list is RS256, RS384, RS512, PS256, PS384,
    /// PS512, ES256, and ES384. HMAC and `none` are never allowed.
    pub fn new(
        issuer: impl Into<String>,
        audiences: &[&str],
        source: S,
    ) -> Result<Self, AuthError> {
        if audiences.is_empty() {
            return Err(AuthError::NotConfigured);
        }
        Ok(Self {
            issuer: issuer.into(),
            audience: audiences.iter().map(|value| (*value).to_owned()).collect(),
            algorithms: vec![
                Algorithm::RS256,
                Algorithm::RS384,
                Algorithm::RS512,
                Algorithm::PS256,
                Algorithm::PS384,
                Algorithm::PS512,
                Algorithm::ES256,
                Algorithm::ES384,
            ],
            source,
            cache: RwLock::new(Cache {
                keys: None,
                last_refresh: None,
                fetches: 0,
            }),
            minimum_refresh_interval: Duration::from_secs(30),
            leeway: 30,
        })
    }

    /// Replaces the algorithm allow-list with a subset of asymmetric
    /// algorithms. HMAC algorithms are dropped.
    pub fn with_algorithms(mut self, algorithms: &[Algorithm]) -> Self {
        self.algorithms = algorithms
            .iter()
            .copied()
            .filter(|algorithm| is_asymmetric(*algorithm))
            .collect();
        self
    }

    /// Sets the minimum interval between JWKS refreshes.
    pub fn with_minimum_refresh_interval(mut self, interval: Duration) -> Self {
        self.minimum_refresh_interval = interval;
        self
    }

    /// Number of JWKS fetch attempts performed so far (observability and tests).
    pub fn fetch_count(&self) -> u64 {
        read_cache(&self.cache).fetches
    }

    /// Forces a JWKS refresh, respecting the configured interval unless
    /// `force` is set.
    pub fn refresh(&self, force: bool) -> Result<(), AuthError> {
        let mut cache = write_cache(&self.cache);
        if !force
            && cache
                .last_refresh
                .is_some_and(|last| last.elapsed() < self.minimum_refresh_interval)
        {
            return Ok(());
        }
        // Start the cooldown before fetching so a failing provider cannot be
        // hammered by repeated unknown-key tokens. Keep any existing key set
        // until a replacement has been fetched successfully.
        cache.last_refresh = Some(Instant::now());
        cache.fetches += 1;
        let keys = self.source.fetch()?;
        cache.keys = Some(keys);
        Ok(())
    }

    fn key_for(&self, kid: Option<&str>, algorithm: Algorithm) -> Result<DecodingKey, AuthError> {
        if let Some(key) = self.cached_key(kid, algorithm) {
            return Ok(key);
        }
        self.refresh(false)?;
        self.cached_key(kid, algorithm)
            .ok_or(AuthError::InvalidCredentials)
    }

    fn cached_key(&self, kid: Option<&str>, algorithm: Algorithm) -> Option<DecodingKey> {
        read_cache(&self.cache)
            .keys
            .as_ref()
            .and_then(|keys| keys.decoding_key(kid, algorithm))
    }
}

impl<S: JwksSource> TokenVerifier for OidcVerifier<S> {
    fn verify(&self, token: &str) -> Result<Principal, AuthError> {
        let header = decode_header(token).map_err(|_| AuthError::InvalidCredentials)?;
        if !self.algorithms.contains(&header.alg) {
            return Err(AuthError::InvalidCredentials);
        }
        let key = self.key_for(header.kid.as_deref(), header.alg)?;
        let mut validation = Validation::new(header.alg);
        validation.leeway = self.leeway;
        validation.set_required_spec_claims(&["exp", "sub", "iss", "aud"]);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.set_audience(&self.audience.iter().map(String::as_str).collect::<Vec<_>>());
        let data = decode::<JwtClaims>(token, &key, &validation)
            .map_err(|_| AuthError::InvalidCredentials)?;
        let claims = data.claims;
        let mut principal = Principal::authenticated(claims.sub, AuthenticationMethod::BearerJwt);
        principal.roles = claims.roles.into_iter().collect();
        principal.tenant = claims.tenant;
        for (name, value) in claims.extra {
            principal.attributes.insert(name, value);
        }
        Ok(principal)
    }
}

fn is_asymmetric(algorithm: Algorithm) -> bool {
    !matches!(
        algorithm,
        Algorithm::HS256 | Algorithm::HS384 | Algorithm::HS512
    )
}

fn read_cache(cache: &RwLock<Cache>) -> std::sync::RwLockReadGuard<'_, Cache> {
    cache
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn write_cache(cache: &RwLock<Cache>) -> std::sync::RwLockWriteGuard<'_, Cache> {
    cache
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Audience, JwtClaims};
    use jsonwebtoken::{EncodingKey, Header, encode};
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Test-only RSA key. Never use it outside these tests.
    const TEST_KEY: &str = "-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQDVpQHx5vZGS+AX
k7BB77tsamBspp7uYbBS5a3IxRZXyb4a0PlnGR8S/EV3IQp7B7mQEYd0euNCLPTV
Ci4d2Z9pnY8atJDwnqwvSdGX7v7YQay0f4P8pDv/FdnGx+3qT0ZHfcFEPlUQsLbv
pGUMMqtOUX+w4nsrQTDzCb4Vqt2bZ2zybaadnMA9zn6CUMw9X4PEc/Wzb+2nook/
0zEVhxut7qv9P6Qbrs3TphWikNcPd8FOp+omBw0d+TAqoj9e7Iue6cLM9UviEWD7
ZWepQvMQWfNuY+mybS5gxQHxAFSbsmCU7181GFVIAIqINB7ogsxKF8sTGAWN9ohV
MzZaSOfzAgMBAAECggEAMfQEeeaqY7JfAbQ/DJO8q3NN+2mUFKHTw/Y/BYgLmtgp
coS1I+WMTfidV2bq1+xs92IZ3WLUW0c+scdRFBqrutqjuLdKgnBfSylD7/XqMW9d
rdB48GwIOTMHOgLKPrRtds7RDx9R7XacN3klRU5dnpDQve+eo/T4uILpJpDOgwSk
5/xdUdcMPDy1hR5DeRkGbtQ7cbInJJKZLWqO/ToPwo62ZQed7SuAIKKRd9on8N37
M55OTUnyLBn3uXQyW+vNYfohdY58dx71wnlUni+wbhUhECca3njDOBYBSh7vlPWG
chizvE46XpYR1Y0EevRYb7ONXxxLlhQdPxC2EMZtXQKBgQDp6BGSZPN3z8JFIZH3
Q6eiHprOBa2tnL7oE3RzcIko/dOVP/nHuOON3Yy3Uy3p8fPNvRV0JxlnmpNH2C4/
2yxEQ9lhLxy6t3gi5lshufRkYsXUBQ6xPJCdHrF+Jj7lio2+LjXecAg3sqqYmJX5
lC+bPnOoYyYdUA3eHdtWjW1kXQKBgQDp0v+lWr6VEMkPbDnwixSVpQkFxBoYTXwt
+W2tiOhhW3SCrNVpO4S8VGDR3o7TXtJpZ8OpmaZx1NKTtKVm5mhoEgpNH4NqElvh
zB2GlpDc6vLNuJGBTqZJBbZe3EkArE07gTXI0v8lts7Vao3U3zujLr3NuW5u4462
YBuFMYe4jwKBgQCdKDiONNfEm0m66xhImyNJcOiwHe6YZGV8Rn4KhgUSDqEXeXmY
sGfrzHycO/3wXolhpXaBqTePfbMRJXXFn7v5TeEDRAU4isbkJAP9ABTtUdP7ZT5+
5OOBPbshuA6waUxdCG1XO8y5p4ipqHOz0dW+p9JLw/o63avDnind2H40XQKBgDgS
ZUPd8v4EPHL6XRqV/6WzIerEEA3r5u+PdQG8Zx2RtOrxT2wg3b/b7Cvn1xBRGNw2
CfHN6uA5TRYmp9N5RWhPizDbccQqCuam8B2qVarknL1AmYQMvEuelxFAejEzIII4
hhFWp+D/abI8Dy8RKVgEiXegFB97amnJuk/ChO15AoGBAK5HZLdM9F4QVFXsMWCu
kVLc2To1Do54q0s3f1cnU/vA+kuZFWKD/3lur0R+mqmwXZ5ZP9VdG2jpI8yDs3mk
uUCix2tcfj0PAiwHx+c1oa4LtgRYoHdDxrEZxlForieO+q3a0UKkhX9TW6qhYXil
ylXI9ev4mVKcWHiw6qJiRpNU
-----END PRIVATE KEY-----";

    const JWKS: &str = r#"{"keys":[
        {"kty":"RSA","kid":"test-key","use":"sig","alg":"RS256",
         "n":"1aUB8eb2RkvgF5OwQe-7bGpgbKae7mGwUuWtyMUWV8m-GtD5ZxkfEvxFdyEKewe5kBGHdHrjQiz01QouHdmfaZ2PGrSQ8J6sL0nRl-7-2EGstH-D_KQ7_xXZxsft6k9GR33BRD5VELC276RlDDKrTlF_sOJ7K0Ew8wm-Fardm2ds8m2mnZzAPc5-glDMPV-DxHP1s2_tp6KJP9MxFYcbre6r_T-kG67N06YVopDXD3fBTqfqJgcNHfkwKqI_XuyLnunCzPVL4hFg-2VnqULzEFnzbmPpsm0uYMUB8QBUm7JglO9fNRhVSACKiDQe6ILMShfLExgFjfaIVTM2Wkjn8w",
         "e":"AQAB"}
    ]}"#;

    const ISSUER: &str = "https://issuer.test";
    const AUDIENCE: &str = "axvora-api";

    fn key() -> EncodingKey {
        EncodingKey::from_rsa_pem(TEST_KEY.as_bytes()).unwrap_or_else(|error| panic!("{error}"))
    }

    fn claims(exp_offset: i64) -> JwtClaims {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        JwtClaims {
            sub: "user-1".to_owned(),
            exp: (i64::try_from(now).unwrap_or_default() + exp_offset).max(0) as u64,
            iat: Some(now),
            nbf: None,
            iss: Some(ISSUER.to_owned()),
            aud: Some(Audience::One(AUDIENCE.to_owned())),
            roles: vec!["admin".to_owned(), "reader".to_owned()],
            tenant: Some("acme".to_owned()),
            extra: BTreeMap::from([("email".to_owned(), serde_json::json!("ada@example.test"))]),
        }
    }

    fn sign(
        kid: Option<&str>,
        claims: &JwtClaims,
        algorithm: Algorithm,
        key: &EncodingKey,
    ) -> String {
        let mut header = Header::new(algorithm);
        header.kid = kid.map(str::to_owned);
        encode(&header, claims, key).unwrap_or_else(|error| panic!("{error}"))
    }

    fn verifier() -> OidcVerifier<StaticJwks> {
        OidcVerifier::new(
            ISSUER,
            &[AUDIENCE],
            StaticJwks(JwkSet::from_json(JWKS).unwrap_or_else(|error| panic!("{error}"))),
        )
        .unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn discovery_rejects_incomplete_documents() {
        assert!(OidcDiscovery::from_json("{}").is_err());
        assert!(
            OidcDiscovery::from_json(
                r#"{"issuer":"https://issuer.test","authorization_endpoint":"a","token_endpoint":"b","jwks_uri":""}"#
            )
            .is_err()
        );
        let discovery = OidcDiscovery::from_json(
            r#"{"issuer":"https://issuer.test","authorization_endpoint":"https://issuer.test/auth","token_endpoint":"https://issuer.test/token","jwks_uri":"https://issuer.test/jwks"}"#,
        )
        .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(discovery.issuer(), ISSUER);
    }

    #[test]
    fn jwks_selects_only_matching_signing_keys() {
        let keys = JwkSet::from_json(JWKS).unwrap_or_else(|error| panic!("{error}"));
        assert!(
            keys.decoding_key(Some("test-key"), Algorithm::RS256)
                .is_some()
        );
        assert!(keys.decoding_key(Some("other"), Algorithm::RS256).is_none());
        assert!(
            keys.decoding_key(Some("test-key"), Algorithm::HS256)
                .is_none()
        );
        assert!(keys.decoding_key(None, Algorithm::RS256).is_some());
        assert!(!JwkSet::default().len() != 0);
        assert!(
            JwkSet::default()
                .decoding_key(None, Algorithm::RS256)
                .is_none()
        );
    }

    #[test]
    fn verifies_valid_token_and_copies_claims() {
        let verifier = verifier();
        let token = sign(Some("test-key"), &claims(300), Algorithm::RS256, &key());
        let principal = verifier
            .verify(&token)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(principal.subject, "user-1");
        assert_eq!(principal.tenant.as_deref(), Some("acme"));
        assert!(principal.roles.contains("admin"));
        assert_eq!(
            principal.attributes.get("email"),
            Some(&serde_json::json!("ada@example.test"))
        );
        assert_eq!(principal.method, AuthenticationMethod::BearerJwt);
    }

    #[test]
    fn rejects_expired_wrong_issuer_and_wrong_audience() {
        let verifier = verifier();
        let expired = sign(Some("test-key"), &claims(-3600), Algorithm::RS256, &key());
        assert_eq!(
            verifier.verify(&expired),
            Err(AuthError::InvalidCredentials)
        );

        let mut wrong_issuer = claims(300);
        wrong_issuer.iss = Some("https://attacker.test".to_owned());
        let token = sign(Some("test-key"), &wrong_issuer, Algorithm::RS256, &key());
        assert_eq!(verifier.verify(&token), Err(AuthError::InvalidCredentials));

        let mut wrong_audience = claims(300);
        wrong_audience.aud = Some(Audience::One("other-api".to_owned()));
        let token = sign(Some("test-key"), &wrong_audience, Algorithm::RS256, &key());
        assert_eq!(verifier.verify(&token), Err(AuthError::InvalidCredentials));
    }

    #[test]
    fn rejects_hmac_algorithm_confusion() {
        let verifier = verifier();
        let token = sign(
            Some("test-key"),
            &claims(300),
            Algorithm::HS256,
            &EncodingKey::from_secret(b"public-key-bytes"),
        );
        assert_eq!(verifier.verify(&token), Err(AuthError::InvalidCredentials));
        assert_eq!(verifier.fetch_count(), 0, "rejected before any JWKS fetch");
    }

    #[test]
    fn unknown_kid_refreshes_at_most_once_per_interval() {
        struct CountingSource {
            fetches: Arc<AtomicUsize>,
        }

        impl JwksSource for CountingSource {
            fn fetch(&self) -> Result<JwkSet, AuthError> {
                self.fetches.fetch_add(1, Ordering::SeqCst);
                JwkSet::from_json(JWKS)
            }
        }

        let fetches = Arc::new(AtomicUsize::new(0));
        let verifier = OidcVerifier::new(
            ISSUER,
            &[AUDIENCE],
            CountingSource {
                fetches: Arc::clone(&fetches),
            },
        )
        .unwrap_or_else(|error| panic!("{error}"));
        let token = sign(Some("unknown"), &claims(300), Algorithm::RS256, &key());
        assert_eq!(verifier.verify(&token), Err(AuthError::InvalidCredentials));
        assert_eq!(verifier.verify(&token), Err(AuthError::InvalidCredentials));
        assert_eq!(fetches.load(Ordering::SeqCst), 1);
        verifier
            .refresh(true)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(fetches.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn unknown_kid_refresh_loads_the_rotated_key_set() {
        struct RotatingSource {
            fetches: AtomicUsize,
        }

        impl JwksSource for RotatingSource {
            fn fetch(&self) -> Result<JwkSet, AuthError> {
                let fetch = self.fetches.fetch_add(1, Ordering::SeqCst);
                let jwks = if fetch == 0 {
                    JWKS.to_owned()
                } else {
                    JWKS.replace("test-key", "rotated-key")
                };
                JwkSet::from_json(&jwks)
            }
        }

        let verifier = OidcVerifier::new(
            ISSUER,
            &[AUDIENCE],
            RotatingSource {
                fetches: AtomicUsize::new(0),
            },
        )
        .unwrap_or_else(|error| panic!("{error}"))
        .with_minimum_refresh_interval(Duration::ZERO);
        let token = sign(Some("rotated-key"), &claims(300), Algorithm::RS256, &key());

        assert_eq!(verifier.verify(&token), Err(AuthError::InvalidCredentials));
        assert_eq!(
            verifier
                .verify(&token)
                .unwrap_or_else(|error| panic!("{error}"))
                .subject,
            "user-1"
        );
        assert_eq!(verifier.fetch_count(), 2);
    }

    #[test]
    fn failed_jwks_fetches_are_rate_limited_and_counted() {
        struct FailingSource {
            fetches: Arc<AtomicUsize>,
        }

        impl JwksSource for FailingSource {
            fn fetch(&self) -> Result<JwkSet, AuthError> {
                self.fetches.fetch_add(1, Ordering::SeqCst);
                Err(AuthError::ProviderUnavailable)
            }
        }

        let fetches = Arc::new(AtomicUsize::new(0));
        let verifier = OidcVerifier::new(
            ISSUER,
            &[AUDIENCE],
            FailingSource {
                fetches: Arc::clone(&fetches),
            },
        )
        .unwrap_or_else(|error| panic!("{error}"))
        .with_minimum_refresh_interval(Duration::from_secs(60));

        assert_eq!(verifier.refresh(false), Err(AuthError::ProviderUnavailable));
        assert_eq!(verifier.refresh(false), Ok(()));
        assert_eq!(fetches.load(Ordering::SeqCst), 1);
        assert_eq!(verifier.fetch_count(), 1);

        assert_eq!(verifier.refresh(true), Err(AuthError::ProviderUnavailable));
        assert_eq!(fetches.load(Ordering::SeqCst), 2);
        assert_eq!(verifier.fetch_count(), 2);
    }
}
