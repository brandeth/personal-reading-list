# Bookshelf

Bookshelf is a personal reading tracker built with Laravel for Rust, Inertia, React and PostgreSQL. See the [project specification and implementation checklist](docs/project-specification.md) for the current phase, design decisions, remaining tasks and verification steps.

With dependencies installed and the local database configured and migrated, run `laravel dev` and visit [Bookshelf](http://localhost:8000). Choose **Try as Guest** to open [the demo library](http://localhost:8000/guest) with 45 sample books from the Frontend Mentor Bookshelf challenge and covers from Open Library.

In the demo, manage custom shelves, move books and edit the 2026 reading goal from Overview. Changes survive a refresh and expire with the session (`SESSION_LIFETIME` defaults to 120 minutes of inactivity). New accounts start empty. Demo edits never transfer to a private library.

[Register](http://localhost:8000/register) or [sign in](http://localhost:8000/login) to open your [private library](http://localhost:8000/library). Choose **Remember me** on a trusted device to stay signed in after the session expires. The demo library stays separate from your account.

## Searching for books

Use **Search saved books** to look through your shelves by title, author, ISBN or note. The demo updates as you type. In a private library, press Enter to search all your saved books.

Choose **Search catalog** (**Catalog** on small screens) to search [Open Library](https://openlibrary.org/dev/docs/api/search) by title, author or ISBN. The catalog opens over the current library and shows up to 24 books at a time. Only submitted catalog queries go to Open Library.

Select **Want to Read** to save a book in one click, or use the adjacent arrow to add it directly to another shelf. **Already Saved** means the work is in this library. Open the saved book to move it. Guest additions last for the demo session. Account additions stay in the private library.

If a result expires, run the search again. Bookshelf needs a work ID, edition ID or valid ISBN to save a result. If all three are missing, try a different listing.

The server caches successful searches for 15 minutes and allows one new provider request per second across readers sharing the same cache. Keep a shared cache store such as the default database in production. Set `OPEN_LIBRARY_CONTACT` to a public contact email for the application's User-Agent before regular use. See [Open Library’s usage guidelines](https://openlibrary.org/developers/api).

## Testing password reset locally

With the default `MAIL_MAILER=log`, the queue worker prints the reset email to the application log. If your PowerShell session sets `RUST_LOG=warn`, it overrides `LOG_LEVEL=info` and hides the link. Start the development server and queue worker with info logging in that terminal.

```powershell
$env:RUST_LOG = 'info'
laravel dev
```

Use [Forgot password](http://localhost:8000/forgot-password) with a registered email and open the link from the queue output. The link works once for up to an hour. Resetting your password signs you out on all devices. Keep these logs private. For real delivery, configure a mail provider and sender, set `APP_NAME=Bookshelf` and the correct `APP_URL`, and keep the queue worker running.

<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Contributing

We welcome bug reports and feature ideas as [issues](https://github.com/laravel/rust/issues). This repository doesn't accept pull requests from outside contributors. Instead, once the Laravel team approves an issue, an agent makes the change and opens the pull request. To learn what makes a good issue and what happens after you open one, check out the [contribution guide](CONTRIBUTING.md).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
