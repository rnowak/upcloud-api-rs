use crate::test_support::{Canned, MockServer};
use crate::{AuthMode, Client, Error};

#[test]
fn debug_output_redacts_credentials() {
    let bearer = Client::with_bearer_token("ucat_super_secret").unwrap();
    let basic = Client::with_basic_auth("alice", "hunter2-password").unwrap();
    let out = format!(
        "{bearer:?} {basic:?} {:?}",
        Client::builder().bearer_token("ucat_b")
    );
    assert!(!out.contains("ucat_super_secret"));
    assert!(!out.contains("hunter2-password"));
    assert!(!out.contains("ucat_b\""));
    assert!(out.contains("alice"));
    assert_eq!(
        format!("{:?}", AuthMode::Bearer("x".into())),
        "Bearer([REDACTED])"
    );
}

#[tokio::test]
async fn sends_bearer_token_and_json_headers() {
    let server = MockServer::start(vec![Canned::json(200, r#"{"zones":{"zone":[]}}"#)]).await;
    server.client().zones().list().await.unwrap();
    let req = &server.requests()[0];
    let header = |name: &str| {
        req.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(
        header("authorization"),
        Some("Bearer ucat_test_token_value")
    );
    assert_eq!(header("accept"), Some("application/json"));
}

#[tokio::test]
async fn structured_api_error_is_mapped() {
    let server = MockServer::start(vec![Canned::json(
        404,
        r#"{"error":{"error_code":"SERVER_NOT_FOUND","error_message":"The server does not exist."}}"#,
    )])
    .await;
    let err = server.client().servers().get("0000").await.unwrap_err();
    assert!(err.is_not_found());
    let Error::Api(api) = err else {
        panic!("expected API error")
    };
    assert_eq!(api.error_code, crate::ErrorCode::ServerNotFound);
    assert_eq!(api.status, 404);
}

#[tokio::test]
async fn non_json_error_body_is_truncated_to_one_line() {
    let body = format!("<html>\n{}</html>", "x".repeat(2000));
    let server = MockServer::start(vec![Canned::text(502, body)]).await;
    let err = server.client().servers().get("0000").await.unwrap_err();
    assert_eq!(err.status(), Some(502));
    let Error::Api(api) = err else {
        panic!("expected API error")
    };
    assert!(matches!(api.error_code, crate::ErrorCode::Unknown(_)));
    assert!(api.error_message.chars().count() <= 257);
    assert!(!api.error_message.contains('\n'));
}

#[tokio::test]
async fn empty_error_body_reports_status() {
    let server = MockServer::start(vec![Canned::empty(503)]).await;
    let err = server.client().servers().get("0000").await.unwrap_err();
    let Error::Api(api) = err else {
        panic!("expected API error")
    };
    assert_eq!(api.error_message, "HTTP 503");
}

#[tokio::test]
async fn malformed_success_body_does_not_echo_content() {
    let server = MockServer::start(vec![Canned::json(
        201,
        r#"{"access_key_id": 7, "secret_access_key": "TOP-SECRET-VALUE"}"#,
    )])
    .await;
    let err = server
        .client()
        .object_storage()
        .create_user_access_key("svc", "user")
        .await
        .unwrap_err();
    let Error::Decode(decode) = &err else {
        panic!("expected decode error, got {err:?}")
    };
    assert_eq!(decode.status, 201);
    assert_eq!(decode.category, "data");
    let shown = format!("{err} {err:?}");
    assert!(!shown.contains("TOP-SECRET-VALUE"));
    assert!(!shown.contains("access_key_id"));
}

#[tokio::test]
async fn truncated_success_body_is_a_decode_error() {
    let server = MockServer::start(vec![Canned::json(200, r#"{"server": {"uuid": "#)]).await;
    let err = server.client().servers().get("0000").await.unwrap_err();
    assert!(matches!(err, Error::Decode(ref d) if d.category == "eof"));
}

#[tokio::test]
async fn secret_response_fields_are_redacted_in_debug() {
    let server = MockServer::start(vec![Canned::json(
        201,
        r#"{"access_key_id":"AKIA1","secret_access_key":"TOP-SECRET-VALUE","status":"Active"}"#,
    )])
    .await;
    let key = server
        .client()
        .object_storage()
        .create_user_access_key("svc", "user")
        .await
        .unwrap();
    let req = &server.requests()[0];
    assert_eq!(req.method, "POST");
    assert_eq!(
        server.targets(),
        ["/1.3/object-storage-2/svc/users/user/access-keys"]
    );
    assert!(req.body.is_empty());
    assert!(!format!("{key:?}").contains("TOP-SECRET-VALUE"));
    assert_eq!(
        key.secret_access_key.as_ref().map(|s| s.expose_secret()),
        Some("TOP-SECRET-VALUE")
    );
}

#[test]
fn path_segments_are_percent_encoded() {
    use crate::client::seg;
    assert_eq!(seg("abc-123_x.y~z").unwrap(), "abc-123_x.y~z");
    assert_eq!(seg("a/b?c#d%e f").unwrap(), "a%2Fb%3Fc%23d%25e%20f");
    assert_eq!(seg("2a04:3540::1").unwrap(), "2a04:3540::1");
    assert_eq!(seg("user@x").unwrap(), "user@x");
    assert_eq!(seg("ä").unwrap(), "%C3%A4");
    assert_eq!(seg(7u32).unwrap(), "7");
    for bad in ["", ".", ".."] {
        assert!(matches!(seg(bad), Err(Error::InvalidArgument(_))));
    }
}

#[tokio::test]
async fn names_cannot_escape_their_path_segment() {
    let server = MockServer::start(vec![Canned::empty(204)]).await;
    server
        .client()
        .object_storage()
        .detach_user_policy("svc-1", "../x", "p/../../y?z")
        .await
        .unwrap();
    assert_eq!(
        server.targets(),
        ["/1.3/object-storage-2/svc-1/users/..%2Fx/policies/p%2F..%2F..%2Fy%3Fz"]
    );
}

#[tokio::test]
async fn dot_segment_is_rejected_before_sending() {
    let server = MockServer::start(vec![]).await;
    let err = server
        .client()
        .object_storage()
        .get_user("svc", "..")
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidArgument(_)));
    assert!(server.requests().is_empty());
}
