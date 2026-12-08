use laravel::testing::prelude::*;

#[laravel::test]
async fn setup_renders_the_welcome_page(app: Application) {
    app.get("/setup")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");
}
