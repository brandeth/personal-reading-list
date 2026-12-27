import { Form, Link } from '@inertiajs/react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { type Listing, type LibraryRoutes } from '../library';

interface Props {
    shelf?: number | null;
    listing: Listing;
    routes: LibraryRoutes;
}

const control =
    'mt-1 block min-h-11 w-full min-w-0 rounded-lg border border-edge bg-white px-3 text-sm font-normal text-ink';
const link = 'flex min-h-11 items-center gap-1 text-sm font-semibold text-strong hover:underline';

export function ShelfFilters({ shelf, listing, routes }: Props) {
    return (
        <Form
            action={routes.root}
            method="get"
            options={{ preserveState: false }}
            className="mb-6 flex flex-wrap items-end gap-3 text-xs font-medium text-secondary"
        >
            {({ processing }) => (
                <>
                    <input type="hidden" name="shelf" value={shelf ?? 'all'} />
                    {listing.search && <input type="hidden" name="search" value={listing.search} />}
                    <label className="min-w-0 flex-1 basis-32">
                        Sort books by
                        <select className={control} name="sort" defaultValue={listing.sort}>
                            <option value="recent">Date added</option>
                            <option value="title">Title</option>
                            <option value="author">Author</option>
                            <option value="genre">Genre</option>
                            <option value="date_read">Date read</option>
                            <option value="rating">Rating</option>
                        </select>
                    </label>
                    <label className="min-w-0 flex-1 basis-32">
                        Genre
                        <input
                            className={control}
                            name="genre"
                            type="search"
                            placeholder="Any genre"
                            defaultValue={listing.genre ?? ''}
                        />
                    </label>
                    <label className="min-w-0 flex-1 basis-32">
                        Author
                        <input
                            className={control}
                            name="author"
                            type="search"
                            placeholder="Any author"
                            defaultValue={listing.author ?? ''}
                        />
                    </label>
                    <label className="min-w-0 flex-1 basis-32">
                        Rating
                        <select className={control} name="rating" defaultValue={listing.rating ?? ''}>
                            <option value="">Any rating</option>
                            {[5, 4, 3, 2, 1].map((value) => (
                                <option key={value} value={value}>
                                    {value} {value === 1 ? 'star' : 'stars'}
                                </option>
                            ))}
                        </select>
                    </label>
                    <button
                        disabled={processing}
                        className="min-h-11 rounded-lg bg-accent px-5 text-sm font-semibold text-white hover:bg-strong"
                    >
                        Apply
                    </button>
                    {(listing.genre || listing.author || listing.rating || listing.sort !== 'recent') && (
                        <Link href={routes.shelf(shelf)} className={link}>
                            Reset
                        </Link>
                    )}
                </>
            )}
        </Form>
    );
}

export function ShelfPages({ shelf, listing, routes }: Props) {
    const { page, pages } = listing;
    if (pages < 2) return null;
    return (
        <nav
            aria-label="Book pages"
            className="mt-6 flex flex-wrap items-center justify-between gap-2 border-t border-rule pt-4 text-sm"
        >
            {page > 1 && (
                <Link className={link} href={routes.shelf(shelf, listing, page - 1)}>
                    <ChevronLeft size={16} />
                    Previous
                </Link>
            )}
            <span className="mx-auto">
                Page {page} of {pages}
            </span>
            {page < pages && (
                <Link className={link} href={routes.shelf(shelf, listing, page + 1)}>
                    Next
                    <ChevronRight size={16} />
                </Link>
            )}
        </nav>
    );
}
