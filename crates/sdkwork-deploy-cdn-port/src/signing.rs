//! Provider request-signing test vectors.
//!
//! Provider signing lives in `sdkwork-open-libs`; these tests pin the published
//! Aliyun RPC HMAC-SHA1 and webhook HMAC-SHA256 outputs of those helpers.

#[cfg(test)]
mod tests {
    use sdkwork_open_aliyun::dns::sign_hmac_sha1;
    use sdkwork_open_core::webhook::{sign_hmac_sha256_hex, verify_hmac_sha256_payload};

    /// Pins the signature primitive itself against an external oracle.
    ///
    /// `+sKhUqRXs4rwAayX6SKxZSXBUm4=` is what both
    /// `openssl dgst -sha1 -hmac 'testsecret&' -binary | base64` and
    /// `node -e "crypto.createHmac('sha1','testsecret&').update(msg).digest('base64')"`
    /// produce for the message `GET&%2F&Action%3DDescribeRegions`.
    #[test]
    fn aliyun_rpc_hmac_sha1_matches_an_external_oracle() {
        let signature = sign_hmac_sha1("testsecret", b"GET&%2F&Action%3DDescribeRegions");
        assert_eq!(signature, "+sKhUqRXs4rwAayX6SKxZSXBUm4=");
    }

    #[test]
    fn webhook_hmac_sha256_matches_rfc4231_case1() {
        let secret = "\u{0b}".repeat(20);
        assert_eq!(
            sign_hmac_sha256_hex(&secret, b"Hi There"),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn webhook_hmac_sha256_verifies_a_valid_signature() {
        let secret = "webhook-secret";
        let payload = b"payload";
        let signature = sign_hmac_sha256_hex(secret, payload);
        assert!(verify_hmac_sha256_payload(secret, payload, &signature).is_ok());
    }
}
