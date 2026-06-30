use super::{ApiResponse, PrefixPathRequest};

#[test]
fn serializes_success_response_envelope() {
    let response = ApiResponse::success("ok");
    let value = serde_json::to_value(response).expect("response should serialize");

    assert_eq!(true, value["ok"]);
    assert_eq!("ok", value["data"]);
    assert_eq!(serde_json::Value::Null, value["error"]);
}

#[test]
fn serializes_error_response_envelope() {
    let response = ApiResponse::<()>::failure("boom".to_string());
    let value = serde_json::to_value(response).expect("response should serialize");

    assert_eq!(false, value["ok"]);
    assert_eq!(serde_json::Value::Null, value["data"]);
    assert_eq!("boom", value["error"]);
}

#[test]
fn parses_prefix_path_request() {
    let request: PrefixPathRequest =
        serde_json::from_str(r#"{"local_dir":"/tmp/demo","prefix":"backup"}"#)
            .expect("request should parse");

    assert_eq!("/tmp/demo", request.local_dir);
    assert_eq!("backup", request.prefix);
}
