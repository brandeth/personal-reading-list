import { Form, router } from '@inertiajs/react';
import { ArrowDown, ArrowUp, ListOrdered, Pencil, Plus, Trash2, X } from 'lucide-react';
import { useId, useRef, useState } from 'react';
import type { LibraryRoutes, Shelf } from '../library';

const iconButton =
    'grid size-11 shrink-0 place-items-center rounded-lg hover:bg-linen aria-disabled:cursor-default aria-disabled:opacity-30 md:size-9';
const primary = 'min-h-11 rounded-lg bg-accent px-4 font-semibold text-white hover:bg-strong disabled:opacity-60';

export function ShelfManager({ shelves, routes }: { shelves: Shelf[]; routes: LibraryRoutes }) {
    const custom = shelves.filter((s) => !s.kind);
    const dialog = useRef<HTMLDialogElement>(null);
    const title = useId();
    const [editing, setEditing] = useState<{ id: number; deleting: boolean } | null>(null);
    const selected = custom.find((s) => s.id === editing?.id);
    const [busy, setBusy] = useState(false);
    const [message, setMessage] = useState('');
    const [open, setOpen] = useState(false);

    function swap(index: number, moved: Shelf) {
        if (busy || index < 0 || index + 1 >= custom.length) return;
        setMessage('');
        router.patch(
            routes.prefix + '/shelf-order',
            { first_id: custom[index].id, second_id: custom[index + 1].id },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
                onSuccess: () => {
                    const position = custom[index].id === moved.id ? index + 2 : index + 1;
                    setMessage(`${moved.name} moved to position ${position} of ${custom.length}.`);
                },
                onError: (errors) => setMessage(errors.first_id || 'Could not reorder shelves. Please try again.'),
            },
        );
    }

    function edit(shelf?: Shelf, deleting = false) {
        setMessage('');
        setEditing(shelf ? { id: shelf.id, deleting } : null);
        dialog.current?.scrollTo(0, 0);
    }

    return (
        <>
            <button
                className="mx-4 mt-3 flex min-h-11 items-center justify-center gap-2 rounded-lg border border-edge bg-white px-3 text-sm font-semibold text-strong shadow-xs hover:bg-tint md:min-h-10"
                aria-haspopup="dialog"
                onClick={() => {
                    setOpen(true);
                    dialog.current?.showModal();
                }}
            >
                {custom.length ? <ListOrdered size={17} /> : <Plus size={17} />}
                {custom.length ? 'Manage shelves' : 'New shelf'}
            </button>
            <dialog
                ref={dialog}
                aria-labelledby={title}
                onClose={() => {
                    setOpen(false);
                    edit();
                }}
                className="fixed inset-0 m-auto max-h-[90dvh] w-[min(31rem,94vw)] rounded-2xl bg-white p-5 text-sm text-ink shadow-xl sm:p-7"
            >
                <div className="mb-4 flex items-center justify-between gap-2">
                    <h2 id={title} className="font-serif text-2xl font-semibold">
                        {selected ? (editing?.deleting ? 'Delete shelf?' : 'Rename shelf') : 'Manage shelves'}
                    </h2>
                    <button
                        className={iconButton}
                        aria-label="Close shelf manager"
                        onClick={() => dialog.current?.close()}
                    >
                        <X size={20} />
                    </button>
                </div>
                {open &&
                    (selected && editing?.deleting ? (
                        <Form
                            action={routes.prefix + '/shelves/' + selected.id}
                            method="delete"
                            onSuccess={() => {
                                edit();
                                setMessage('Shelf deleted.');
                            }}
                        >
                            {({ processing, errors }) => (
                                <>
                                    <input type="hidden" name="confirmed" value="1" />
                                    <input type="hidden" name="original_name" value={selected.name} />
                                    <p className="leading-relaxed wrap-anywhere text-secondary">
                                        Delete <strong>{selected.name}</strong> ({selected.count}{' '}
                                        {selected.count === 1 ? 'book' : 'books'})? All books on this shelf will move to{' '}
                                        <strong>Want to Read</strong>. Your notes and ratings will stay with them.
                                    </p>
                                    {errors.confirmed && (
                                        <p role="alert" className="mt-2 text-[#a43123]">
                                            {errors.confirmed}
                                        </p>
                                    )}
                                    <div className="mt-5 flex flex-wrap justify-end gap-3">
                                        <button
                                            type="button"
                                            autoFocus
                                            className="min-h-11 px-3 font-medium"
                                            onClick={() => edit()}
                                        >
                                            Cancel
                                        </button>
                                        <button
                                            disabled={processing}
                                            className="min-h-11 rounded-lg bg-[#a43123] px-4 font-semibold text-white hover:bg-[#82271b]"
                                        >
                                            Delete shelf
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    ) : (
                        <Form
                            key={selected?.id ?? 'new'}
                            action={routes.prefix + (selected ? '/shelves/' + selected.id : '/shelves')}
                            method={selected ? 'patch' : 'post'}
                            resetOnSuccess
                            options={{ preserveScroll: true }}
                            onSuccess={() => {
                                edit();
                                setMessage(selected ? 'Shelf renamed.' : 'Shelf created.');
                            }}
                        >
                            {({ processing, errors, clearErrors }) => (
                                <>
                                    {selected && <input type="hidden" name="original_name" value={selected.name} />}
                                    <label className="block font-medium" htmlFor={title + '-name'}>
                                        {selected ? 'Shelf name' : 'New shelf'}
                                    </label>
                                    <div className="mt-2 flex flex-wrap gap-2">
                                        <input
                                            id={title + '-name'}
                                            name="name"
                                            autoFocus
                                            required
                                            maxLength={80}
                                            defaultValue={selected?.name}
                                            placeholder="e.g. Book club"
                                            aria-invalid={!!errors.name}
                                            onChange={() => clearErrors('name')}
                                            className="min-h-11 min-w-0 flex-1 basis-36 rounded-lg border border-edge px-3 aria-invalid:border-[#a43123]"
                                        />
                                        {selected && (
                                            <button
                                                type="button"
                                                className="min-h-11 px-2 font-medium"
                                                onClick={() => edit()}
                                            >
                                                Cancel
                                            </button>
                                        )}
                                        <button disabled={processing || busy} className={primary}>
                                            {selected ? 'Save' : 'Create'}
                                        </button>
                                    </div>
                                    {errors.name && (
                                        <p role="alert" className="mt-2 text-[#a43123]">
                                            {errors.name}
                                        </p>
                                    )}
                                </>
                            )}
                        </Form>
                    ))}
                <p role="status" className="mt-2 wrap-anywhere text-strong empty:mt-0">
                    {message}
                </p>
                {!selected && (
                    <>
                        <p className="mt-5 text-sm text-secondary">
                            {custom.length
                                ? 'Use the arrows to reorder your custom shelves.'
                                : 'Create a shelf for a favorite author, a book club or your next vacation.'}
                        </p>
                        <ul className="mt-3 divide-y divide-rule">
                            {custom.map((shelf, index) => (
                                <li key={shelf.id} className="flex flex-wrap items-center gap-1 py-2">
                                    <span className="min-w-0 flex-1 basis-36 font-medium wrap-anywhere">
                                        {shelf.name} <span className="text-muted">({shelf.count})</span>
                                    </span>
                                    <div className="ml-auto flex text-secondary">
                                        <button
                                            className={iconButton}
                                            aria-disabled={busy || !index}
                                            aria-label={'Move ' + shelf.name + ' up'}
                                            onClick={() => swap(index - 1, shelf)}
                                        >
                                            <ArrowUp size={17} />
                                        </button>
                                        <button
                                            className={iconButton}
                                            aria-disabled={busy || index === custom.length - 1}
                                            aria-label={'Move ' + shelf.name + ' down'}
                                            onClick={() => swap(index, shelf)}
                                        >
                                            <ArrowDown size={17} />
                                        </button>
                                        <button
                                            className={iconButton}
                                            disabled={busy}
                                            aria-label={'Rename ' + shelf.name}
                                            onClick={() => edit(shelf)}
                                        >
                                            <Pencil size={16} />
                                        </button>
                                        <button
                                            className={iconButton + ' text-[#a43123]'}
                                            disabled={busy}
                                            aria-label={'Delete ' + shelf.name}
                                            onClick={() => edit(shelf, true)}
                                        >
                                            <Trash2 size={16} />
                                        </button>
                                    </div>
                                </li>
                            ))}
                        </ul>
                    </>
                )}
            </dialog>
        </>
    );
}
