# Bookshelf project specification

Bookshelf is a private reading tracker for readers who want to organize a collection, pick up where they left off, and reflect on a year of reading. A visitor can explore a populated library before deciding whether to create an account. Social feeds, public reviews and ads are outside the core scope.

This checklist is the project plan and progress record. Work in order unless a user request or dependency changes the priority. A checked box means the stated behavior is implemented and verified. Keep partial work open, record limitations, and recommend the first actionable unchecked item after each change.

## Reference and design decisions

- Based on the Frontend Mentor Bookshelf product challenge in the local, Git-ignored `design-reference/personal-reading-list/`. The brief, 12 core requirements, technical requirements and accessibility guide define the release. The preview is a concept. The brand kit guides the visual system.
- Use the existing Laravel for Rust, PostgreSQL, Inertia, React, TypeScript, Tailwind and Vite Plus stack. Use Open Library for catalog search. Guest data is disposable. Account libraries persist across sessions and devices.
- The public landing page at `/` links to the demo at `/guest`, which opens on Currently Reading. The tracked [guest fixture](../database/seeders/guest-books.json) combines the supplied JSON metadata with selected CSV ratings and notes. Where the CSV differs, the preview determines the shelves, progress and goal. Dates are illustrative. Keep the fixture usable without the ignored folder.
- All Books is an aggregate. Each book belongs to one shelf. Favorites is a sample custom shelf. The 2026 demo has 20 Read entries, 15 finished in 2026 and 5 earlier. Calculate goal progress from completion dates, independently of shelf counts.
- Use paper `#faf8f5`, linen `#f3f0eb`, white surfaces, ink `#2c2420` and copper `#a8612b`. Use darker foregrounds for contrast. Use Lora for titles and notes, Inter for controls, Lucide icons, 2:3 covers, soft shadows and a 4 px spacing scale. A 240 px desktop rail becomes a one-tap drawer on narrow screens.

## Phase 1 — Browse a guest library

- [x] Render the guest library at `/guest` through Inertia with 45 unique entries across five primary genres. Show counts for All Books (45), Currently Reading (5), Want to Read (15), Read (20) and Favorites (5).
- [x] Open on Project Hail Mary (65%), Educated (30%), The Name of the Wind (82%), Deep Work (15%) and Circe (47%) in recent order. Show 15 of 24 books, 63% complete and 9 remaining.
- [x] Filter shelf names. Search the entire guest library by title, author, ISBN or note as the reader types. Clearing restores the selected shelf. Offer recovery for no matches. Sort by date added, title, author, date read or rating.
- [x] Open read-only details with available metadata, progress, dates, rating, notes and an Open Library link when ISBN exists. Reserve cover space and handle missing or failed images, missing ISBNs, missing page counts, multiple authors and long titles.
- [x] Provide responsive cards, keyboard navigation, visible focus, progress values, a skip link, a mobile drawer and dismissible details.

## Phase 2 — Accounts and guest entry

- [x] **2.1 Registration and private library.** Use the existing User model and session guard. Validate name, email, password and confirmation. Register and sign in, redirect to `/library`, show an empty personal library and allow sign-out. Test duplicate email, invalid input, guest redirects, refresh and logout. Keep the demo separate.
- [x] **2.2 Returning readers.** Add sign-in, persistent sessions, password reset requests and expiring email links. Test invalid credentials, throttling and expired or reused links. Verify that sessions cannot expose another reader's data.
- [x] **2.3 Landing page.** Move the demo to `/guest`. At `/` show a hero, a cover or shelf showcase, three to four benefits, Sign Up, Try as Guest and a sign-in link. Enter the demo in one click. Explain what is temporary and what an account saves. Avoid blocking guest browsing.

## Phase 3 — Persistent libraries and shelf management

- [x] **3.1 Data model.** Add forward migrations and models for normalized books, shelves and library entries. Store source work and edition IDs, nullable ISBNs, contributors, cover, publisher, description, page count, genres and publication date. Uniquely constrain reader and work, index owner, shelf and sort keys, and enforce same-owner membership. Preserve a metadata snapshot.
- [x] **3.2 Shelf actions.** Provision the three protected defaults. Create, rename, manually reorder and delete custom shelves. Confirm deletion and move affected entries to Want to Read in one transaction. Move books between shelves and refresh counts. Test ownership, empty states and concurrent changes.
- [x] **3.3 Overview.** Show totals, completions this year, a goal or a set-goal action, current reads, and five to eight previews per shelf with See all. Page larger shelves. Sort and filter by genre, author and rating on the server. Verify 100+ entries without loading the whole library per shelf.
- [x] **3.4 Guest changes.** Start with the fixture, isolate changes by session, and discard on expiry. Keep guest features aligned with each subsequent phase. New accounts start empty and all demo changes stay separate.

## Phase 4 — Find and add books

- [x] **4.1 Catalog search.** Distinguish Open Library discovery from searching saved books. Support title, author and ISBN, 20–30 results at a time, more results, covers, authors, first publication year and page count. Provide loading, no-match, offline, timeout, rate-limit and retry states. Cache and throttle provider calls, targeting at most one sustained request per second.
- [x] **4.2 Add to shelf.** Offer one-action Want to Read and a shelf chooser. Group editions by work ID, normalize ISBNs and handle missing identifiers without merging unrelated titles. Mark saved books and reject duplicate submissions. Test with HTTP fakes including incomplete, malformed and unavailable responses.
- [x] **4.3 Discovery decision.** Lead with catalog search and handpicked suggestions in an empty library. Restore the regular overview after the first save. Give browsing a permanent Discover page with curated collections and live genre browsing. Defer trending books and personalized recommendations.
  - [x] **4.3.1 Empty library and shelves.** Welcome new readers with catalog search by title, author or ISBN and a secondary demo link. Keep shelf navigation available. Hide zero statistics, the goal prompt and empty shelf previews until the first save. Tailor empty states to Currently Reading, Want to Read, Read and custom shelves. Preselect the originating shelf for additions. Offer catalog search after a saved search misses and keep filter recovery separate.
  - [ ] **4.3.2 Curated collections.** Prepare roughly 40–60 handpicked books with verified identifiers and metadata, grouped into themed collections with short introductions. Show a sample below the welcome search without live queries. Share accessible suggestion cards with cover fallbacks, one-click saves, shelf choice and saved indicators. Keep demo activity separate.
  - [ ] **4.3.3 Discover page.** Add Discover to the sidebar and mobile drawer for both libraries. Show collection previews and See all. Link from the welcome suggestions and empty Want to Read shelf. Keep direct catalog search available from the header.
  - [ ] **4.3.4 Genre browsing.** Browse Open Library subjects from Discover and catalog no-match states. Cache, throttle and paginate requests. Support loading, empty results, retries and incomplete metadata.
  - [ ] **4.3.5 Surprise me and verification.** Pick an unsaved curated book, show its details, offer another pick and handle exhausted collections. Verify guest and account parity, session isolation, keyboard and screen reader access, focus, reduced motion and mobile layouts throughout discovery.

## Phase 5 — Reading, notes and goals

- [ ] **5.1 Book details.** Add a linkable view with back navigation, shelf changes, editable notes, accessible 1–5 ratings, dates and external links. Validate and authorize every write.
- [ ] **5.2 Progress.** Agree on the quick-update interaction. Support pages on Currently Reading and percentages when length is unknown. Validate bounds, save timestamps and history, update from the overview and details, roll back failed optimistic edits and prompt at 100% before moving to Read. Record completion once.
- [ ] **5.3 Goals.** Persist one editable positive target per reader and year. Count completions by date. Show remaining books and pace relative to elapsed days in the year. Handle leap years, no target, exceeded targets and a gentle completion celebration. Persist display and default shelf preferences.

## Phase 6 — Insights and release

- [ ] **6.1 Year in review.** Discuss presentation and treatment of re-reads. Use dated completions for monthly totals, genres, pages and pace. Show accessible text equivalents and useful sparse or empty states. Include populated guest statistics.
- [ ] **6.2 Release checks.** Test guest and account journeys, ownership isolation, failures, keyboard and screen reader behavior, reduced motion, 200% zoom and mobile through desktop. Meet WCAG 2.1 AA, including 4.5:1 body contrast, 3:1 large text, labeled controls, announced changes, focus restoration and 44 px mobile targets. Avoid horizontal overflow.
- [ ] **6.3 Performance and deployment.** Target landing interactivity under 2 s, library under 3 s, catalog under 1.5 s including API latency and saved search under 500 ms. Check smooth scrolling through 50+ covers, appropriately sized lazy images and stable layout. Deploy with HTTPS, production secrets and working mail and queues when authorized. Record Lighthouse results in README, targeting performance above 85, accessibility and best practices above 90.

## Optional backlog

After core delivery, prioritize filtered saved search with keyboard shortcut, Goodreads CSV preview and deduplication for 500+ rows, system and manual dark mode, editable multi-genre tags, an activity timeline and confirmed bulk actions. The reference also suggests deeper statistics, accessibility preferences, tactile cover interactions, shareable reading cards and an AI companion. Choose enhancements separately.

## Verification and handoff

Run `cargo test` with a dedicated PostgreSQL test role able to create isolated databases, `cargo fmt --check`, `cargo clippy --all-targets`, `npm run types:check`, `npm run check`, `npx vp test run` and `npm run build`. For UI changes also check the affected flow in a browser. Keep verification notes below current.

Phase 1 uses a read-only 2026 snapshot. Search is local to the 45 books. Covers use Open Library URLs and may vary by edition or availability. Editing and catalog requests are pending.

Phase 1 passed two Rust HTTP tests on an isolated PostgreSQL instance and three frontend tests. Formatting, Clippy, TypeScript, lint and the production build passed. Browser checks covered 1280 px desktop and 375 and 320 px mobile layouts, including shelf filtering, sorting, cross-shelf search, missing covers, details and Escape restoring focus. The default development role lacks database creation permission, so use a separate test instance or a dedicated test role. No development role changes were made.

Phase 2.1 passed nine Rust HTTP tests and three frontend tests. Browser checks against a disposable PostgreSQL database covered a guest redirect, mismatched passwords, automatic sign-in, refresh, switching between the demo and private library, logout and Back navigation. The sign-up form accepts up to ten submissions per minute per client. The existing users and sessions tables support this phase. Personal shelves display zero counts until Phase 3 adds storage.

Phase 2.2 routes guests to `/login` and supports optional remembered sign-in. Five attempts per minute are allowed per email and client network. Reset requests at `/forgot-password` return the same message for known and unknown accounts. Requests are limited to five per minute per client and repeat emails are suppressed for 60 seconds. Single-use reset links expire after one hour. Successful resets revoke previous sessions and remembered sign-ins.

Phase 2.2 verification covered 16 Rust HTTP tests on isolated PostgreSQL and three frontend tests. Browser checks included desktop and mobile sign-in, registration, logout, remembered sign-in, requesting a reset link and the invalid-link screen. A local database queue worker logged the reset email with `RUST_LOG=info`. External delivery still depends on provider configuration. See the [local mail instructions](../README.md#testing-password-reset-locally).

Phase 2.3 passed 17 Rust HTTP tests on isolated PostgreSQL, three frontend tests, formatting, Clippy, TypeScript, lint and the production build. Browser checks covered 320, 375, 768, 1024 and 1280 px layouts, one-click demo entry, the sign-in link, registration, switching between private and demo libraries, and signing out to `/`. The landing page uses a local illustration and loads no book records. The demo remains read-only and personal libraries start empty.

Phase 3.1 stores one shared book per known Open Library work. Work and edition IDs are independently unique when available. Books without identifiers can share a title. Publication dates retain the source precision, including year-only dates. Phase 4.2 will normalize provider identifiers before saving.

`LibraryEntry::add` snapshots the selected book metadata. Each reader can save a book once, on one of their own shelves. PostgreSQL enforces ownership on inserts and moves and blocks deleting occupied shelves. The three default shelf kinds are unique per reader. Custom shelves have no default kind. Entry indexes support shelf browsing, date added (`created_at`), date finished, rating, and case-insensitive sorting by saved title or first contributor.

Phase 3.1 passed 25 Rust tests on isolated PostgreSQL, including eight [library model tests](../tests/library_entries.rs), plus three frontend tests, formatting, Clippy, TypeScript, lint and the production build. Applying the three migrations over the previous schema preserved an existing test reader. A second run found no pending migrations. The development database was unchanged. The private library UI still shows empty shelves.

Phase 3.2 creates the protected defaults during registration and fills in missing defaults for existing readers on first library access. No new migration is required. Custom names allow up to 80 characters and must be unique per reader regardless of case, including the reserved All Books label. Use New shelf or Manage shelves in the sidebar or mobile drawer. The arrows reorder custom shelves below the defaults. Book details let readers move saved entries. Confirmed deletion moves all affected entries to the reader's Want to Read shelf in the same transaction.

Phase 3.2 passed 32 Rust tests on isolated PostgreSQL, including seven [shelf feature tests](../tests/shelves.rs), and four frontend tests. Formatting, Clippy, TypeScript, lint and the production build passed. Concurrent requests from two sessions produced one success and one validation error for both duplicate creation and conflicting book moves. HTTP checks verified confirmed deletion and preservation of notes, ratings and saved metadata. Browser checks with a disposable library covered creation, rename, keyboard ordering, moves, counts, stale edits across tabs, an empty shelf, and the 320 px drawer with deletion confirmation and cancellation. The development database was unchanged.

Phase 3.3 opens the private overview at `/library`. Counts cover the whole library. One PostgreSQL query fetches up to six recent books per shelf, with Currently Reading shown first. See all and All Books (`/library?shelf=all`) open 24-book pages. The server sorts by date added, title, first author, first genre, date read or rating. Filters match any saved contributor or genre by case-insensitive substring and ratings by exact stars. Page links keep the selected filters and sort.

Run `laravel migrate` to add `reading_goals`. Phase 3.3 brings forward one editable positive target per reader and UTC year from Phase 5.3. Goal progress counts dated completions across all shelves. Per-book progress remains in Phase 5.2. Pace, celebration and preferences remain in Phase 5.3.

Phase 3.3 passed 35 Rust tests on isolated PostgreSQL, including three [overview feature tests](../tests/library_overview.rs), and five frontend tests. Formatting, Clippy, TypeScript, lint and the production build passed. The 120-entry test returned 18 previews across three populated shelves and checked stable page boundaries. Desktop and 320 px browser checks with a disposable 120-book library covered goal creation, refresh, editing and exceeding the goal, opening and moving a preview, the mobile drawer, All Books, combined filters, pagination and no-match recovery. The development database was unchanged.

Phase 3.4 makes the 45-book demo editable at `/guest`. Laravel stores shelf state, book moves and the 2026 goal target in the current session. Refreshing keeps changes. Session expiry restores the fixture after the configured inactivity period (120 minutes by default). Signed-in readers can also use the demo without changing their own libraries. Registration always starts with three empty default shelves and no goal. No migration is required for this phase.

The demo still opens on Currently Reading. Overview, custom shelf management, moves, goal editing, sorting, filters and pagination use the same controls as the private library. For this fixed sample, live search, filtering and pagination run locally. Completion dates remain independent of moves. Keep catalog additions, editable details and progress aligned with guest mode as those features arrive.

Phase 3.4 passed 39 Rust tests on isolated PostgreSQL, including four [guest library tests](../tests/guest_library.rs), and six frontend tests. Formatting, Clippy, TypeScript, lint and the production build passed. HTTP checks covered isolation, expiry, protected shelves, stale input, deletion with reassignment, registration and signed-in demo edits. Desktop and 320 px browser checks covered guest entry, creating, reordering and renaming a shelf, moving a book, refreshing, editing the goal, pagination, combined filters, clearing live search and signup messaging. The development database was unchanged.

Phase 4.1 adds Search catalog to both libraries. It opens Open Library in a dialog and keeps the current shelf and saved search in place. The demo searches saved books live. Private saved search runs on submit across the reader's own titles, contributors, ISBNs and notes before pagination.

`GET /api/catalog` accepts a title, author or ISBN in `q` and a one-based `page`. It requests 24 works at a time, shows the first publication year and median page count when available, and links valid work IDs to Open Library. The shared cache stores successful pages, including zero matches, for 15 minutes. One atomic cache key limits new searches to one per second across readers and extends the wait on provider throttling. No migration is needed. See the [catalog setup notes](../README.md#searching-for-books).

Phase 4.1 passed 45 Rust tests on isolated PostgreSQL, eight frontend tests, formatting, Clippy, TypeScript, lint and the production build. The [catalog HTTP tests](../tests/catalog.rs) cover metadata gaps, formatted ISBNs, pagination, expiry, throttling, malformed data, failed connections, gateway timeouts and retries. Private search tests verify ownership. Browser checks at 320, 375 and 1280 px covered demo and private search, live title, author and ISBN queries, loading, no matches, 24-to-48 pagination, keyboard focus and Escape. A simulated rate limit preserved page one and retry loaded page two. Stopping the test server verified offline feedback. Timeout handling was tested with fakes. The development database was unchanged.

Phase 4.2 adds one-click Want to Read and a shelf dropdown. `POST /entries` and `POST /guest/entries` resolve selections from the 15-minute catalog cache and verify the destination shelf. Saves refresh counts while the dialog stays open. Search responses compute Already Saved separately for each reader or demo session. Guest additions expire with the session. No migration is needed.

Work IDs group editions. When a work ID is missing, Bookshelf checks edition IDs and checksum-validated ISBNs, including equivalent ISBN-10 and ISBN-13 forms. A result without any usable identifier stays visible but cannot be saved. Titles alone never establish identity. Expired results require a fresh search. A duplicate submission leaves the existing shelf and metadata unchanged.

Phase 4.2 passed 49 Rust tests on isolated PostgreSQL and nine frontend tests, formatting, Clippy, TypeScript, lint and the production build. The [save tests](../tests/catalog_entries.rs) cover different editions, missing and malformed identifiers, shared book records, ownership, session isolation, invalid shelves, stale selections and duplicates. Live Open Library checks at 1280 and 320 px covered one-click saves, the shelf dropdown, updated counts, refresh, saved indicators and guest and account separation. A stale submission from another tab preserved the first shelf. Stopping the local server confirmed inline feedback for an offline save. Retrying in the same dialog after restart added exactly one book. The development database was unchanged.

Phase 4.3.1 gives empty Overview and All Books pages a welcome search and a secondary demo link. Saved-book search appears once there are books to search. The first save restores the regular overview behind the open catalog. Empty shelf actions make that shelf the primary save destination and keep the other shelves in the dropdown. A missed saved search prefills the catalog for review before submission because the query might contain private notes. No migration is needed.

Phase 4.3.1 passed 49 Rust tests on isolated PostgreSQL, 12 frontend tests including three [empty-state tests](../resources/js/empty-library.test.tsx), formatting, Clippy, TypeScript, lint and the production build. Browser checks at 1280 and 320 px covered registration, live catalog search, the first save, Currently Reading, Read and custom shelf saves, refresh, guest and private search recovery, Escape and focus when the original control disappears. The development database was unchanged.

Next, implement Phase 4.3.2. Verify the curated books and build shared suggestion cards so readers can save a first book without typing a query. Reuse those cards on Discover in 4.3.3.
