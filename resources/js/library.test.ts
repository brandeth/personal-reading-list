import { expect, test } from 'vite-plus/test';
import books from '../../database/seeders/guest-books.json';
import { guestView, libraryRoutes, shelfBooks, visibleBooks } from './library';

test('private books use current shelf names and retain server order for same-day additions', () => {
    const entries = [
        { ...books[0], id: 12, shelfId: 42, title: 'West', added: '2026-06-01' },
        { ...books[1], id: 11, shelfId: 77, title: 'East', added: '2026-06-01' },
    ];
    const shelves = [
        { id: 77, name: 'Monthly reads', kind: null, count: 1 },
        { id: 42, name: 'Book club', kind: null, count: 1 },
    ];
    expect(shelfBooks(entries, shelves).map((book) => book.shelf)).toEqual(['Book club', 'Monthly reads']);
    shelves[1].name = 'Revisit';
    expect(shelfBooks(entries, shelves)[0].shelf).toBe('Revisit');
});

test('page links preserve server filters and clearing returns to the same shelf', () => {
    const shelfUrl = libraryRoutes(false).shelf;
    const listing = { page: 1, pages: 3, total: 55, sort: 'date_read', author: 'A & B', genre: 'Sci Fi', rating: 4 };
    expect(shelfUrl(42, listing, 2)).toBe(
        '/library?shelf=42&sort=date_read&genre=Sci+Fi&author=A+%26+B&rating=4&page=2',
    );
    expect(shelfUrl(42)).toBe('/library?shelf=42');
    expect(shelfUrl(null, { ...listing, search: 'A #1' }, 2)).toBe(
        '/library?shelf=all&search=A+%231&sort=date_read&genre=Sci+Fi&author=A+%26+B&rating=4&page=2',
    );
    expect(shelfUrl(null, listing)).toBe('/library?shelf=all&sort=date_read&genre=Sci+Fi&author=A+%26+B&rating=4');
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

test('demo links keep guests in their session across previews, filters and pages', () => {
    const routes = libraryRoutes(true);
    const shelves = [
        { id: 1, name: 'Currently Reading', kind: 'currently_reading' as const, count: 5 },
        { id: 2, name: 'Read', kind: 'read' as const, count: 20 },
    ];
    const view = (url: string) => guestView(books, shelves, url, { year: 2026, target: 36 });
    expect(view('/guest').books[0].title).toBe('Project Hail Mary');
    expect(view(routes.overview).overview).toEqual({ year: 2026, target: 36, finished: 15 });
    expect(view(routes.overview).books).toHaveLength(11);
    expect(view(routes.shelf()).books).toHaveLength(24);
    expect(view('/guest?shelf=all&page=2').books).toHaveLength(21);
    const filtered = view('/guest?shelf=all&author=herbert&genre=fiction&rating=5&sort=title');
    expect(filtered.books.map((b) => b.title)).toEqual(['Dune']);
    expect(routes.shelf(2)).toBe('/guest?shelf=2');
    expect(view(routes.shelf(999)).activeShelf).toBe(1);
});
