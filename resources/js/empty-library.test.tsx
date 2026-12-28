import { App } from '@inertiajs/react';
import type { ComponentProps } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test } from 'vite-plus/test';
import books from '../../database/seeders/guest-books.json';
import type { Shelf } from './library';
import Library from './pages/Library';

const shelves: Shelf[] = [
    { id: 1, name: 'Currently Reading', kind: 'currently_reading', count: 0 },
    { id: 2, name: 'Want to Read', kind: 'want_to_read', count: 0 },
    { id: 3, name: 'Read', kind: 'read', count: 0 },
    { id: 4, name: 'Book club', kind: null, count: 0 },
];

function library(props: Partial<ComponentProps<typeof Library>>) {
    return renderToStaticMarkup(
        <App
            initialComponent={Library}
            initialPage={{
                component: 'Library',
                url: '/library',
                props: { errors: {}, readerName: 'Reader', shelves, books: [], ...props },
                version: null,
                rememberedState: {},
                flash: {},
                rescuedProps: [],
            }}
        />,
    );
}

test('the first save replaces the welcome search with the regular overview', () => {
    const overview = { year: 2026, target: null, finished: 0 };
    const empty = library({ overview });
    expect(empty).toContain('Title, author or ISBN');
    expect(empty).toContain('Browse the demo library');
    expect(empty).toContain('Book club');
    expect(empty).not.toContain('Search saved books');
    expect(empty).not.toContain('Total books');
    expect(empty).not.toContain('Set a goal');
    expect(empty).not.toContain('See all books on');

    const populated = library({
        overview,
        shelves: shelves.map((s) => ({ ...s, count: s.id === 2 ? 1 : 0 })),
        books: [{ ...books[0], shelfId: 2 }],
    });
    expect(populated).toContain(books[0].title);
    expect(populated).toContain('Total books');
    expect(populated).toContain('Set a goal');
    expect(populated).toContain('Search saved books');
    expect(populated).not.toContain('Browse the demo library');
});

test('empty shelves offer a relevant first action even before any books are saved', () => {
    expect(library({ activeShelf: null })).toContain('Title, author or ISBN');
    expect(library({ activeShelf: 1 })).toContain('Add a current read');
    expect(library({ activeShelf: 2 })).toContain('Find a book');
    expect(library({ activeShelf: 3 })).toContain('Add a finished book');
    expect(library({ activeShelf: 4 })).toContain('Start building this shelf');
});

test('a saved search miss offers the catalog while a filtered miss offers to clear filters', () => {
    const listing = { page: 1, pages: 1, total: 0, sort: 'recent', author: null, genre: null, rating: null };
    const miss = library({ listing: { ...listing, search: 'Dune' } });
    expect(miss).toContain('Search the catalog');
    expect(miss).toContain('Clear search');
    expect(miss).not.toContain('Browse the demo library');
    const filtered = library({ listing: { ...listing, genre: 'Fantasy' }, activeShelf: 3 });
    expect(filtered).toContain('Clear filters');
    expect(filtered).not.toContain('Add a finished book');
});
