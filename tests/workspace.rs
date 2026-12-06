use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_renders_the_sample_workspace(app: Application) {
    app.get("/")
        .header("X-Inertia", "true")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Workspace");
}
