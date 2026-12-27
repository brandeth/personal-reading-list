import { Form, Link } from '@inertiajs/react';
import { AuthCard, AuthField, AuthSubmit, NewPasswordFields } from '../../components/AuthForm';

export default function Register() {
    return (
        <AuthCard
            title="Create your account"
            description="Your private library starts empty. Sample books, shelves and goal changes stay in the demo."
            footer={
                <>
                    Already have an account?{' '}
                    <Link href="/login" className="font-semibold text-strong underline">
                        Sign in
                    </Link>
                </>
            }
        >
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="space-y-4"
            >
                {({ errors, processing, clearErrors }) => (
                    <>
                        <AuthField
                            name="name"
                            label="Name"
                            autoComplete="name"
                            maxLength={255}
                            error={errors.name}
                            onChange={() => clearErrors('name')}
                        />
                        <AuthField
                            name="email"
                            label="Email address"
                            type="email"
                            autoComplete="email"
                            maxLength={255}
                            error={errors.email}
                            onChange={() => clearErrors('email')}
                        />
                        <NewPasswordFields error={errors.password} onChange={() => clearErrors('password')} />
                        <AuthSubmit processing={processing}>
                            {processing ? 'Creating account…' : 'Create account'}
                        </AuthSubmit>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
