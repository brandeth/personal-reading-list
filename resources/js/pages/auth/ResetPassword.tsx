import { Form, Link } from '@inertiajs/react';
import { AuthCard, AuthField, AuthSubmit, NewPasswordFields } from '../../components/AuthForm';

export default function ResetPassword({ email, token }: { email?: string; token?: string }) {
    const requestLink = (
        <Link href="/forgot-password" className="font-semibold text-strong underline">
            Request a new link
        </Link>
    );

    if (!email || !token) {
        return (
            <AuthCard
                title="This link is no longer valid"
                description="The link may have expired or already been used. Request another one to reset your password."
            >
                {requestLink}
            </AuthCard>
        );
    }

    return (
        <AuthCard
            title="Choose a new password"
            description="Changing your password signs you out on all devices."
            footer={requestLink}
        >
            <Form
                action="/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="space-y-4"
            >
                {({ errors, processing, clearErrors }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <AuthField
                            name="email"
                            type="email"
                            label="Email address"
                            autoComplete="username"
                            value={email}
                            readOnly
                            error={errors.email ?? errors.token}
                        />
                        <NewPasswordFields error={errors.password} onChange={() => clearErrors('password')} />
                        <AuthSubmit processing={processing}>
                            {processing ? 'Resetting password…' : 'Reset password'}
                        </AuthSubmit>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
