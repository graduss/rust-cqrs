async fn handle_request() -> String {
    "Hello, world!".to_string()
}

fn get_router() -> Router {
    Router::new().route("/hello", get(handle_request))
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::BodyExt;
    use tower::ServiceExt; // for `app.oneshot()`

    #[tokio::test]
    async fn test_get_hello_world() {
        let app = get_router();

        let response = app
            .oneshot(
                axum::http::Request::builder()
                    .uri("/hello")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 200);

        let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&body_bytes[..], b"Hello, world!");
    }
}
