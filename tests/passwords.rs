use app::http::handlers::passwords;
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

const EMAIL: &str = "reader@example.com";

fn reset_form(token: &str) -> [(&str, &str); 4] {
    [
        ("email", EMAIL),
        ("token", token),
        ("password", "a-new-password"),
        ("password_confirmation", "a-new-password"),
    ]
}

#[laravel::test]
async fn requests_hide_account_existence_and_limit_repeated_mail(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: EMAIL }).await?;
    app.post("/forgot-password")
        .form([("email", "bad")])
        .await
        .assert_invalid(&["email"]);

    for email in ["unknown@example.com", "Reader@Example.com", EMAIL, EMAIL] {
        app.post("/forgot-password")
            .form([("email", email)])
            .await
            .assert_redirect_to("/forgot-password")
            .assert_session_has(
                "status",
                "If this email belongs to an account, a reset link will arrive shortly. Check your spam folder, too.",
            );
    }
    mail.assert_queued_to::<ResetPasswordEmail>(&user);
    mail.assert_queued_times::<ResetPasswordEmail>(1);
    app.post("/forgot-password")
        .form([("email", EMAIL)])
        .await
        .assert_too_many_requests();
    Ok(())
}

#[laravel::test]
async fn a_reset_link_changes_the_password_once_and_signs_out_old_sessions(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: EMAIL }).await?;
    let old = app
        .post("/login")
        .form([("email", EMAIL), ("password", "password"), ("remember", "1")])
        .await;
    old.assert_authenticated_as(&user);

    app.post("/forgot-password")
        .form([("email", EMAIL)])
        .await
        .assert_redirect();
    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;
    let link = emails[0]
        .text()
        .expect("plain text reset email")
        .split_whitespace()
        .find(|word| word.contains("/reset-password/"))
        .expect("reset link in email");
    app.get(link)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("email", EMAIL)
        .equals("token", token);

    let mut mismatch = reset_form(token);
    mismatch[3] = ("password_confirmation", "does-not-match");
    app.post("/reset-password")
        .form(mismatch)
        .await
        .assert_invalid(&["password"]);

    app.post("/reset-password")
        .form(reset_form(token))
        .await
        .assert_redirect_to("/login")
        .assert_session_present("status")
        .assert_guest();
    app.get("/library")
        .with_cookies_from(&old)
        .await
        .assert_redirect_to("/login");
    app.get("/library")
        .cookie("remember_web", old.cookie("remember_web").unwrap())
        .await
        .assert_redirect_to("/login");
    app.get(link)
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .missing("token")
        .missing("email");
    app.post("/reset-password")
        .form(reset_form(token))
        .await
        .assert_invalid(&["email"]);

    app.post("/login")
        .form([("email", EMAIL), ("password", "password")])
        .await
        .assert_guest()
        .assert_invalid(&["email"]);
    app.post("/login")
        .form([("email", EMAIL), ("password", "a-new-password")])
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn expired_links_cannot_change_the_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: EMAIL }).await?;
    app.post("/forgot-password")
        .form([("email", EMAIL)])
        .await
        .assert_redirect();
    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.travel(61.minutes());
    app.get(route!(passwords::edit, token = token, email = EMAIL)?)
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .missing("token")
        .missing("email");
    app.post("/reset-password")
        .form(reset_form(token))
        .await
        .assert_invalid(&["email"])
        .assert_guest();
    app.post("/login")
        .form([("email", EMAIL), ("password", "password")])
        .await
        .assert_authenticated_as(&user);
    Ok(())
}
