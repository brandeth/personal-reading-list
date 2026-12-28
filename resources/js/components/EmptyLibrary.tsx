import { Link } from '@inertiajs/react';
import { ArrowRight, BookOpen, Bookmark, BookCheck, LibraryBig, Plus } from 'lucide-react';
import { useState } from 'react';
import type { Shelf } from '../library';
import { CatalogField } from './CatalogSearch';

export function EmptyLibrary({ search }: { search: (query: string) => void }) {
    const [query, setQuery] = useState('');
    return (
        <section className="mx-auto flex max-w-2xl flex-col items-center py-5 text-center sm:py-10">
            <img src="/reading-stack.webp" width="1080" height="720" alt="" className="w-56 sm:w-72" />
            <h2 className="mt-4 font-serif text-3xl font-semibold tracking-tight text-balance sm:text-4xl">
                Your next chapter starts here
            </h2>
            <p className="mt-3 max-w-md text-sm leading-relaxed text-pretty text-secondary sm:text-base">
                Add a book you’re reading, one you’ve loved, or one you’ve always wanted to read.
            </p>
            <div className="mt-4 w-full max-w-lg">
                <CatalogField value={query} change={setQuery} submit={() => search(query.trim())} />
            </div>
            <Link
                href="/guest"
                className="mt-3 inline-flex min-h-11 items-center gap-2 text-sm font-semibold text-strong hover:underline"
            >
                Browse the demo library <ArrowRight size={16} aria-hidden="true" />
            </Link>
        </section>
    );
}

const prompts = {
    currently_reading: { icon: BookOpen, title: 'What are you reading right now?', action: 'Add a current read' },
    want_to_read: { icon: Bookmark, title: 'Let’s find your next read', action: 'Find a book' },
    read: { icon: BookCheck, title: 'Finished a great book lately?', action: 'Add a finished book' },
    custom: { icon: LibraryBig, title: 'Start building this shelf', action: 'Add a book' },
};

export function EmptyShelf({ shelf, allBooks, add }: { shelf: Shelf; allBooks?: string; add: () => void }) {
    const { icon: Icon, title, action } = prompts[shelf.kind ?? 'custom'];
    return (
        <section className="flex min-h-80 flex-col items-center justify-center rounded-xl border border-rule bg-white px-6 py-12 text-center shadow-card">
            <div className="mb-5 rounded-full bg-tint p-4 text-strong">
                <Icon size={36} strokeWidth={1.5} aria-hidden="true" />
            </div>
            <h2 className="font-serif text-2xl font-semibold text-balance">{title}</h2>
            <button
                className="mt-5 flex min-h-11 items-center gap-2 rounded-lg bg-accent px-4 text-sm font-semibold text-white hover:bg-strong"
                aria-haspopup="dialog"
                onClick={add}
            >
                <Plus size={17} aria-hidden="true" /> {action}
            </button>
            {allBooks && (
                <p className="mt-4 text-sm leading-relaxed text-secondary">
                    Or open a book in{' '}
                    <Link
                        href={allBooks}
                        className="inline-flex min-h-11 items-center font-semibold text-strong underline"
                    >
                        All Books
                    </Link>{' '}
                    and choose “Move to shelf”.
                </p>
            )}
        </section>
    );
}
