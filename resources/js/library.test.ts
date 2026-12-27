import { expect, test } from 'vite-plus/test';
import books from '../../database/seeders/guest-books.json';
import { shelfBooks, visibleBooks } from './library';

test('private books use current shelf names and retain server order for same-day additions', () => {
    const entries = [
        { ...books[0], id: 12, shelfId: 42, title: 'West', added: '2026-06-01' },
        { ...books[1], id: 11, shelfId: 77, title: 'East', added: '2026-06-01' },
    ];
    const shelves = [
        { id: 77, name: 'Monthly reads', kind: null, count: 1 },
        { id: 42, name: 'Book club', kind: null, count: 1 },
    ];
    expect(shelfBooks(entries, shelves, 'Recent').map((book) => book.shelf)).toEqual(['Book club', 'Monthly reads']);
    expect(shelfBooks(entries, shelves, 'Title').map((book) => book.id)).toEqual([11, 12]);
    shelves[1].name = 'Revisit';
    expect(shelfBooks(entries, shelves, 'Recent')[0].shelf).toBe('Revisit');
});

test('the guest shelves match the preview and cover the whole collection', () => {
    const reading = visibleBooks(books, 'Currently Reading', '', 'Recent');
    expect(reading.map((book) => [book.title, book.progress])).toEqual([
        ['Project Hail Mary', 65],
        ['Educated', 30],
        ['The Name of the Wind', 82],
        ['Deep Work', 15],
        ['Circe', 47],
    ]);
    expect(visibleBooks(books, 'Read', '', 'Recent')).toHaveLength(20);
    expect(visibleBooks(books, 'Want to Read', '', 'Recent')).toHaveLength(15);
    expect(visibleBooks(books, 'Favorites', '', 'Recent')).toHaveLength(5);
    expect(new Set(books.map((book) => book.id)).size).toBe(45);
});

test('library search spans shelves, handles missing metadata and clears back to the selected shelf', () => {
    const search = (query: string) =>
        visibleBooks(books, 'Currently Reading', query, 'Title').map((book) => book.title);
    expect(search('  herBert  ')).toContain('Dune');
    expect(search('Eloquent JavaScript')).toEqual(['Eloquent JavaScript']);
    expect(search('9780743273565')).toEqual(['The Great Gatsby']);
    expect(search('re-reading')).toContain('The Great Gatsby');
    expect(search('no such title here')).toEqual([]);
    expect(search('   ')).toEqual(['Circe', 'Deep Work', 'Educated', 'Project Hail Mary', 'The Name of the Wind']);
});

test('completed and rated books sort ahead of missing values', () => {
    const byDate = visibleBooks(books, 'All Books', '', 'Date read');
    expect(byDate[0].finished).toBe('2026-10-10');
    expect(byDate[20].finished).toBeNull();
    const byRating = visibleBooks(books, 'All Books', '', 'Rating');
    expect(byRating[0].rating).toBe(5);
    expect(byRating.at(-1)?.rating).toBeNull();
});
