import { Form, Head, Link, usePage } from '@inertiajs/react';
import {
    ArrowUpDown,
    Book,
    Bookmark,
    BookSearch,
    BookOpen,
    Check,
    LayoutDashboard,
    LibraryBig,
    LogOut,
    Menu,
    Search,
    Star,
    X,
} from 'lucide-react';
import { useRef, useState } from 'react';
import { BookCover } from '../components/BookCover';
import { CatalogSearch, type CatalogStart } from '../components/CatalogSearch';
import { EmptyLibrary, EmptyShelf } from '../components/EmptyLibrary';
import { LibraryOverview, type Overview } from '../components/LibraryOverview';
import { ShelfFilters, ShelfPages } from '../components/ShelfBrowsing';
import { ShelfManager } from '../components/ShelfManager';
import {
    type Book as LibraryBook,
    type Listing,
    type Shelf,
    shelfBooks,
    guestView,
    libraryRoutes,
    type LibraryRoutes,
    sortOptions,
    visibleBooks,
} from '../library';

interface Props {
    books: LibraryBook[];
    goal?: { year: number; target: number };
    readerName?: string;
    signedIn?: boolean;
    shelves: Shelf[];
    overview?: Overview | null;
    listing?: Listing | null;
    activeShelf?: number | null;
}

const icons = { currently_reading: BookOpen, want_to_read: Bookmark, read: Check };

function SearchField({ label, value, onChange }: { label: string; value: string; onChange: (value: string) => void }) {
    return (
        <label className="flex min-h-11 items-center gap-2 rounded-lg border border-edge bg-white px-2.5 text-sm text-muted shadow-xs focus-within:ring-2 focus-within:ring-strong md:min-h-9">
            <Search size={16} aria-hidden="true" />
            <input
                type="search"
                aria-label={label}
                placeholder={label + '…'}
                value={value}
                onChange={(event) => onChange(event.target.value)}
                className="min-w-0 flex-1 text-ink outline-none placeholder:text-muted focus-visible:outline-none"
            />
        </label>
    );
}

function Sidebar({
    books,
    goal,
    shelves,
    activeShelf,
    overview,
    searching,
    routes,
    close,
}: Props & { searching: boolean; routes: LibraryRoutes; close?: () => void }) {
    const [filter, setFilter] = useState('');
    const matches = (name: string) => name.toLowerCase().includes(filter.trim().toLowerCase());
    const rows = [
        { id: null, name: 'All Books', count: shelves.reduce((total, s) => total + s.count, 0), icon: Book },
        ...shelves.map((s) => ({ ...s, icon: s.kind ? icons[s.kind] : s.name === 'Favorites' ? Star : LibraryBig })),
    ].filter((s) => matches(s.name));

    const row =
        'flex min-h-11 w-full items-center gap-2.5 border-l-[3px] border-transparent px-5 text-left text-sm hover:bg-track focus-visible:-outline-offset-3 aria-[current=page]:border-accent aria-[current=page]:bg-tint aria-[current=page]:font-semibold aria-[current=page]:text-strong md:min-h-9';

    return (
        <div className="flex min-h-full flex-col bg-linen text-secondary">
            <div className="flex h-20 items-center gap-2.5 px-5">
                <Link href="/" className="flex min-h-11 items-center gap-2.5 font-serif text-xl font-bold text-ink">
                    <img src="/bookshelf.svg" alt="" width="32" height="32" />
                    Bookshelf
                </Link>
                {close && (
                    <button
                        className="ml-auto grid size-11 place-items-center"
                        aria-label="Close shelves"
                        onClick={close}
                    >
                        <X size={20} />
                    </button>
                )}
            </div>
            <div className="px-4">
                <SearchField label="Search shelves" value={filter} onChange={setFilter} />
            </div>
            <nav aria-label="Library shelves" className="my-5 flex flex-col">
                <p className="mb-1.5 px-5 text-[11px] font-bold tracking-wide text-muted uppercase">Library</p>
                <Link
                    href={routes.overview}
                    className={row}
                    aria-current={!searching && overview ? 'page' : undefined}
                    onClick={() => {
                        setFilter('');
                        close?.();
                    }}
                >
                    <LayoutDashboard size={18} aria-hidden="true" /> Overview
                </Link>
                {rows.map(({ id, name, icon: Icon, count }) => (
                    <Link
                        key={id ?? 'all'}
                        href={routes.shelf(id)}
                        aria-current={!searching && !overview && activeShelf === id ? 'page' : undefined}
                        onClick={() => {
                            setFilter('');
                            close?.();
                        }}
                        className={row}
                    >
                        <Icon size={18} className="shrink-0" aria-hidden="true" />
                        <span className="wrap-anywhere">{name}</span>
                        <span className="ml-auto text-xs">{count}</span>
                    </Link>
                ))}
                {!rows.length && (
                    <p role="status" className="px-5 text-sm">
                        No matching shelves. Try a shorter name.
                    </p>
                )}
                <ShelfManager shelves={shelves} routes={routes} />
            </nav>
            {goal && <ReadingGoal goal={goal} books={books} />}
        </div>
    );
}

function ReadingGoal({ books, goal }: { books: LibraryBook[]; goal: NonNullable<Props['goal']> }) {
    const finished = books.filter((book) => book.finished?.startsWith(goal.year + '-')).length;
    const percent = Math.min(100, Math.round((finished / goal.target) * 100));
    return (
        <section aria-label="Reading goal" className="mt-auto border-t border-rule px-5 pt-4 pb-9">
            <h2 className="text-[11px] font-bold tracking-wide text-muted uppercase">Reading goal</h2>
            <div className="my-1.5 flex items-baseline justify-between text-sm">
                <span>
                    <strong className="text-lg text-ink">{finished}</strong> / {goal.target} books
                </span>
                <span className="text-xs">{goal.year}</span>
            </div>
            <progress
                className="reading-bar"
                aria-label={goal.year + ' reading goal'}
                value={Math.min(finished, goal.target)}
                max={goal.target}
            />
            <p className="mt-1.5 text-xs">
                {percent}% complete ·{' '}
                {finished >= goal.target ? 'Goal reached' : goal.target - finished + ' books to go'}
            </p>
        </section>
    );
}

function Progress({ value, title }: { value: number; title: string }) {
    return (
        <div className="mt-auto pt-2">
            <div className="mb-1 flex justify-between text-xs text-secondary">
                Progress <strong className="text-strong">{value}%</strong>
            </div>
            <progress aria-label={'Reading progress for ' + title} className="reading-bar" value={value} max={100} />
        </div>
    );
}

function BookCard({ book, open }: { book: LibraryBook; open: () => void }) {
    return (
        <li className="group relative flex items-start gap-4 rounded-xl border border-rule bg-white p-4 shadow-card hover:border-accent">
            <BookCover book={book} />
            <div className="flex min-h-33 min-w-0 flex-1 flex-col sm:min-h-37.5">
                <h2 className="font-serif text-base leading-tight font-semibold">
                    <button
                        className="line-clamp-2 text-left after:absolute after:inset-0 after:rounded-xl focus-visible:outline-none focus-visible:after:ring-2 focus-visible:after:ring-strong"
                        onClick={open}
                        aria-haspopup="dialog"
                    >
                        {book.title}
                    </button>
                </h2>
                <p className="mt-1 line-clamp-2 text-[13px] text-secondary">{book.author}</p>
                {!!book.genres.length && (
                    <span className="mt-2 truncate rounded bg-linen px-2.5 py-0.5 text-[11px] text-secondary">
                        {book.genres[1] ?? book.genres[0]}
                    </span>
                )}
                {book.progress !== null ? (
                    <Progress value={book.progress} title={book.title} />
                ) : (
                    <div className="mt-auto flex flex-wrap justify-between gap-1 pt-2 text-xs wrap-anywhere text-secondary">
                        {book.shelf}
                        {book.rating && (
                            <span className="flex items-center gap-1" aria-label={book.rating + ' out of 5 stars'}>
                                <Star size={14} className="fill-[#d4a03e] text-strong" />
                                {book.rating}/5
                            </span>
                        )}
                    </div>
                )}
            </div>
        </li>
    );
}

function BookDetails({
    book,
    shelves,
    routes,
    onMoveResult,
}: {
    book: LibraryBook;
    shelves: Shelf[];
    routes: LibraryRoutes;
    onMoveResult: (message: string) => void;
}) {
    const isbn = book.isbn13 ?? book.isbn10;
    const fields = [
        ['Publisher', book.publisher],
        ['Published', book.publishedDate],
        ['Pages', book.pageCount],
        ['ISBN', isbn],
        ['Added', book.added],
        ['Finished', book.finished],
        ['Rating', book.rating && book.rating + ' / 5'],
    ] as const;

    return (
        <>
            <div className="flex flex-col items-center gap-6 wrap-anywhere sm:flex-row">
                <BookCover book={book} large />
                <div className="w-full min-w-0">
                    <p className="text-sm font-semibold text-strong">{book.shelf}</p>
                    <h2 id="book-title" className="my-2 font-serif text-2xl font-bold text-balance">
                        {book.title}
                    </h2>
                    <p>{book.author}</p>
                    <p className="my-3 text-sm text-secondary">{book.genres.join(' · ')}</p>
                    {book.progress !== null && <Progress value={book.progress} title={book.title} />}
                </div>
            </div>
            <Form
                action={routes.prefix + '/entries/' + book.id + '/shelf'}
                method="patch"
                options={{ preserveScroll: true }}
                onSuccess={() => onMoveResult(book.title + ' moved.')}
                onError={(errors) => onMoveResult(errors.shelf_id || 'Could not move this book. Please try again.')}
                className="mt-5"
            >
                {({ processing }) => (
                    <>
                        <input type="hidden" name="from_shelf_id" value={book.shelfId} />
                        <label htmlFor="destination" className="text-sm font-medium">
                            Move to shelf
                        </label>
                        <div className="mt-1 flex flex-wrap gap-2 text-sm">
                            <select
                                id="destination"
                                name="shelf_id"
                                required
                                defaultValue=""
                                className="min-h-11 min-w-0 flex-1 basis-40 rounded-lg border border-edge bg-white px-2"
                            >
                                <option value="" disabled>
                                    Choose a shelf
                                </option>
                                {shelves
                                    .filter((s) => s.id !== book.shelfId)
                                    .map((s) => (
                                        <option key={s.id} value={s.id}>
                                            {s.name}
                                        </option>
                                    ))}
                            </select>
                            <button
                                disabled={processing}
                                className="min-h-11 rounded-lg bg-accent px-4 font-semibold text-white hover:bg-strong"
                            >
                                Move book
                            </button>
                        </div>
                    </>
                )}
            </Form>
            {book.description && <p className="mt-6 font-serif leading-relaxed">{book.description}</p>}
            <dl className="my-5 divide-y divide-rule text-sm">
                {fields.map(
                    ([label, value]) =>
                        value != null && (
                            <div key={label} className="flex justify-between gap-4 py-2">
                                <dt className="text-secondary">{label}</dt>
                                <dd className="text-right">{value}</dd>
                            </div>
                        ),
                )}
            </dl>
            {book.note && (
                <section className="mb-4 rounded-lg bg-linen p-4">
                    <h3 className="mb-1 text-sm font-semibold">Reading notes</h3>
                    <p className="font-serif">{book.note}</p>
                </section>
            )}
            {isbn && (
                <a
                    className="text-sm font-semibold text-strong underline"
                    href={'https://openlibrary.org/isbn/' + isbn}
                >
                    View on Open Library
                </a>
            )}
        </>
    );
}

export default function Library(props: Props) {
    const { books, goal, readerName, signedIn, shelves } = props;
    const { url } = usePage();
    const routes = libraryRoutes(!!goal);
    const view = goal ? guestView(books, shelves, url, goal) : props;
    const { activeShelf } = view;
    const selectedShelf = shelves.find((s) => s.id === activeShelf);
    const shelf = selectedShelf?.name ?? 'All Books';
    const [catalog, setCatalog] = useState<CatalogStart | null>(null);
    const [notice, setNotice] = useState('');
    const [query, setQuery] = useState('');
    const [sort, setSort] = useState<keyof typeof sortOptions>('Recent');
    const [selected, setSelected] = useState<LibraryBook | null>(null);
    const drawer = useRef<HTMLDialogElement>(null);
    const details = useRef<HTMLDialogElement>(null);
    const searching = !!goal && !!query.trim();
    const overview = searching ? null : view.overview;
    const listing: Listing | null | undefined = searching ? null : view.listing;
    const results = searching ? visibleBooks(books, shelf, query, sort) : shelfBooks(view.books, shelves);
    const hasBooks = shelves.some((s) => s.count > 0);
    const count = listing?.total ?? results.length;
    const filtered = listing && (listing.genre || listing.author || listing.rating);
    const savedSearch = searching ? query.trim() : listing?.search;
    const heading = overview ? 'Overview' : savedSearch ? 'Saved search results' : shelf;
    function openBook(book: LibraryBook) {
        setSelected(book);
        setNotice('');
        details.current?.showModal();
    }

    const welcome = <EmptyLibrary search={(term) => setCatalog({ query: term, autoSearch: true })} />;
    const sidebar = {
        books,
        goal,
        shelves,
        activeShelf,
        overview,
        searching: searching || !!listing?.search,
        routes,
    };

    return (
        <div className="min-h-dvh bg-paper text-ink md:pl-60">
            <Head title={heading + (readerName ? ' — My library' : '') + ' — Bookshelf'} />
            <a
                className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-20 focus:bg-white focus:p-3"
                href="#library"
            >
                Skip to books
            </a>
            <aside className="fixed inset-y-0 left-0 hidden w-60 overflow-y-auto border-r border-rule md:block">
                <Sidebar {...sidebar} />
            </aside>
            <dialog ref={drawer} aria-label="Shelves" className="m-0 h-dvh max-h-none w-72 max-w-full text-ink">
                <Sidebar {...sidebar} close={() => drawer.current?.close()} />
            </dialog>
            <header className="sticky top-0 z-10 flex flex-wrap items-center justify-end gap-2 border-b border-rule bg-paper p-3 md:gap-4 md:px-8 md:py-4">
                <button
                    className="mr-auto grid size-11 shrink-0 place-items-center md:hidden"
                    aria-label="Open shelves"
                    aria-haspopup="dialog"
                    onClick={() => drawer.current?.showModal()}
                >
                    <Menu size={22} />
                </button>
                {(hasBooks || savedSearch) && (
                    <div className="min-w-0 flex-1 max-sm:order-last max-sm:basis-full">
                        {readerName ? (
                            <Form
                                action="/library"
                                method="get"
                                options={{ preserveState: false }}
                                className="flex items-center rounded-lg border border-edge bg-white pl-3 text-sm shadow-xs focus-within:ring-2 focus-within:ring-strong md:max-w-80"
                            >
                                <input type="hidden" name="shelf" value="all" />
                                <input
                                    type="search"
                                    name="search"
                                    maxLength={200}
                                    aria-label="Search saved books"
                                    placeholder="Search saved books…"
                                    defaultValue={listing?.search ?? ''}
                                    className="min-w-0 flex-1 placeholder:text-muted focus-visible:outline-none"
                                />
                                <button
                                    aria-label="Search saved books"
                                    className="grid size-11 place-items-center text-strong md:size-9"
                                >
                                    <Search size={16} aria-hidden="true" />
                                </button>
                            </Form>
                        ) : (
                            <div className="md:max-w-80">
                                <SearchField
                                    label="Search saved books"
                                    value={query}
                                    onChange={(value) => {
                                        setQuery(value);
                                        window.scrollTo(0, 0);
                                    }}
                                />
                            </div>
                        )}
                    </div>
                )}
                <button
                    aria-haspopup="dialog"
                    aria-label="Search Open Library catalog"
                    onClick={() => setCatalog({})}
                    className="flex min-h-11 items-center gap-1.5 rounded-lg border border-accent bg-white px-2 text-sm font-semibold text-strong hover:bg-tint sm:px-3 md:min-h-9"
                >
                    <BookSearch size={17} aria-hidden="true" className="max-[360px]:hidden" />
                    <span className="max-lg:capitalize">
                        <span className="hidden lg:inline">Search </span>catalog
                    </span>
                </button>
                {readerName ? (
                    <>
                        <p className="hidden max-w-40 truncate text-sm font-medium lg:block">{readerName}</p>
                        <Form action="/logout" method="post" options={{ preserveState: false }}>
                            {({ processing }) => (
                                <button
                                    disabled={processing}
                                    className="flex min-h-11 items-center gap-2 rounded-lg border border-edge bg-white px-3 text-sm font-medium hover:bg-linen md:min-h-9"
                                >
                                    <LogOut size={16} aria-hidden="true" /> Sign out
                                </button>
                            )}
                        </Form>
                    </>
                ) : (
                    <>
                        {!signedIn && (
                            <Link
                                href="/login"
                                className="flex min-h-11 items-center px-2 text-sm font-semibold text-strong hover:underline md:min-h-9"
                            >
                                Sign in
                            </Link>
                        )}
                        <Link
                            href={signedIn ? '/library' : '/register'}
                            className="flex min-h-11 shrink-0 items-center rounded-lg bg-accent px-3 text-sm font-semibold text-white hover:bg-strong md:min-h-9"
                        >
                            {signedIn ? 'My library' : 'Sign up'}
                        </Link>
                    </>
                )}
            </header>
            <main id="library" tabIndex={-1} className="mx-auto max-w-[76rem] p-4 focus:outline-none md:p-8">
                {goal && (
                    <p className="mb-4 rounded-lg bg-tint px-4 py-3 text-sm text-secondary">
                        <strong className="text-strong">Demo library</strong> · Changes last for this session only.{' '}
                        {signedIn ? 'Your private library stays separate.' : 'New accounts start empty.'}
                    </p>
                )}
                <p role="status" className="mb-4 text-sm wrap-anywhere text-strong empty:mb-0">
                    {notice}
                </p>
                {overview && !hasBooks ? (
                    <>
                        <h1 className="font-serif text-[28px] font-bold">My library</h1>
                        {welcome}
                    </>
                ) : overview ? (
                    <LibraryOverview
                        routes={routes}
                        overview={overview}
                        shelves={shelves}
                        books={results}
                        open={openBook}
                        add={(shelfId) => setCatalog({ shelfId })}
                    />
                ) : (
                    <>
                        <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
                            <div className="flex flex-wrap items-baseline gap-2.5" aria-live="polite">
                                <h1 className="font-serif text-2xl leading-tight font-bold wrap-anywhere sm:text-[28px]">
                                    {heading}
                                </h1>
                                <span className="text-sm text-muted">
                                    {count} {count === 1 ? 'book' : 'books'}
                                    {listing?.search && <span className="wrap-anywhere"> for “{listing.search}”</span>}
                                    {listing && listing.pages > 1 && (
                                        <span className="sr-only">
                                            , page {listing.page} of {listing.pages}
                                        </span>
                                    )}
                                </span>
                            </div>
                            {listing?.search && (
                                <Link
                                    href={routes.shelf()}
                                    className="inline-flex min-h-11 items-center text-sm font-semibold text-strong underline"
                                >
                                    Clear search
                                </Link>
                            )}
                            {searching && (
                                <label className="relative flex min-h-11 items-center gap-1.5 rounded-lg border border-edge bg-white px-3 text-[13px] text-secondary shadow-xs focus-within:ring-2 focus-within:ring-strong md:min-h-8">
                                    <ArrowUpDown size={15} aria-hidden="true" /> Sort by: {sort}
                                    <select
                                        aria-label="Sort books by"
                                        value={sort}
                                        onChange={(event) => setSort(event.target.value as keyof typeof sortOptions)}
                                        className="absolute inset-0 size-full opacity-0"
                                    >
                                        {Object.keys(sortOptions).map((option) => (
                                            <option key={option}>{option}</option>
                                        ))}
                                    </select>
                                </label>
                            )}
                        </div>
                        {listing && (count > 0 || filtered) ? (
                            <ShelfFilters routes={routes} listing={listing} shelf={activeShelf} />
                        ) : null}
                        {results.length > 0 ? (
                            <ul className="book-grid">
                                {results.map((book) => (
                                    <BookCard key={book.id} book={book} open={() => openBook(book)} />
                                ))}
                            </ul>
                        ) : filtered ? (
                            <div className="py-12 text-center" role="status">
                                <h2 className="font-serif text-xl font-semibold">No books match these filters</h2>
                                <Link
                                    href={routes.shelf(activeShelf)}
                                    className="mt-3 inline-flex min-h-11 items-center font-semibold text-strong underline"
                                >
                                    Clear filters
                                </Link>
                            </div>
                        ) : savedSearch ? (
                            <div className="flex flex-col items-center py-12 text-center">
                                <h2 role="status" className="font-serif text-xl font-semibold">
                                    No saved books found
                                </h2>
                                <p className="mt-2 text-secondary">
                                    Try another search or look for this book in Open Library.
                                </p>
                                <button
                                    className="mt-4 flex min-h-11 items-center gap-2 rounded-lg bg-accent px-4 text-sm font-semibold text-white hover:bg-strong"
                                    aria-haspopup="dialog"
                                    onClick={() => setCatalog({ query: savedSearch.slice(0, 200) })}
                                >
                                    <BookSearch size={17} aria-hidden="true" /> Search the catalog
                                </button>
                                {searching && (
                                    <button
                                        className="mt-3 min-h-11 font-semibold text-strong underline"
                                        onClick={() => setQuery('')}
                                    >
                                        Clear search
                                    </button>
                                )}
                            </div>
                        ) : selectedShelf ? (
                            <EmptyShelf
                                shelf={selectedShelf}
                                allBooks={hasBooks ? routes.shelf() : undefined}
                                add={() => setCatalog({ shelfId: selectedShelf.id })}
                            />
                        ) : (
                            welcome
                        )}
                        {listing && <ShelfPages routes={routes} shelf={activeShelf} listing={listing} />}
                    </>
                )}
            </main>
            {catalog && (
                <CatalogSearch shelves={shelves} routes={routes} start={catalog} onClose={() => setCatalog(null)} />
            )}
            <dialog
                ref={details}
                aria-labelledby="book-title"
                className="fixed inset-0 m-auto max-h-[90dvh] w-[min(40rem,94vw)] rounded-2xl bg-paper p-6 pt-12 text-ink shadow-xl sm:p-9"
                onClose={() => setSelected(null)}
            >
                <button
                    aria-label="Close book details"
                    onClick={() => details.current?.close()}
                    className="absolute top-1 right-1 grid size-11 place-items-center"
                >
                    <X size={20} />
                </button>
                {selected && (
                    <BookDetails
                        book={selected}
                        routes={routes}
                        shelves={shelves}
                        onMoveResult={(message) => {
                            details.current?.close();
                            setNotice(message);
                            document.getElementById('library')?.focus();
                            window.scrollTo(0, 0);
                        }}
                    />
                )}
            </dialog>
        </div>
    );
}
