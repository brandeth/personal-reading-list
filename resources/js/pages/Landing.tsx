import '@fontsource-variable/lora/wght-italic.css';
import { Head, Link } from '@inertiajs/react';
import { ArrowRight, BookMarked, BookOpen, LibraryBig, Target } from 'lucide-react';

const benefits = [
    {
        icon: LibraryBig,
        title: 'Organize your shelves',
        description: 'Keep your next reads, current books and finished favorites together.',
    },
    {
        icon: BookMarked,
        title: 'Pick up where you left off',
        description: 'See your progress in each book, even when you’re reading several at once.',
    },
    {
        icon: Target,
        title: 'Follow your reading goal',
        description: 'See how many books you’ve finished this year and how many are left to go.',
    },
];

export default function Landing({ signedIn }: { signedIn: boolean }) {
    return (
        <div className="flex min-h-dvh flex-col bg-paper text-ink">
            <Head title="Bookshelf — Your personal reading tracker" />
            <header className="border-b border-rule">
                <div className="mx-auto flex max-w-7xl items-center justify-between px-5 py-3 sm:px-10 sm:py-5 lg:px-16">
                    <div className="flex items-center gap-2.5 font-serif text-xl font-bold sm:text-2xl">
                        <img src="/bookshelf.svg" alt="" width="36" height="36" />
                        Bookshelf
                    </div>
                    <Link
                        href={signedIn ? '/library' : '/login'}
                        className="flex min-h-11 items-center gap-2 text-sm font-semibold text-strong hover:underline sm:text-base"
                    >
                        {signedIn ? 'My library' : 'Sign in'}
                        <ArrowRight size={18} aria-hidden="true" />
                    </Link>
                </div>
            </header>
            <main className="flex flex-1 flex-col">
                <section className="mx-auto grid w-full max-w-7xl flex-1 items-center gap-9 px-5 py-10 text-center sm:px-10 sm:py-14 lg:grid-cols-2 lg:gap-8 lg:px-16 lg:py-20 lg:text-left">
                    <div>
                        <h1 className="font-serif text-[clamp(2.125rem,9.5vw,4.5rem)] leading-[1.1] font-semibold tracking-tight lg:text-[clamp(3.5rem,5.35vw,4.5rem)]">
                            A home for your <em className="block text-accent">reading life.</em>
                        </h1>
                        <p className="mx-auto mt-5 max-w-md text-base leading-relaxed text-secondary sm:text-lg lg:mx-0 lg:mt-6">
                            Keep track of what you’re reading, what you’ve loved and what you want to read next.
                        </p>
                        <div className="mt-7 flex flex-wrap justify-center gap-3 max-[360px]:flex-col lg:mt-8 lg:justify-start">
                            <Link
                                href={signedIn ? '/library' : '/register'}
                                className="flex min-h-12 items-center justify-center gap-2 rounded-lg bg-accent px-5 text-sm font-semibold text-white shadow-xs hover:bg-strong sm:min-h-13 sm:px-8 sm:text-base"
                            >
                                {signedIn ? 'My library' : 'Sign Up'}
                                <ArrowRight size={18} aria-hidden="true" />
                            </Link>
                            <Link
                                href="/guest"
                                className="flex min-h-12 items-center justify-center gap-2 rounded-lg border border-accent px-4 text-sm font-semibold text-strong hover:bg-tint sm:min-h-13 sm:px-6 sm:text-base"
                            >
                                <BookOpen size={19} aria-hidden="true" />
                                {signedIn ? 'Browse demo' : 'Try as Guest'}
                            </Link>
                        </div>
                        <p className="mx-auto mt-4 max-w-sm text-sm leading-relaxed text-muted lg:mx-0">
                            {signedIn
                                ? 'Try changes with 45 sample books. Your private library stays separate.'
                                : 'Organize 45 sample books for this session. Sign up for an empty private library you can use across devices.'}
                        </p>
                    </div>
                    <img
                        className="mx-auto w-full max-w-md lg:max-w-none"
                        src="/reading-stack.webp"
                        width="1080"
                        height="720"
                        alt="Four books from the demo library stacked beside a mug of coffee, with Circe on top."
                        fetchPriority="high"
                    />
                </section>
                <section aria-label="Bookshelf features" className="border-t border-rule bg-linen">
                    <ul className="mx-auto grid max-w-7xl gap-8 px-6 py-10 sm:px-10 md:grid-cols-3 md:py-14 lg:gap-14 lg:px-16">
                        {benefits.map(({ icon: Icon, title, description }) => (
                            <li key={title} className="flex gap-4 md:block md:text-center">
                                <span className="grid size-12 shrink-0 place-items-center rounded-full bg-[#f0e2d3] text-strong md:mx-auto md:mb-4">
                                    <Icon size={24} strokeWidth={1.75} aria-hidden="true" />
                                </span>
                                <div>
                                    <h2 className="font-serif text-xl font-semibold">{title}</h2>
                                    <p className="mt-2 text-sm leading-relaxed text-secondary md:mx-auto md:max-w-xs lg:text-base">
                                        {description}
                                    </p>
                                </div>
                            </li>
                        ))}
                    </ul>
                </section>
            </main>
        </div>
    );
}
