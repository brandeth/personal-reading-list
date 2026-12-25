import { Head } from '@inertiajs/react';
import { ArrowUpDown, Book, Bookmark, BookOpen, Check, Menu, Search, Star, X } from 'lucide-react';
import { useRef, useState } from 'react';
import { BookCover } from '../components/BookCover';
import { type Book as LibraryBook, sortOptions, visibleBooks } from '../library';

interface Props {
    books: LibraryBook[];
    goal: { year: number; target: number };
}

const shelves = [
    { name: 'All Books', icon: Book },
    { name: 'Currently Reading', icon: BookOpen },
    { name: 'Want to Read', icon: Bookmark },
    { name: 'Read', icon: Check },
    { name: 'Favorites', icon: Star },
];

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
    active,
    select,
    close,
}: Props & { active: string; select: (shelf: string) => void; close?: () => void }) {
    const [filter, setFilter] = useState('');
    const matches = shelves.filter((shelf) => shelf.name.toLowerCase().includes(filter.trim().toLowerCase()));
    const finished = books.filter((book) => book.finished?.startsWith(goal.year + '-')).length;
    const percent = Math.round((finished / goal.target) * 100);

    return (
        <div className="flex min-h-full flex-col bg-linen text-secondary">
            <div className="flex h-20 items-center gap-2.5 px-5">
                <img src="/bookshelf.svg" alt="" width="32" height="32" />
                <span className="font-serif text-xl font-bold text-ink">Bookshelf</span>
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
            <nav aria-label="Library shelves" className="my-5">
                <p className="mb-1.5 px-5 text-[11px] font-bold tracking-wide text-muted uppercase">Library</p>
                {matches.map(({ name, icon: Icon }) => (
                    <button
                        key={name}
                        aria-current={active === name ? 'page' : undefined}
                        onClick={() => {
                            select(name);
                            setFilter('');
                        }}
                        className="flex min-h-11 w-full items-center gap-2.5 border-l-[3px] border-transparent pr-5 pl-5 text-sm hover:bg-track focus-visible:-outline-offset-3 aria-[current=page]:border-accent aria-[current=page]:bg-tint aria-[current=page]:font-semibold aria-[current=page]:text-strong md:min-h-9"
                    >
                        <Icon size={18} aria-hidden="true" />
                        {name}
                        <span className="ml-auto text-xs">
                            {name === 'All Books' ? books.length : books.filter((book) => book.shelf === name).length}
                        </span>
                    </button>
                ))}
                {!matches.length && (
                    <p role="status" className="px-5 text-sm">
                        No matching shelves. Try a shorter name.
                    </p>
                )}
            </nav>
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
                    value={finished}
                    max={goal.target}
                />
                <p className="mt-1.5 text-xs">
                    {percent}% complete · {goal.target - finished} books to go
                </p>
            </section>
        </div>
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
                <span className="mt-2 truncate rounded bg-linen px-2.5 py-0.5 text-[11px] text-secondary">
                    {book.genres[1] ?? book.genres[0]}
                </span>
                {book.progress !== null ? (
                    <Progress value={book.progress} title={book.title} />
                ) : (
                    <div className="mt-auto flex flex-wrap justify-between gap-1 pt-2 text-xs text-secondary">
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

function BookDetails({ book }: { book: LibraryBook }) {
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
            <div className="flex flex-col items-center gap-6 sm:flex-row">
                <BookCover book={book} large />
                <div className="w-full">
                    <p className="text-sm font-semibold text-strong">{book.shelf}</p>
                    <h2 id="book-title" className="my-2 font-serif text-2xl font-bold text-balance">
                        {book.title}
                    </h2>
                    <p>{book.author}</p>
                    <p className="my-3 text-sm text-secondary">{book.genres.join(' · ')}</p>
                    {book.progress !== null && <Progress value={book.progress} title={book.title} />}
                </div>
            </div>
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

export default function Library({ books, goal }: Props) {
    const [shelf, setShelf] = useState('Currently Reading');
    const [query, setQuery] = useState('');
    const [sort, setSort] = useState<keyof typeof sortOptions>('Recent');
    const [selected, setSelected] = useState<LibraryBook | null>(null);
    const drawer = useRef<HTMLDialogElement>(null);
    const details = useRef<HTMLDialogElement>(null);
    const results = visibleBooks(books, shelf, query, sort);
    const heading = query.trim() ? 'Search results' : shelf;
    const sidebar = {
        books,
        goal,
        active: query.trim() ? '' : shelf,
        select: (name: string) => {
            setQuery('');
            setShelf(name);
            drawer.current?.close();
            window.scrollTo(0, 0);
        },
    };

    return (
        <div className="min-h-dvh bg-paper text-ink md:pl-60">
            <Head title={heading + ' — Bookshelf'} />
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
            <header className="sticky top-0 z-10 flex items-center justify-end gap-3 border-b border-rule bg-paper p-3 md:gap-4 md:px-8 md:py-4">
                <button
                    className="grid size-11 shrink-0 place-items-center md:hidden"
                    aria-label="Open shelves"
                    aria-haspopup="dialog"
                    onClick={() => drawer.current?.showModal()}
                >
                    <Menu size={22} />
                </button>
                <div className="min-w-0 flex-1 md:max-w-70">
                    <SearchField
                        label="Search books"
                        value={query}
                        onChange={(value) => {
                            setQuery(value);
                            window.scrollTo(0, 0);
                        }}
                    />
                </div>
                <span
                    className="grid size-9 shrink-0 place-items-center rounded-full bg-accent text-[13px] font-bold text-white"
                    title="Guest library"
                >
                    <span aria-hidden="true">MS</span>
                    <span className="sr-only">Guest library</span>
                </span>
            </header>
            <main id="library" tabIndex={-1} className="mx-auto max-w-[76rem] p-4 focus:outline-none md:p-8">
                <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
                    <div className="flex flex-wrap items-baseline gap-2.5" aria-live="polite">
                        <h1 className="font-serif text-2xl leading-tight font-bold sm:text-[28px]">{heading}</h1>
                        <span className="text-sm text-muted">
                            {results.length} {results.length === 1 ? 'book' : 'books'}
                        </span>
                    </div>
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
                </div>
                <ul className="book-grid">
                    {results.map((book) => (
                        <BookCard
                            key={book.id}
                            book={book}
                            open={() => {
                                setSelected(book);
                                details.current?.showModal();
                            }}
                        />
                    ))}
                </ul>
                {!results.length && (
                    <div className="py-12 text-center">
                        <h2 className="font-serif text-xl font-semibold">No books found</h2>
                        <p className="mt-2 text-secondary">Check the spelling or try an author’s name.</p>
                        <button
                            className="mt-3 min-h-11 font-semibold text-strong underline"
                            onClick={() => setQuery('')}
                        >
                            Clear search
                        </button>
                    </div>
                )}
            </main>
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
                {selected && <BookDetails book={selected} />}
            </dialog>
        </div>
    );
}
