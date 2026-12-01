use laravel::testing::prelude::*;

#[laravel::test]
async fn missing_api_routes_are_not_found(app: Application) {
    app.post("/api/missing")
        .header("sec-fetch-site", "cross-site")
        .json(json!({}))
        .await
        .assert_status(404)
        .assert_json(json!({ "message": "Not Found" }))
        .assert_cookie_missing("laravel_session");
}

#[laravel::test]
async fn posting_to_a_missing_page_is_not_found(app: Application) {
    app.post("/missing")
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(404);
}
