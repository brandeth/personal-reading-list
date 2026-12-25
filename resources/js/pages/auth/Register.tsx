import { Form, Head, Link } from '@inertiajs/react';
import { ArrowLeft, ArrowRight } from 'lucide-react';

const fields = [
    { name: 'name', label: 'Name', type: 'text', autoComplete: 'name' },
    { name: 'email', label: 'Email address', type: 'email', autoComplete: 'email' },
    { name: 'password', label: 'Password', type: 'password', autoComplete: 'new-password' },
    { name: 'password_confirmation', label: 'Confirm password', type: 'password', autoComplete: 'new-password' },
];

export default function Register() {
    return (
        <main className="grid min-h-dvh place-items-center bg-paper px-4 py-4 text-ink">
            <Head title="Create an account — Bookshelf" />
            <div className="w-full max-w-md">
                <Link href="/" className="mx-auto mb-4 flex w-fit items-center gap-2.5 font-serif text-xl font-bold">
                    <img src="/bookshelf.svg" alt="" width="32" height="32" />
                    Bookshelf
                </Link>
                <section className="rounded-2xl border border-rule bg-white p-6 shadow-card sm:px-9">
                    <h1 className="font-serif text-2xl leading-tight font-bold sm:text-[28px]">Create your account</h1>
                    <p className="mt-2 mb-6 text-sm leading-relaxed text-secondary">
                        Your private library starts empty. The sample books stay in the demo.
                    </p>
                    <Form
                        action="/register"
                        method="post"
                        resetOnError={['password', 'password_confirmation']}
                        className="space-y-4"
                    >
                        {({ errors, processing, clearErrors }) => (
                            <>
                                {fields.map(({ label, name, type, autoComplete }) => (
                                    <div key={name}>
                                        <label htmlFor={name} className="mb-1.5 block text-sm font-medium">
                                            {label}
                                        </label>
                                        <input
                                            id={name}
                                            name={name}
                                            type={type}
                                            autoComplete={autoComplete}
                                            required
                                            minLength={type === 'password' ? 8 : undefined}
                                            maxLength={type === 'password' ? undefined : 255}
                                            aria-invalid={!!errors[name]}
                                            onChange={() =>
                                                clearErrors(name === 'password_confirmation' ? 'password' : name)
                                            }
                                            aria-describedby={
                                                errors[name]
                                                    ? name + '-error'
                                                    : name === 'password'
                                                      ? 'password-hint'
                                                      : undefined
                                            }
                                            className="min-h-11 w-full rounded-lg border border-edge px-3 shadow-xs aria-invalid:border-[#b03628]"
                                        />
                                        {name === 'password' && (
                                            <p id="password-hint" className="mt-1.5 text-xs text-secondary">
                                                Use at least 8 characters.
                                            </p>
                                        )}
                                        {errors[name] && (
                                            <p
                                                role="alert"
                                                id={name + '-error'}
                                                className="mt-1.5 text-sm text-[#a43123]"
                                            >
                                                {errors[name]}
                                            </p>
                                        )}
                                    </div>
                                ))}
                                <button
                                    disabled={processing}
                                    className="mt-2 flex min-h-12 w-full items-center justify-center gap-2 rounded-lg bg-accent text-sm font-semibold text-white hover:bg-strong disabled:cursor-wait disabled:opacity-70"
                                >
                                    {processing ? 'Creating account…' : 'Create account'}
                                    <ArrowRight size={17} aria-hidden="true" />
                                </button>
                            </>
                        )}
                    </Form>
                </section>
                <Link
                    href="/"
                    className="mx-auto mt-3 flex min-h-11 w-fit items-center gap-2 text-sm font-medium text-strong hover:underline"
                >
                    <ArrowLeft size={16} aria-hidden="true" /> Back to the demo library
                </Link>
            </div>
        </main>
    );
}
