import { expect, test } from 'vite-plus/test';
import { catalogFailure, catalogResults, markSaved, type CatalogBook } from './catalog';

test('loading another catalog page keeps earlier books and a new search starts fresh', () => {
    const book: CatalogBook = {
        pageKey: 'first',
        resultId: null,
        saved: false,
        title: 'Dune',
        authors: ['Frank Herbert'],
        workId: null,
        firstPublishYear: null,
        pageCount: null,
        coverUrl: null,
    };
    const first = catalogResults(' Dune ', { books: [book], total: 2, hasMore: true }, null);
    const next = { books: [{ ...book, title: 'Dune Messiah' }], total: 2, hasMore: false };
    const last = catalogResults(first.term, next, first);
    expect(first.books).toHaveLength(1);
    expect(last.books.map((b) => b.title)).toEqual(['Dune', 'Dune Messiah']);
    expect(last).toMatchObject({ term: 'Dune', page: 2, hasMore: false });
    const empty = catalogResults('Missing', { books: [], total: 0, hasMore: false }, null);
    expect(empty).toMatchObject({ page: 1, books: [], hasMore: false });
});

test('saving keeps the current page and groups later editions without hiding identical titles', () => {
    const book: CatalogBook = {
        pageKey: 'first',
        resultId: 'one',
        workId: 'OL1W',
        saved: false,
        title: 'Short stories',
        authors: [],
        coverUrl: null,
        firstPublishYear: null,
        pageCount: null,
    };
    const first = catalogResults('stories', { books: [book], total: 4, hasMore: true }, null);
    const saved = markSaved(first, book);
    expect(first.books[0].saved).toBe(false);
    const next = catalogResults(
        'stories',
        {
            books: [
                { ...book, pageKey: 'second', resultId: 'reprint' },
                { ...book, pageKey: 'second', workId: 'OL2W', resultId: 'two' },
                { ...book, pageKey: 'second', workId: null, resultId: null },
            ],
            total: 4,
            hasMore: false,
        },
        saved,
    );
    expect(next.books.map((b) => [b.pageKey, b.resultId, b.saved])).toEqual([
        ['first', 'one', true],
        ['second', 'two', false],
        ['second', null, false],
    ]);
    expect(next.page).toBe(2);
});

test('catalog recovery guidance distinguishes offline, timeout, throttling and provider errors', () => {
    expect(catalogFailure(0)).toContain('offline');
    expect(catalogFailure(504)).toContain('too long');
    expect(catalogFailure(429, '13')).toContain('13 seconds');
    expect(catalogFailure(429)).toContain('1 second.');
    expect(catalogFailure(502)).toContain('unavailable');
});
