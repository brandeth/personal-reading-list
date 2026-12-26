use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_guests_can_use_the_sign_in_and_reset_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ForgotPassword");

    for path in ["/login", "/forgot-password", "/reset-password/example"] {
        app.get(path).acting_as(&user).await.assert_redirect_to("/library");
    }
    for path in ["/login", "/forgot-password", "/reset-password"] {
        app.post(path).acting_as(&user).await.assert_redirect_to("/library");
    }
    Ok(())
}

#[laravel::test]
async fn failed_sign_in_attempts_are_limited_per_reader(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "reader@example.com" }).await?;
    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", "READER@example.com"), ("password", "incorrect")])
            .await
            .assert_redirect_back()
            .assert_invalid(&["email"])
            .assert_session_missing_input("password")
            .assert_guest();
    }

    let credentials = [("email", user.email.as_str()), ("password", "password")];
    app.post("/login")
        .form(credentials)
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    app.travel(1.minutes());
    app.post("/login")
        .form(credentials)
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn remember_me_restores_access_until_logout(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "remember@example.com" }).await?;
    let login = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "1"),
        ])
        .await;
    login.assert_authenticated_as(&user);
    let remember = login.cookie("remember_web").expect("remember me cookie");

    let library = app.get("/library").cookie("remember_web", &remember).await;
    library.assert_ok().assert_inertia().equals("readerName", &user.name);
    app.post("/logout").with_cookies_from(&library).await.assert_guest();
    app.get("/library")
        .cookie("remember_web", &remember)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn separate_sessions_only_show_their_own_reader(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() { name: "Ada", email: "ada@example.com" }).await?;
    let sam = create!(User::factory() { name: "Sam", email: "sam@example.com" }).await?;

    let first = app
        .post("/login")
        .form([("email", ada.email.as_str()), ("password", "password")])
        .await;
    let second = app
        .post("/login")
        .form([("email", sam.email.as_str()), ("password", "password")])
        .await;

    first.assert_cookie_missing("remember_web");
    app.get("/library")
        .with_cookies_from(&first)
        .await
        .assert_inertia()
        .equals("readerName", "Ada");
    app.post("/logout").with_cookies_from(&first).await.assert_guest();
    app.get("/library")
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .equals("readerName", "Sam");
    Ok(())
}
