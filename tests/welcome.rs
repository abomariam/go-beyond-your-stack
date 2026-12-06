use laravel::testing::prelude::*;

#[laravel::test]
async fn setup_renders_the_welcome_page(app: Application) {
    app.get("/setup")
        .header("X-Inertia", "true")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");
}
