import { Head, Link } from '@inertiajs/react';
import { ArrowLeft, ArrowRight } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';

interface CardProps {
    title: string;
    description: string;
    status?: string | null;
    children: ReactNode;
    footer?: ReactNode;
}

export function AuthCard({ title, description, status, children, footer }: CardProps) {
    return (
        <main className="grid min-h-dvh place-items-center bg-paper p-4 text-ink">
            <Head title={title + ' — Bookshelf'} />
            <div className="w-full min-w-0 max-w-md">
                <Link href="/" className="mx-auto mb-4 flex w-fit items-center gap-2.5 font-serif text-xl font-bold">
                    <img src="/bookshelf.svg" alt="" width="32" height="32" />
                    Bookshelf
                </Link>
                <section className="rounded-2xl border border-rule bg-white p-6 shadow-card sm:px-9">
                    <h1 className="font-serif text-2xl leading-tight font-bold sm:text-[28px]">{title}</h1>
                    <p className="mt-2 mb-6 text-sm leading-relaxed text-secondary">{description}</p>
                    {status && (
                        <p role="status" className="mb-5 rounded-lg bg-tint p-3 text-sm text-strong">
                            {status}
                        </p>
                    )}
                    {children}
                    {footer && <p className="mt-5 text-center text-sm text-secondary">{footer}</p>}
                </section>
                <Link
                    href="/guest"
                    className="mx-auto mt-3 flex min-h-11 w-fit items-center gap-2 text-sm font-medium text-strong hover:underline"
                >
                    <ArrowLeft size={16} aria-hidden="true" /> Browse the demo library
                </Link>
            </div>
        </main>
    );
}

interface FieldProps extends ComponentProps<'input'> {
    name: string;
    label: string;
    error?: string;
    hint?: string;
}

export function AuthField({ name, label, error, hint, ...input }: FieldProps) {
    return (
        <div>
            <label htmlFor={name} className="mb-1.5 block text-sm font-medium">
                {label}
            </label>
            <input
                id={name}
                name={name}
                required
                aria-invalid={!!error}
                aria-describedby={error || hint ? name + '-message' : undefined}
                className="min-h-11 w-full rounded-lg border border-edge px-3 shadow-xs read-only:bg-linen aria-invalid:border-[#b03628]"
                {...input}
            />
            {error ? (
                <p id={name + '-message'} role="alert" className="mt-1.5 text-sm text-[#a43123]">
                    {error}
                </p>
            ) : (
                hint && (
                    <p id={name + '-message'} className="mt-1.5 text-xs text-secondary">
                        {hint}
                    </p>
                )
            )}
        </div>
    );
}

export function NewPasswordFields({ error, onChange }: { error?: string; onChange: () => void }) {
    return (
        <>
            <AuthField
                name="password"
                type="password"
                autoComplete="new-password"
                label="Password"
                minLength={8}
                hint="Use at least 8 characters."
                error={error}
                onChange={onChange}
            />
            <AuthField
                name="password_confirmation"
                type="password"
                autoComplete="new-password"
                label="Confirm password"
                minLength={8}
                onChange={onChange}
            />
        </>
    );
}

export function AuthSubmit({ processing, children }: { processing: boolean; children: ReactNode }) {
    return (
        <button
            type="submit"
            disabled={processing}
            className="flex min-h-12 w-full items-center justify-center gap-2 rounded-lg bg-accent text-sm font-semibold text-white hover:bg-strong disabled:cursor-wait disabled:opacity-70"
        >
            {children}
            <ArrowRight size={17} aria-hidden="true" />
        </button>
    );
}
