import { router, useHttp } from '@inertiajs/react';
import { BookOpen, Check, ChevronDown, ExternalLink, LoaderCircle, Plus, Search, X } from 'lucide-react';
import { type Ref, useEffect, useRef, useState } from 'react';
import {
    catalogFailure,
    catalogResults,
    markSaved,
    type CatalogBook,
    type CatalogPage,
    type CatalogResults,
} from '../catalog';
import type { LibraryRoutes, Shelf } from '../library';
import { BookCover } from './BookCover';

export interface CatalogStart {
    shelfId?: number;
    query?: string;
    autoSearch?: boolean;
}

interface CatalogProps {
    start: CatalogStart;
    onClose: () => void;
    shelves: Shelf[];
    routes: LibraryRoutes;
}

interface ResultProps {
    book: CatalogBook;
    index: number;
    destination?: Shelf;
    shelves: Shelf[];
    busy: boolean;
    saving: boolean;
    error?: string;
    save: (shelf: number) => void;
}

function CatalogResult({ book, index, shelves, destination, busy, saving, error, save }: ResultProps) {
    const author = book.authors.join(', ') || 'Unknown author';
    return (
        <li className="flex flex-col gap-4 rounded-xl border border-rule bg-white p-4 shadow-card">
            <div className="flex flex-1 items-start gap-4">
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
                                {book.title}{' '}
                                <ExternalLink size={13} aria-hidden="true" className="inline text-strong" />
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
            </div>
            {book.saved ? (
                <p
                    role="status"
                    tabIndex={-1}
                    className="flex min-h-11 items-center justify-center gap-2 rounded-lg bg-linen text-sm font-semibold text-secondary"
                >
                    <Check size={17} aria-hidden="true" /> Already Saved
                    <span className="sr-only"> — {book.title}</span>
                </p>
            ) : !book.resultId ? (
                <p className="text-sm text-secondary">
                    No book identifier available. Try another result to save this title.
                </p>
            ) : (
                <div className="flex rounded-lg bg-accent text-sm font-semibold text-white">
                    <button
                        className="flex min-h-11 min-w-0 flex-1 items-center justify-center gap-2 rounded-l-lg px-2 py-2 wrap-anywhere hover:bg-strong disabled:cursor-default"
                        disabled={busy || !destination}
                        aria-label={'Add ' + book.title + ' to ' + destination?.name}
                        onClick={() => destination && save(destination.id)}
                    >
                        {saving ? (
                            <LoaderCircle size={17} className="motion-safe:animate-spin" aria-hidden="true" />
                        ) : (
                            <Plus size={17} aria-hidden="true" />
                        )}
                        {saving ? 'Saving…' : destination?.name}
                    </button>
                    <label className="relative grid min-h-11 w-11 shrink-0 place-items-center rounded-r-lg border-l border-white/40 hover:bg-strong focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-strong">
                        <ChevronDown size={18} aria-hidden="true" />
                        <select
                            aria-label={'Add ' + book.title + ' to another shelf'}
                            className="absolute inset-0 size-full text-ink opacity-0 disabled:cursor-default"
                            disabled={busy}
                            value=""
                            onChange={(event) => save(Number(event.target.value))}
                        >
                            <option value="" disabled>
                                Add to shelf
                            </option>
                            {shelves
                                .filter((s) => s.id !== destination?.id)
                                .map((s) => (
                                    <option key={s.id} value={s.id}>
                                        {s.name}
                                    </option>
                                ))}
                        </select>
                    </label>
                </div>
            )}
            {error && (
                <p role="alert" className="text-sm text-strong">
                    {error}
                </p>
            )}
        </li>
    );
}

interface FieldProps {
    ref?: Ref<HTMLInputElement>;
    value: string;
    busy?: boolean;
    change: (value: string) => void;
    submit: () => void;
}

export function CatalogField({ ref, value, busy, change, submit }: FieldProps) {
    const canSearch = !!value.trim() && !busy;
    return (
        <form
            role="search"
            aria-label="Open Library"
            className="mt-3 flex gap-2"
            onSubmit={(event) => {
                event.preventDefault();
                if (canSearch) submit();
            }}
        >
            <label className="flex min-h-11 min-w-0 flex-1 items-center gap-2 rounded-lg border border-edge bg-white px-3 text-muted shadow-xs focus-within:ring-2 focus-within:ring-strong">
                <Search size={17} className="shrink-0 max-sm:hidden" aria-hidden="true" />
                <input
                    ref={ref}
                    type="search"
                    value={value}
                    required
                    maxLength={200}
                    readOnly={busy}
                    onChange={(event) => change(event.target.value)}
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
    );
}

export function CatalogSearch({ start, shelves, routes, onClose }: CatalogProps) {
    const dialog = useRef<HTMLDialogElement>(null);
    const opener = useRef<Element | null>(null);
    const destination = shelves.find((s) => s.id === start.shelfId) ?? shelves.find((s) => s.kind === 'want_to_read');
    const { data, setData, processing, get, cancel } = useHttp<{ q: string }, CatalogPage>({ q: start.query ?? '' });
    const [results, setResults] = useState<CatalogResults | null>(null);
    const [error, setError] = useState('');
    const [saving, setSaving] = useState<CatalogBook | null>(null);
    const [failure, setFailure] = useState<{ book: CatalogBook; message: string } | null>(null);
    const input = useRef<HTMLInputElement>(null);
    const list = useRef<HTMLUListElement>(null);
    const savedIndex = useRef<number | null>(null);
    const retry = useRef<HTMLButtonElement>(null);
    const busy = processing || !!saving;
    const canSearch = !!data.q.trim() && !busy;

    useEffect(() => {
        opener.current = document.activeElement;
        dialog.current?.showModal();
        input.current?.focus();
        if (start.autoSearch) input.current?.form?.requestSubmit();
        return cancel;
    }, [cancel, start.autoSearch]);

    useEffect(() => {
        if (savedIndex.current === null) return;
        list.current?.children[savedIndex.current]
            ?.querySelector<HTMLElement>('[role="status"]')
            ?.focus({ preventScroll: true });
        savedIndex.current = null;
    }, [results]);

    function save(book: CatalogBook, shelf: number) {
        if (busy || !results || book.saved || !book.resultId) return;
        setSaving(book);
        setFailure(null);
        const saved = () => {
            savedIndex.current = results.books.indexOf(book);
            setResults(markSaved(results, book));
        };
        const failed = (message = 'Could not save this book. Please try again.') => {
            setFailure({ book, message });
            return false;
        };
        router.post(
            routes.prefix + '/entries',
            {
                page_key: book.pageKey,
                result_id: book.resultId,
                shelf_id: shelf,
            },
            {
                preserveScroll: true,
                preserveState: true,
                onSuccess: saved,
                onError: (errors) => {
                    if (errors.duplicate) saved();
                    else failed(errors.result_id || errors.shelf_id);
                },
                onHttpException: () => failed(),
                onNetworkError: () => failed('Check your connection and try saving again.'),
                onFinish: () => setSaving(null),
            },
        );
    }

    async function search(previous: CatalogResults | null) {
        if (!canSearch) return;
        setError('');
        if (!previous) setResults(null);
        const page = (previous?.page ?? 0) + 1;
        const timer = window.setTimeout(cancel, 12000);
        let status = 502;
        let retryAfter: string | undefined;
        try {
            const response = await get('/api/catalog?page=' + page + (routes.prefix ? '&guest=true' : ''), {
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
        <dialog
            ref={dialog}
            aria-labelledby="catalog-title"
            onKeyDown={(event) => {
                if (event.key === 'Escape' && event.target === input.current && !event.nativeEvent.isComposing) {
                    event.preventDefault();
                    event.currentTarget.close();
                }
            }}
            onClose={() => {
                onClose();
                if (!opener.current?.isConnected || document.activeElement === document.body) {
                    document.getElementById('library')?.focus();
                }
            }}
            className="fixed inset-0 m-auto max-h-[90dvh] w-[min(52rem,94vw)] max-w-none rounded-2xl bg-paper text-ink shadow-xl"
        >
            <div className="sticky top-0 z-10 border-b border-rule bg-paper p-4 sm:p-6">
                <div className="flex items-center justify-between gap-2">
                    <h2 id="catalog-title" className="font-serif text-2xl font-bold">
                        Open Library catalog
                    </h2>
                    <button
                        aria-label="Close catalog"
                        onClick={() => dialog.current?.close()}
                        className="grid size-11 shrink-0 place-items-center rounded-lg hover:bg-linen"
                    >
                        <X size={20} />
                    </button>
                </div>
                <CatalogField
                    ref={input}
                    value={data.q}
                    busy={busy}
                    change={(value) => {
                        setData('q', value);
                        setResults(null);
                        setError('');
                    }}
                    submit={() => void search(null)}
                />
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
                            <CatalogResult
                                key={index}
                                book={book}
                                index={index}
                                shelves={shelves}
                                destination={destination}
                                busy={busy}
                                saving={saving === book}
                                save={(shelf) => save(book, shelf)}
                                error={failure?.book === book ? failure.message : undefined}
                            />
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
                            disabled={busy}
                            className="mt-4 min-h-11 rounded-lg border border-accent bg-white px-5 font-semibold text-strong hover:bg-tint"
                            onClick={() => void search(results)}
                        >
                            {error ? 'Try again' : 'Load more results'}
                        </button>
                    )}
                </div>
            </div>
        </dialog>
    );
}
