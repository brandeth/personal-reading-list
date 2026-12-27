import { Form, Link } from '@inertiajs/react';
import { ArrowRight, BookOpen, LibraryBig, Target, X } from 'lucide-react';
import { useRef, useState } from 'react';
import { type Book, type Shelf, type LibraryRoutes } from '../library';
import { BookCover } from './BookCover';

export interface Overview {
    year: number;
    finished: number;
    target: number | null;
}

function YearlyGoal({ year, finished, target, routes }: Overview & { routes: LibraryRoutes }) {
    const dialog = useRef<HTMLDialogElement>(null);
    const [editing, setEditing] = useState(false);
    const action = target ? 'Edit goal' : 'Set a goal';

    return (
        <div className="flex flex-col justify-center gap-2 border-rule max-lg:col-span-2 max-lg:border-t max-lg:pt-4 lg:border-l lg:pl-6">
            <div className="flex flex-wrap items-center justify-between gap-x-3">
                <h2 className="flex items-center gap-2 text-sm font-medium">
                    <Target size={18} aria-hidden="true" className="text-strong" />
                    {year} reading goal
                </h2>
                <button
                    className="min-h-11 text-sm font-semibold text-strong underline underline-offset-4 lg:min-h-8"
                    aria-haspopup="dialog"
                    onClick={() => {
                        setEditing(true);
                        dialog.current?.showModal();
                    }}
                >
                    {action}
                </button>
            </div>
            <div role="status" className="text-sm text-secondary">
                {target ? (
                    <>
                        <progress
                            className="reading-bar mb-2"
                            aria-label={year + ' reading goal'}
                            max={target}
                            value={Math.min(finished, target)}
                        />
                        {finished} of {target} {target === 1 ? 'book' : 'books'} ·{' '}
                        {finished >= target ? 'Goal reached' : target - finished + ' to go'}
                    </>
                ) : (
                    'How many books would you like to finish this year?'
                )}
            </div>
            <dialog
                ref={dialog}
                onClose={() => setEditing(false)}
                aria-labelledby="goal-title"
                className="fixed inset-0 m-auto w-[min(25rem,94vw)] rounded-xl bg-white p-6 text-ink shadow-xl"
            >
                <div className="mb-4 flex items-center justify-between">
                    <h2 id="goal-title" className="font-serif text-xl font-semibold">
                        {year} reading goal
                    </h2>
                    <button
                        type="button"
                        aria-label="Close goal editor"
                        className="grid size-11 place-items-center"
                        onClick={() => dialog.current?.close()}
                    >
                        <X size={20} />
                    </button>
                </div>
                {editing && (
                    <Form
                        action={routes.prefix + '/reading-goal'}
                        method="put"
                        options={{ preserveScroll: true }}
                        onSuccess={() => dialog.current?.close()}
                        className="text-sm"
                    >
                        {({ processing, errors }) => (
                            <>
                                <label htmlFor="target" className="font-medium">
                                    Books to finish this year
                                </label>
                                <input
                                    id="target"
                                    name="target"
                                    type="number"
                                    inputMode="numeric"
                                    required
                                    min="1"
                                    max="2147483647"
                                    defaultValue={target ?? ''}
                                    className="mt-2 min-h-11 w-full rounded-lg border border-edge px-3"
                                />
                                {errors.target && (
                                    <p role="alert" className="mt-2 text-[#a43123]">
                                        {errors.target}
                                    </p>
                                )}
                                <button
                                    disabled={processing}
                                    className="mt-5 min-h-11 w-full rounded-lg bg-accent font-semibold text-white hover:bg-strong"
                                >
                                    Save goal
                                </button>
                            </>
                        )}
                    </Form>
                )}
            </dialog>
        </div>
    );
}

interface Props {
    routes: LibraryRoutes;
    overview: Overview;
    shelves: Shelf[];
    books: Book[];
    open: (book: Book) => void;
}

export function LibraryOverview({ routes, overview, shelves, books, open }: Props) {
    const total = shelves.reduce((sum, shelf) => sum + shelf.count, 0);
    const previews = new Map<number, Book[]>();
    for (const book of books) {
        if (book.shelfId) {
            const group = previews.get(book.shelfId) ?? [];
            group.push(book);
            previews.set(book.shelfId, group);
        }
    }

    return (
        <>
            <div className="mb-6 flex flex-wrap items-center justify-between gap-x-3">
                <h1 className="font-serif text-[28px] font-bold">{routes.prefix ? 'Demo library' : 'My library'}</h1>
                <Link
                    href={routes.shelf()}
                    className="flex min-h-11 items-center gap-2 text-sm font-semibold text-strong hover:underline"
                >
                    Browse all books <ArrowRight size={16} aria-hidden="true" />
                </Link>
            </div>
            <div className="mb-8 grid grid-cols-2 gap-4 rounded-xl border border-rule bg-white p-5 shadow-card sm:gap-6 sm:p-6 lg:grid-cols-[1fr_1fr_2fr]">
                {[
                    { label: 'Total books', count: total, icon: LibraryBig },
                    { label: 'Read this year', count: overview.finished, icon: BookOpen },
                ].map(({ label, count, icon: Icon }) => (
                    <div key={label} className="flex flex-col justify-center gap-2 border-rule first:border-r">
                        <h2 className="flex items-center gap-2 text-sm font-medium text-secondary">
                            <Icon size={18} aria-hidden="true" className="shrink-0 text-strong max-sm:hidden" />
                            {label}
                        </h2>
                        <p className="font-serif text-3xl font-semibold">{count}</p>
                    </div>
                ))}
                <YearlyGoal {...overview} routes={routes} />
            </div>
            {!total && (
                <section className="mb-6 rounded-xl bg-tint p-5">
                    <h2 className="font-serif text-xl font-semibold">Your library is empty</h2>
                    <p className="mt-2 text-sm text-secondary">
                        Your shelves are private. Explore a sample library without changing yours.
                    </p>
                    <Link
                        href="/guest"
                        className="mt-2 inline-flex min-h-11 items-center text-sm font-semibold text-strong underline"
                    >
                        Browse the demo library
                    </Link>
                </section>
            )}
            <div className="divide-y divide-rule">
                {shelves.map((shelf) => (
                    <section key={shelf.id} aria-labelledby={'shelf-' + shelf.id} className="py-5 first:pt-0">
                        <div className="flex items-center justify-between gap-3">
                            <h2 id={'shelf-' + shelf.id} className="font-serif text-xl font-semibold wrap-anywhere">
                                {shelf.name}{' '}
                                <span className="ml-1 font-sans text-sm font-normal text-muted">{shelf.count}</span>
                            </h2>
                            <Link
                                href={routes.shelf(shelf.id)}
                                aria-label={'See all books on ' + shelf.name}
                                className="flex min-h-11 shrink-0 items-center gap-1.5 text-sm font-semibold text-strong hover:underline"
                            >
                                See all <ArrowRight size={16} aria-hidden="true" />
                            </Link>
                        </div>
                        {shelf.count ? (
                            <ul className="mt-3 grid grid-cols-3 gap-4 sm:grid-cols-6 md:max-lg:grid-cols-3 lg:gap-6">
                                {previews.get(shelf.id)?.map((book) => (
                                    <li key={book.id} className="min-w-0">
                                        <button
                                            className="group w-full max-w-40 rounded text-left align-top"
                                            aria-haspopup="dialog"
                                            aria-label={book.title + (book.author ? ' by ' + book.author : '')}
                                            onClick={() => open(book)}
                                        >
                                            <BookCover book={book} preview />
                                            <span className="mt-3 line-clamp-2 font-serif text-sm leading-snug font-semibold wrap-anywhere group-hover:underline">
                                                {book.title}
                                            </span>
                                            <span className="mt-1 block truncate text-xs text-secondary">
                                                {book.author}
                                            </span>
                                            {book.progress !== null && (
                                                <span className="mt-1 block text-xs font-medium text-strong">
                                                    {book.progress}% complete
                                                </span>
                                            )}
                                        </button>
                                    </li>
                                ))}
                            </ul>
                        ) : (
                            <p className="text-sm text-secondary">No books on this shelf yet.</p>
                        )}
                    </section>
                ))}
            </div>
        </>
    );
}
