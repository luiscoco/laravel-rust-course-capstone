use laravel::testing::prelude::*;
#[laravel::test]
async fn capstone_smoke(app: Application) {
    app.get("/up").await.assert_ok();
    app.get("/api/catalog/1").await
        .assert_ok().assert_json_path("id", 1);
}
