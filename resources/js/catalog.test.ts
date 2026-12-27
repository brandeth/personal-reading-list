import { expect, test } from 'vite-plus/test';
import { catalogFailure, catalogResults, type CatalogBook } from './catalog';

test('loading another catalog page keeps earlier books and a new search starts fresh', () => {
    const book: CatalogBook = {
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

test('catalog recovery guidance distinguishes offline, timeout, throttling and provider errors', () => {
    expect(catalogFailure(0)).toContain('offline');
    expect(catalogFailure(504)).toContain('too long');
    expect(catalogFailure(429, '13')).toContain('13 seconds');
    expect(catalogFailure(429)).toContain('1 second.');
    expect(catalogFailure(502)).toContain('unavailable');
});
