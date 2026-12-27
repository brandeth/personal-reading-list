export interface Shelf {
    id: number;
    name: string;
    kind: 'currently_reading' | 'want_to_read' | 'read' | null;
    count: number;
}

export interface Book {
    id: number;
    title: string;
    author: string;
    genres: string[];
    coverUrl: string | null;
    isbn13: string | null;
    isbn10: string | null;
    publishedDate: string | null;
    publisher: string | null;
    pageCount: number | null;
    description: string | null;
    shelf?: string;
    shelfId?: number;
    added: string;
    finished: string | null;
    progress: number | null;
    rating: number | null;
    note: string | null;
}

export const sortOptions = {
    Recent: (a: Book, b: Book) => b.added.localeCompare(a.added),
    Title: (a: Book, b: Book) => a.title.localeCompare(b.title),
    Author: (a: Book, b: Book) => a.author.localeCompare(b.author),
    'Date read': (a: Book, b: Book) => (b.finished ?? '').localeCompare(a.finished ?? ''),
    Rating: (a: Book, b: Book) => (b.rating ?? 0) - (a.rating ?? 0),
};

export function shelfBooks(entries: Book[], shelves: Shelf[]) {
    const names = new Map(shelves.map((shelf) => [shelf.id, shelf.name]));
    return entries.map((entry) => ({ ...entry, shelf: entry.shelfId ? names.get(entry.shelfId) : undefined }));
}

export interface Listing {
    page: number;
    pages: number;
    total: number;
    sort: string;
    genre: string | null;
    author: string | null;
    rating: number | null;
}

export function shelfUrl(shelf?: number | null, listing?: Listing, page = 1) {
    const params = new URLSearchParams({ shelf: String(shelf ?? 'all') });
    if (listing) {
        if (listing.sort !== 'recent') params.set('sort', listing.sort);
        if (listing.genre) params.set('genre', listing.genre);
        if (listing.author) params.set('author', listing.author);
        if (listing.rating) params.set('rating', String(listing.rating));
        if (page > 1) params.set('page', String(page));
    }
    return '/library?' + params.toString();
}

export function visibleBooks(books: Book[], shelf: string, search: string, order: keyof typeof sortOptions) {
    const query = search.trim().toLowerCase();
    return books
        .filter((book) => {
            if (query) {
                return [book.title, book.author, book.isbn10, book.isbn13, book.note].some((field) =>
                    field?.toLowerCase().includes(query),
                );
            }
            return shelf === 'All Books' || book.shelf === shelf;
        })
        .sort((a, b) => sortOptions[order](a, b) || a.id - b.id);
}
