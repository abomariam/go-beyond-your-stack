use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_renders_the_goal_workspace(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Workspace");
}
