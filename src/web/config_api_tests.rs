use super::BucketSelectionRequest;

#[test]
fn parses_bucket_selection_request() {
    let request: BucketSelectionRequest =
        serde_json::from_str(r#"{"bucket":"photos"}"#).expect("request should parse");

    assert_eq!(
        "photos",
        request.bucket_name().expect("bucket should be valid")
    );
}

#[test]
fn rejects_blank_bucket_selection_request() {
    let request: BucketSelectionRequest =
        serde_json::from_str(r#"{"bucket":"  "}"#).expect("request should parse");

    let err = request
        .bucket_name()
        .expect_err("blank bucket should be rejected");

    assert_eq!("bucket 名称不能为空", err.to_string());
}
