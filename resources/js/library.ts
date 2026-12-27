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
    Genre: (a: Book, b: Book) => (a.genres[0] ?? '').localeCompare(b.genres[0] ?? ''),
    'Date read': (a: Book, b: Book) => (b.finished ?? '').localeCompare(a.finished ?? ''),
    Rating: (a: Book, b: Book) => (b.rating ?? 0) - (a.rating ?? 0),
};

export function shelfBooks(entries: Book[], shelves: Shelf[]) {
    const names = new Map(shelves.map((shelf) => [shelf.id, shelf.name]));
    return entries.map((entry) => ({ ...entry, shelf: entry.shelfId ? names.get(entry.shelfId) : undefined }));
}

export interface Listing {
    search?: string | null;
    page: number;
    pages: number;
    total: number;
    sort: string;
    genre: string | null;
    author: string | null;
    rating: number | null;
}

export function libraryRoutes(guest: boolean) {
    const root = guest ? '/guest' : '/library';
    return {
        root,
        overview: guest ? '/guest?shelf=overview' : '/library',
        prefix: guest ? '/guest' : '',
        shelf: (id?: number | null, listing?: Listing, page = 1) => root + shelfQuery(id, listing, page),
    };
}

export type LibraryRoutes = ReturnType<typeof libraryRoutes>;

function shelfQuery(shelf: number | null | undefined, listing: Listing | undefined, page: number) {
    const params = new URLSearchParams({ shelf: String(shelf ?? 'all') });
    if (listing) {
        if (listing.search) params.set('search', listing.search);
        if (listing.sort !== 'recent') params.set('sort', listing.sort);
        if (listing.genre) params.set('genre', listing.genre);
        if (listing.author) params.set('author', listing.author);
        if (listing.rating) params.set('rating', String(listing.rating));
        if (page > 1) params.set('page', String(page));
    }
    return '?' + params.toString();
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

const guestSorts: Record<string, keyof typeof sortOptions> = {
    recent: 'Recent',
    title: 'Title',
    author: 'Author',
    genre: 'Genre',
    date_read: 'Date read',
    rating: 'Rating',
};

export function guestView(books: Book[], shelves: Shelf[], url: string, goal: { year: number; target: number }) {
    const params = new URL(url, 'http://localhost').searchParams;
    const selected = params.get('shelf');
    const finished = books.filter((book) => book.finished?.startsWith(goal.year + '-')).length;
    if (selected === 'overview') {
        return {
            activeShelf: null,
            overview: { ...goal, finished },
            listing: null,
            books: shelves.flatMap((shelf) => visibleBooks(books, shelf.name, '', 'Recent').slice(0, 6)),
        };
    }

    const shelf =
        selected === 'all'
            ? null
            : (shelves.find((s) => s.id === Number(selected)) ?? shelves.find((s) => s.kind === 'currently_reading'));
    const sort = params.get('sort') ?? 'recent';
    const order = Object.hasOwn(guestSorts, sort) ? guestSorts[sort] : 'Recent';
    const author = params.get('author')?.trim() || null;
    const genre = params.get('genre')?.trim() || null;
    const stars = Number(params.get('rating'));
    const rating = Number.isInteger(stars) && stars >= 1 && stars <= 5 ? stars : null;
    const matches = visibleBooks(books, shelf?.name ?? 'All Books', '', order).filter(
        (book) =>
            (!author || book.author.toLowerCase().includes(author.toLowerCase())) &&
            (!genre || book.genres.some((g) => g.toLowerCase().includes(genre.toLowerCase()))) &&
            (!rating || book.rating === rating),
    );
    const pages = Math.max(1, Math.ceil(matches.length / 24));
    const requested = Number(params.get('page'));
    const page = Number.isInteger(requested) && requested > 0 ? Math.min(requested, pages) : 1;
    return {
        activeShelf: shelf?.id ?? null,
        listing: {
            author,
            genre,
            rating,
            sort: Object.hasOwn(guestSorts, sort) ? sort : 'recent',
            page,
            pages,
            total: matches.length,
        },
        overview: null,
        books: matches.slice((page - 1) * 24, page * 24),
    };
}
