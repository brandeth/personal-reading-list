import { Form, Link } from '@inertiajs/react';
import { AuthCard, AuthField, AuthSubmit } from '../../components/AuthForm';

export default function ForgotPassword({ status }: { status: string | null }) {
    return (
        <AuthCard
            title="Forgot your password?"
            status={status}
            description="Enter your account email to request a reset link. The link expires in one hour."
            footer={
                <Link href="/login" className="font-semibold text-strong underline">
                    Return to sign in
                </Link>
            }
        >
            <Form action="/forgot-password" method="post" className="space-y-5">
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
                        <AuthSubmit processing={processing}>
                            {processing ? 'Requesting link…' : 'Send reset link'}
                        </AuthSubmit>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
