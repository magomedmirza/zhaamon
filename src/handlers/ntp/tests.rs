use super::*;

#[test]
fn sntp_fields_are_version_specific_and_partial() {
    let req: NtpClientReq =
        serde_json::from_str(r#"{"secondary_ntp":"","primary_ntp":"2001:db8::1"}"#).unwrap();
    assert_eq!(
        req.params("ros6").unwrap(),
        [("primary-ntp", "2001:db8::1"), ("secondary-ntp", "0.0.0.0")]
    );
    assert!(req.params("ros7").is_err());
    let invalid: NtpClientReq =
        serde_json::from_str(r#"{"primary_ntp":"time.cloudflare.com"}"#).unwrap();
    assert!(invalid.params("ros6").is_err());
    let toggle: NtpClientReq = serde_json::from_str(r#"{"enabled":true}"#).unwrap();
    assert_eq!(toggle.params("ros7").unwrap(), [("enabled", "yes")]);
    assert_eq!(toggle.params("ros8plus").unwrap(), [("enabled", "yes")]);
}
