use app::models::User;
use laravel::testing::prelude::*;

fn registration() -> [(&'static str, &'static str); 4] {
    [
        ("name", "Ada Reader"),
        ("email", "Ada@Example.com"),
        ("password", "reading-list-2026"),
        ("password_confirmation", "reading-list-2026"),
    ]
}

#[laravel::test]
async fn guests_can_open_registration(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");
}

#[laravel::test]
async fn registration_opens_a_private_library_until_logout(app: Application) -> laravel::Result<()> {
    let signup = app.post("/register").form(registration()).await;
    signup.assert_redirect_to("/library");

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;
    assert!(laravel::hash::check("reading-list-2026", &user.password).await);
    assert!(user.email_verified_at.is_none());
    signup.assert_authenticated_as(&user);
    assert_eq!(user.shelves().count().await?, 3);

    let library = app.get("/library").with_cookies_from(&signup).await;
    library
        .assert_ok()
        .assert_inertia()
        .component("Library")
        .equals("readerName", "Ada Reader")
        .has_count("books", 0)
        .missing("goal")
        .missing("password");

    let refresh = app.get("/library").with_cookies_from(&library).await;
    refresh.assert_ok().assert_authenticated_as(&user);

    let logout = app.post("/logout").with_cookies_from(&refresh).await;
    logout.assert_redirect_to("/").assert_guest();
    app.get("/library")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");
    app.get("/library")
        .with_cookies_from(&refresh)
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .with_cookies_from(&logout)
        .form([("email", "Ada@Example.com"), ("password", "reading-list-2026")])
        .await
        .assert_redirect_to("/library")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn readers_can_browse_the_demo_without_registering_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/library");
    app.post("/register")
        .acting_as(&user)
        .form(registration())
        .await
        .assert_redirect_to("/library");
    app.assert_database_count("users", 1).await;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Landing")
        .equals("signedIn", true)
        .missing("books")
        .missing("readerName");

    app.get("/guest")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Library")
        .equals("signedIn", true)
        .has_count("books", 45)
        .missing("readerName");
    Ok(())
}

#[laravel::test]
async fn registration_rejects_invalid_fields_without_flashing_passwords(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "  "),
            ("email", "bad-address"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back()
        .assert_invalid(&["name", "email", "password"])
        .assert_session_missing_input("password")
        .assert_session_missing_input("password_confirmation")
        .assert_guest();

    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn passwords_must_match_the_confirmation(app: Application) {
    let mut form = registration();
    form[3] = ("password_confirmation", "another-password");
    app.post("/register")
        .form(form)
        .await
        .assert_invalid(&["password"])
        .assert_guest();
    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn duplicate_email_is_rejected_regardless_of_case(app: Application) {
    app.post("/register").form(registration()).await.assert_authenticated();
    let mut duplicate = registration();
    duplicate[1] = ("email", "ADA@example.com");
    app.post("/register")
        .form(duplicate)
        .await
        .assert_invalid(&["email"])
        .assert_guest();
    app.assert_database_count("users", 1).await;
}
