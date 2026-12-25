export interface Book {
    id: number;
    title: string;
    author: string;
    genres: string[];
    coverUrl: string | null;
    isbn13: string | null;
    isbn10: string | null;
    publishedDate: string;
    publisher: string;
    pageCount: number | null;
    description: string | null;
    shelf: string;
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
