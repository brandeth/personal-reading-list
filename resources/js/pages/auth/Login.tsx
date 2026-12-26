import { Form, Link } from '@inertiajs/react';
import { AuthCard, AuthField, AuthSubmit } from '../../components/AuthForm';

export default function Login({ status }: { status: string | null }) {
    return (
        <AuthCard
            title="Welcome back"
            description="Sign in to your private library."
            status={status}
            footer={
                <>
                    New to Bookshelf?{' '}
                    <Link href="/register" className="font-semibold text-strong underline">
                        Create an account
                    </Link>
                </>
            }
        >
            <Form action="/login" method="post" resetOnError={['password']} className="space-y-4">
                {({ errors, processing, clearErrors }) => (
                    <>
                        <AuthField
                            name="email"
                            type="email"
                            label="Email address"
                            autoComplete="username"
                            maxLength={255}
                            error={errors.email}
                            onChange={() => clearErrors('email')}
                        />
                        <AuthField
                            name="password"
                            type="password"
                            label="Password"
                            autoComplete="current-password"
                            error={errors.password}
                            onChange={() => clearErrors('email', 'password')}
                        />
                        <div className="flex flex-wrap items-center justify-between gap-x-3 text-sm">
                            <label className="flex min-h-11 cursor-pointer items-center gap-2">
                                <input type="checkbox" name="remember" value="1" className="size-4 accent-accent" />
                                Remember me
                            </label>
                            <Link
                                href="/forgot-password"
                                className="flex min-h-11 items-center font-medium text-strong underline"
                            >
                                Forgot password?
                            </Link>
                        </div>
                        <AuthSubmit processing={processing}>{processing ? 'Signing in…' : 'Sign in'}</AuthSubmit>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
