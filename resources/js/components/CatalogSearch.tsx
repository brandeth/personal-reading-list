import { useHttp } from '@inertiajs/react';
import { BookOpen, BookSearch, ExternalLink, LoaderCircle, Search, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { catalogFailure, catalogResults, type CatalogBook, type CatalogPage, type CatalogResults } from '../catalog';
import { BookCover } from './BookCover';

function CatalogResult({ book, index }: { book: CatalogBook; index: number }) {
    const author = book.authors.join(', ') || 'Unknown author';
    return (
        <li className="flex items-start gap-4 rounded-xl border border-rule bg-white p-4 shadow-card">
            <BookCover book={{ ...book, id: index, author }} />
            <div className="flex min-h-33 min-w-0 flex-col wrap-anywhere sm:min-h-37.5">
                <h3 className="font-serif text-base leading-tight font-semibold">
                    {book.workId ? (
                        <a
                            href={'https://openlibrary.org/works/' + book.workId}
                            target="_blank"
                            rel="noreferrer"
                            className="hover:text-strong hover:underline"
                        >
                            {book.title} <ExternalLink size={13} aria-hidden="true" className="inline text-strong" />
                            <span className="sr-only"> on Open Library (opens in a new tab)</span>
                        </a>
                    ) : (
                        book.title
                    )}
                </h3>
                <p className="mt-1 text-sm text-secondary">{author}</p>
                <div className="mt-auto pt-3 text-xs leading-5 text-secondary">
                    <p>{book.firstPublishYear ? 'First published ' + book.firstPublishYear : 'Year unknown'}</p>
                    <p>
                        {book.pageCount
                            ? book.pageCount + (book.pageCount === 1 ? ' page' : ' pages')
                            : 'Page count unknown'}
                    </p>
                </div>
            </div>
        </li>
    );
}

function CatalogForm({ close }: { close: () => void }) {
    const { data, setData, processing, get, cancel } = useHttp<{ q: string }, CatalogPage>({ q: '' });
    const [results, setResults] = useState<CatalogResults | null>(null);
    const [error, setError] = useState('');
    const input = useRef<HTMLInputElement>(null);
    const list = useRef<HTMLUListElement>(null);
    const retry = useRef<HTMLButtonElement>(null);
    const canSearch = !!data.q.trim() && !processing;

    useEffect(() => {
        input.current?.focus();
        return cancel;
    }, [cancel]);

    async function search(previous: CatalogResults | null) {
        if (!canSearch) return;
        setError('');
        if (!previous) setResults(null);
        const page = (previous?.page ?? 0) + 1;
        const timer = window.setTimeout(cancel, 12000);
        let status = 502;
        let retryAfter: string | undefined;
        try {
            const response = await get('/api/catalog?page=' + page, {
                onHttpException: (failure) => {
                    status = failure.status;
                    retryAfter = failure.headers['retry-after'];
                },
                onCancel: () => {
                    status = 504;
                },
                onNetworkError: () => {
                    status = 0;
                },
            });
            setResults(catalogResults(data.q, response, previous));
            if (previous) {
                requestAnimationFrame(() => {
                    const next = list.current?.children[previous.books.length];
                    next?.scrollIntoView({ block: 'center' });
                    next?.querySelector('a')?.focus({ preventScroll: true });
                });
            }
        } catch {
            setError(catalogFailure(status, retryAfter));
            requestAnimationFrame(() => retry.current?.focus());
        } finally {
            window.clearTimeout(timer);
        }
    }

    return (
        <>
            <div className="sticky top-0 z-10 border-b border-rule bg-paper p-4 sm:p-6">
                <div className="flex items-center justify-between gap-2">
                    <h2 id="catalog-title" className="font-serif text-2xl font-bold">
                        Open Library catalog
                    </h2>
                    <button
                        aria-label="Close catalog"
                        onClick={close}
                        className="grid size-11 shrink-0 place-items-center rounded-lg hover:bg-linen"
                    >
                        <X size={20} />
                    </button>
                </div>
                <form
                    role="search"
                    aria-label="Open Library"
                    className="mt-3 flex gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        void search(null);
                    }}
                >
                    <label className="flex min-h-11 min-w-0 flex-1 items-center gap-2 rounded-lg border border-edge bg-white px-3 text-muted shadow-xs focus-within:ring-2 focus-within:ring-strong">
                        <Search size={17} className="shrink-0 max-sm:hidden" aria-hidden="true" />
                        <input
                            ref={input}
                            type="search"
                            value={data.q}
                            required
                            maxLength={200}
                            readOnly={processing}
                            onChange={(event) => {
                                setData('q', event.target.value);
                                setResults(null);
                                setError('');
                            }}
                            placeholder="Title, author or ISBN"
                            aria-label="Title, author or ISBN"
                            className="min-w-0 flex-1 text-ink placeholder:text-muted focus-visible:outline-none sm:text-sm"
                        />
                    </label>
                    <button
                        disabled={!canSearch}
                        aria-label="Search catalog"
                        className="flex min-h-11 min-w-11 items-center justify-center rounded-lg bg-accent text-sm font-semibold text-white hover:bg-strong disabled:cursor-default disabled:bg-secondary sm:px-5"
                    >
                        <Search size={18} aria-hidden="true" className="sm:hidden" />
                        <span className="max-sm:hidden">Search</span>
                    </button>
                </form>
            </div>
            <div className="p-4 sm:p-6">
                <div role="status" className="text-sm text-secondary">
                    {results &&
                        (results.books.length ? (
                            <p className="mb-4 wrap-anywhere">
                                Showing {results.books.length} of {results.total.toLocaleString()} results for “
                                {results.term}”
                            </p>
                        ) : (
                            <div className="py-8 text-center">
                                <h3 className="font-serif text-xl font-semibold text-ink">No books found</h3>
                                <p className="mt-2">Check the spelling or try a different title, author or ISBN.</p>
                            </div>
                        ))}
                </div>
                {!results && !processing && !error && (
                    <div className="mx-auto flex max-w-xs flex-col items-center gap-3 py-8 text-center">
                        <BookOpen size={36} strokeWidth={1.5} className="text-strong" aria-hidden="true" />
                        <h3 className="font-serif text-xl font-semibold">Find your next read</h3>
                        <p className="text-sm leading-relaxed text-secondary">
                            Search Open Library for books beyond your saved collection.
                        </p>
                    </div>
                )}
                {!!results?.books.length && (
                    <ul key={results.term} className="book-grid" ref={list}>
                        {results.books.map((book, index) => (
                            <CatalogResult key={index} book={book} index={index} />
                        ))}
                    </ul>
                )}
                <div className="flex flex-col items-center gap-3 text-center text-sm text-secondary">
                    {processing && (
                        <p role="status" className="flex items-center gap-2 py-6">
                            <LoaderCircle size={20} className="motion-safe:animate-spin" aria-hidden="true" />
                            {results ? 'Loading more books…' : 'Searching Open Library…'}
                        </p>
                    )}
                    {error && (
                        <p role="alert" className="mt-4">
                            {error}
                        </p>
                    )}
                    {!processing && (error || results?.hasMore) && (
                        <button
                            ref={retry}
                            className="mt-4 min-h-11 rounded-lg border border-accent bg-white px-5 font-semibold text-strong hover:bg-tint"
                            onClick={() => void search(results)}
                        >
                            {error ? 'Try again' : 'Load more results'}
                        </button>
                    )}
                </div>
            </div>
        </>
    );
}

export function CatalogSearch() {
    const dialog = useRef<HTMLDialogElement>(null);
    const [open, setOpen] = useState(false);
    return (
        <>
            <button
                aria-haspopup="dialog"
                aria-label="Search Open Library catalog"
                onClick={() => {
                    setOpen(true);
                    dialog.current?.showModal();
                }}
                className="flex min-h-11 items-center gap-1.5 rounded-lg border border-accent bg-white px-2 text-sm font-semibold text-strong hover:bg-tint sm:px-3 md:min-h-9"
            >
                <BookSearch size={17} aria-hidden="true" className="max-[360px]:hidden" />
                <span className="max-lg:capitalize">
                    <span className="hidden lg:inline">Search </span>catalog
                </span>
            </button>
            <dialog
                ref={dialog}
                aria-labelledby="catalog-title"
                onClose={() => setOpen(false)}
                className="fixed inset-0 m-auto max-h-[90dvh] w-[min(52rem,94vw)] max-w-none rounded-2xl bg-paper text-ink shadow-xl"
            >
                {open && <CatalogForm close={() => dialog.current?.close()} />}
            </dialog>
        </>
    );
}
