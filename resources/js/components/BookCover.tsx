import { useState } from 'react';
import type { Book } from '../library';

const colors = ['bg-[#234946]', 'bg-[#85462d]', 'bg-[#32465c]', 'bg-[#633848]', 'bg-[#68542d]'];

export function BookCover({
    book,
    large = false,
    preview = false,
}: {
    book: Pick<Book, 'id' | 'title' | 'author' | 'coverUrl'>;
    large?: boolean;
    preview?: boolean;
}) {
    const [loaded, setLoaded] = useState(false);
    const url = large ? book.coverUrl : book.coverUrl?.replace('-L.jpg', '-M.jpg');
    const alt = `Cover of ${book.title} by ${book.author}`;
    return (
        <span
            className={`relative block aspect-2/3 shrink-0 overflow-hidden rounded shadow-book motion-safe:transition-transform motion-safe:group-hover:-translate-y-0.5 ${preview ? 'w-full' : large ? 'w-36' : 'w-22 sm:w-25'} ${colors[book.id % colors.length]}`}
        >
            {!loaded && (
                <span
                    role="img"
                    aria-label={alt}
                    className="absolute inset-2 flex flex-col justify-center gap-2 border-y border-white/50 py-1 text-center text-white"
                >
                    <span className="line-clamp-4 font-serif text-xs font-bold text-balance">{book.title}</span>
                    <span className="line-clamp-2 text-[10px]">{book.author}</span>
                </span>
            )}
            {url && (
                <img
                    src={url + '?default=false'}
                    alt={loaded ? alt : ''}
                    loading={large ? 'eager' : 'lazy'}
                    className={`absolute inset-0 size-full object-cover motion-safe:transition-opacity ${loaded ? 'opacity-100' : 'opacity-0'}`}
                    onLoad={(event) => setLoaded(event.currentTarget.naturalWidth > 1)}
                    onError={() => setLoaded(false)}
                />
            )}
        </span>
    );
}
