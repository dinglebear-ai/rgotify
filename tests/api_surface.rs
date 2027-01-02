//! Offline contract tests; all upstream traffic terminates on a loopback fixture.
use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, Uri},
    response::IntoResponse,
    routing::any,
};
use gotify_mcp::{
    app::GotifyService, config::GotifyConfig, gotify::GotifyClient, mcp::router, testing,
};
use serde_json::{Value, json};
use tokio::{net::TcpListener, sync::mpsc};
use tower::ServiceExt;

type Capture = (String, String, Bytes);
async fn fixture() -> (Router, mpsc::Receiver<Capture>) {
    let (tx, rx) = mpsc::channel(64);
    let mock=Router::new().fallback(any(move |method:Method,uri:Uri,headers:HeaderMap,body:Bytes|{
 let tx=tx.clone();
 async move {
 let key=headers.get("X-Gotify-Key").map(|v|v.to_str().unwrap()).unwrap_or("");
 tx.send((format!("{method} {uri}"),key.into(),body)).await.unwrap();
 let response=match (method.as_str(),uri.path()){
 (_, "/user/400")=>return (StatusCode::BAD_REQUEST,"not-json: PRIVATE").into_response(),
 ("GET","/gotifyinfo")=>json!({"version":"fixture","registration":false}),
 ("GET","/version")=>json!({"version":"fixture","commit":"fixture"}),
 ("GET","/health")=>json!({"status":"ok"}),
 ("GET","/user")=>json!([{"id":7,"name":"fixture","admin":true}]),
 ("GET","/client")=>json!([{"id":7,"name":"fixture"}]),
 ("GET","/application")=>json!([{"name":"app","id":7,"token":"PRIVATE","description":"keep","defaultPriority":4}]),
 ("GET","/plugin")=>json!([{"id":7,"token":"PRIVATE"}]),
 ("GET","/application/8/message")=>json!([{"id":76,"message":"legacy"}]),
 ("GET","/application/9/message")=>json!({"unexpected":true}),
 ("GET","/user/401")=>return (StatusCode::OK,"x".repeat(4*1024*1024+1)).into_response(),
 ("GET","/message"|"/application/7/message")=>json!({"messages":[{"id":77,"message":"start"}],"paging":{"size":1,"since":77,"next":"/message?since=77"}}),
 ("DELETE",_)|("POST","/plugin/7/enable"|"/plugin/7/disable")=>return StatusCode::OK.into_response(),
 _=>json!({"id":7,"token":"PRIVATE","nested":{"password":"PRIVATE"}})
 };
 axum::Json(response).into_response()
 }
 }));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(listener, mock).await.unwrap();
    });
    let mut state = testing::bearer_state("fixture");
    state.service = GotifyService::new(
        GotifyClient::new(&GotifyConfig {
            url,
            client_token: "client".into(),
            app_token: "app".into(),
            allow_destructive: false,
        })
        .unwrap(),
        false,
    );
    (router(state), rx)
}
async fn call(app: &Router, name: &str, args: Value) -> Value {
    let body = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":args}});
    let req = Request::post("/mcp")
        .header("Host", "localhost:3100")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream")
        .header("Authorization", "Bearer fixture")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), 200);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("PRIVATE"));
    serde_json::from_slice(&bytes).unwrap()
}
fn success(v: Value) -> Value {
    assert!(
        v["error"].is_null() && v["result"]["isError"] != true,
        "{v}"
    );
    let text: Value =
        serde_json::from_str(v["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let structured = &v["result"]["structuredContent"];
    assert!(structured.is_object(), "{v}");
    assert!(
        structured.get("unstructured").is_none(),
        "unexpected fallback: {v}"
    );
    if text.is_array() {
        assert!(
            ["applications", "clients", "plugins", "users"]
                .iter()
                .any(|key| structured[*key] == text)
        );
    } else {
        assert_eq!(structured, &text);
    }
    text
}
#[tokio::test]
async fn gotify_v3_routes_and_token_selection() {
    let (app, mut rx) = fixture().await;
    for (action, args, route) in [
        ("info", json!({}), "GET /gotifyinfo"),
        ("health", json!({}), "GET /health"),
        ("version", json!({}), "GET /version"),
        ("plugins", json!({}), "GET /plugin"),
        ("users", json!({}), "GET /user"),
        ("user", json!({"user_id":7}), "GET /user/7"),
        ("me", json!({}), "GET /current/user"),
        ("clients", json!({}), "GET /client"),
        ("applications", json!({}), "GET /application"),
        (
            "update_client",
            json!({"client_id":7,"name":"c","expires_after_inactivity_seconds":30}),
            "PUT /client/7",
        ),
        (
            "create_client",
            json!({"name":"c","expires_after_inactivity_seconds":30}),
            "POST /client",
        ),
        (
            "delete_client",
            json!({"client_id":7,"confirm":true}),
            "DELETE /client/7",
        ),
        (
            "create_application",
            json!({"name":"app"}),
            "POST /application",
        ),
        (
            "delete_application",
            json!({"app_id":7,"confirm":true}),
            "DELETE /application/7",
        ),
        (
            "delete_application_messages",
            json!({"app_id":7,"confirm":true}),
            "DELETE /application/7/message",
        ),
        (
            "delete_application_image",
            json!({"app_id":7,"confirm":true}),
            "DELETE /application/7/image",
        ),
        (
            "upload_application_image",
            json!({"app_id":7,"image_base64":"R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==","confirm":true}),
            "POST /application/7/image",
        ),
        (
            "enable_plugin",
            json!({"plugin_id":7,"confirm":true}),
            "POST /plugin/7/enable",
        ),
        (
            "disable_plugin",
            json!({"plugin_id":7,"confirm":true}),
            "POST /plugin/7/disable",
        ),
        ("send", json!({"message":"offline"}), "POST /message"),
        (
            "messages",
            json!({"query":"no match"}),
            "GET /message?limit=50",
        ),
        (
            "messages",
            json!({"app_id":7,"since":99,"limit":10}),
            "GET /application/7/message?limit=10&since=99",
        ),
        (
            "delete_message",
            json!({"id":7,"confirm":true}),
            "DELETE /message/7",
        ),
        (
            "delete_all_messages",
            json!({"confirm":true}),
            "DELETE /message",
        ),
    ] {
        let output = success(call(&app, &format!("gotify_{action}"), args).await);
        let (actual, key, body) = rx.try_recv().unwrap();
        assert_eq!(actual, route);
        assert_eq!(
            key,
            match action {
                "health" | "info" | "version" => "",
                "send" => "app",
                _ => "client",
            }
        );
        match action {
            "update_client" | "create_client" => assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                json!({"name":"c","expiresAfterInactivitySeconds":30})
            ),
            "messages" => assert_eq!(output["next_since"], 77),
            "upload_application_image" => assert!(
                String::from_utf8_lossy(&body).contains("name=\"file\"; filename=\"icon.gif\"")
            ),
            _ => {}
        }
    }
    success(call(&app, "gotify_help", json!({})).await);
    success(call(&app, "gotify_status", json!({})).await);
    assert_eq!(rx.try_recv().unwrap().0, "GET /health");
    success(
        call(
            &app,
            "gotify_update_application",
            json!({"app_id":7,"name":"new","sort_key":"a2"}),
        )
        .await,
    );
    assert_eq!(rx.try_recv().unwrap().0, "GET /application");
    let (route, _, body) = rx.try_recv().unwrap();
    assert_eq!(route, "PUT /application/7");
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({"name":"new","description":"keep","defaultPriority":4,"sortKey":"a2"})
    );
    success(call(&app, "gotify", json!({"action":"applications"})).await);
    assert_eq!(rx.try_recv().unwrap().0, "GET /application");
    assert_eq!(
        call(&app, "gotify_user", json!({"user_id":400})).await["result"]["isError"],
        true
    );
}
#[tokio::test]
async fn rejects_invalid_arguments_and_unconfirmed_changes_before_io() {
    let (app, mut rx) = fixture().await;
    for (name, args) in [
        (
            "gotify_health",
            json!({"action":"send","message":"unexpected"}),
        ),
        ("gotify_messages", json!({"limit":201})),
        ("gotify_messages", json!({"offset":-1})),
        ("gotify", json!({"action":"send","message":5})),
        ("gotify_update_client", json!({"client_id":0,"name":"x"})),
        ("gotify_update_application", json!({"app_id":1})),
        (
            "gotify_upload_application_image",
            json!({"app_id":1,"image_base64":"dGV4dA==","confirm":true}),
        ),
        (
            "gotify_delete_application_messages",
            json!({"app_id":7,"confirm":"true"}),
        ),
        ("gotify_delete_application_image", json!({"app_id":7})),
        ("gotify_disable_plugin", json!({"plugin_id":7})),
        ("gotify_enable_plugin", json!({"plugin_id":7})),
        (
            "gotify_delete_all_messages",
            json!({"app_id":7,"confirm":true}),
        ),
    ] {
        let v = call(&app, name, args).await;
        assert!(
            v["error"].is_object() || v["result"]["isError"] == true,
            "{v}"
        );
    }
    assert!(rx.try_recv().is_err());
}

#[tokio::test]
async fn handles_legacy_pages_and_fails_on_invalid_or_oversized_responses() {
    let (app, _rx) = fixture().await;
    let result = success(call(&app, "gotify_messages", json!({"app_id":8,"limit":1})).await);
    assert_eq!(result["next_since"], 76);
    let invalid = call(&app, "gotify_messages", json!({"app_id":9})).await;
    assert_eq!(invalid["result"]["isError"], true);
    let oversized = call(&app, "gotify_user", json!({"user_id":401})).await;
    assert_eq!(oversized["result"]["isError"], true);
}
