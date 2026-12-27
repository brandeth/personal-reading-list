export interface CatalogBook {
    workId: string | null;
    title: string;
    authors: string[];
    firstPublishYear: number | null;
    pageCount: number | null;
    coverUrl: string | null;
}

export interface CatalogPage {
    books: CatalogBook[];
    total: number;
    hasMore: boolean;
}

export interface CatalogResults extends CatalogPage {
    term: string;
    page: number;
}

export function catalogResults(term: string, response: CatalogPage, previous: CatalogResults | null): CatalogResults {
    return {
        ...response,
        term: term.trim(),
        page: (previous?.page ?? 0) + 1,
        books: [...(previous?.books ?? []), ...response.books],
    };
}

export function catalogFailure(status: number, retryAfter?: string) {
    if (status === 429) {
        const seconds = Number(retryAfter) || 1;
        return `Too many searches. Try again in ${seconds} ${seconds === 1 ? 'second' : 'seconds'}.`;
    }
    if (status === 504) return 'Open Library took too long to respond. Try the search again.';
    if (status === 0) return 'You appear to be offline. Check your connection and try again.';
    return 'Open Library is unavailable right now. Please try again shortly.';
}
