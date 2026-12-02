<script lang="ts">
    import { invalidateAll } from '$app/navigation';
    import { tick } from 'svelte';

    import { ApiError } from '#lib/api.ts';
    import { createTodo, deleteTodo, reorderTodos, updateTodo, type Todo, type TodoChanges } from '#lib/todos.ts';

    let { data } = $props();

    // Writable so edits apply instantly; invalidateAll() resyncs it from the server after a failure.
    let todos = $derived(data.todos);

    let newTitle = $state('');
    let creating = $state(false);
    let titleError = $state('');
    let message = $state('');

    let editingId = $state<string | null>(null);
    let editTitle = $state('');

    let draggingId = $state<string | null>(null);
    let idsBeforeDrag: string[] = [];
    let announcement = $state('');

    let savingOrder = false;
    let queuedOrder: string[] | null = null;

    async function handleCreate(event: SubmitEvent) {
        event.preventDefault();
        creating = true;
        titleError = '';
        message = '';

        try {
            const todo = await createTodo(newTitle);
            todos = [...todos, todo];
            newTitle = '';
        } catch (error) {
            if (error instanceof ApiError && error.errors.title) {
                titleError = error.errors.title[0];
            } else {
                showError(error);
            }
        } finally {
            creating = false;
        }
    }

    async function save(todo: Todo, changes: TodoChanges) {
        message = '';

        try {
            const saved = await updateTodo(todo.id, changes);
            todos = todos.map((existing) => (existing.id === saved.id ? saved : existing));
        } catch (error) {
            await resync(error);
        }
    }

    async function remove(todo: Todo) {
        message = '';
        todos = todos.filter((existing) => existing.id !== todo.id);

        try {
            await deleteTodo(todo.id);
        } catch (error) {
            await resync(error);
        }
    }

    function startEditing(todo: Todo) {
        editingId = todo.id;
        editTitle = todo.title;
    }

    async function finishEditing(todo: Todo) {
        if (editingId !== todo.id) return;

        editingId = null;
        const title = editTitle.trim();

        if (title && title !== todo.title) await save(todo, { title });
    }

    function handleEditKeydown(event: KeyboardEvent, todo: Todo) {
        if (event.key === 'Enter') {
            event.preventDefault();
            finishEditing(todo);
        } else if (event.key === 'Escape') {
            editingId = null;
        }
    }

    function handleDragStart(event: DragEvent, todo: Todo) {
        draggingId = todo.id;
        idsBeforeDrag = ids(todos);

        if (event.dataTransfer) {
            event.dataTransfer.effectAllowed = 'move';
            // Firefox won't start a drag without data...
            event.dataTransfer.setData('text/plain', todo.id);
        }
    }

    function handleDragOver(event: DragEvent, index: number) {
        if (!draggingId) return;

        event.preventDefault();
        const from = todos.findIndex((todo) => todo.id === draggingId);

        if (from !== index) todos = move(todos, from, index);
    }

    async function handleDragEnd(event: DragEvent) {
        draggingId = null;

        // Re-sort rather than restore the snapshot, so todos created or saved mid-drag survive a cancel.
        if (event.dataTransfer?.dropEffect === 'none') {
            const rank = (todo: Todo) => idsBeforeDrag.indexOf(todo.id) >>> 0;
            todos = [...todos].sort((a, b) => rank(a) - rank(b));
            return;
        }

        if (ids(todos).join() !== idsBeforeDrag.join()) await saveOrder();
    }

    async function handleHandleKeydown(event: KeyboardEvent, index: number) {
        const offset = event.key === 'ArrowUp' ? -1 : event.key === 'ArrowDown' ? 1 : 0;
        const target = index + offset;

        if (offset === 0 || target < 0 || target >= todos.length) return;

        event.preventDefault();
        const { id, title } = todos[index];
        todos = move(todos, index, target);
        announcement = `Moved “${title}” to position ${target + 1} of ${todos.length}.`;

        await tick();
        document.querySelector<HTMLElement>(`[data-handle="${id}"]`)?.focus();
        await saveOrder();
    }

    // One request at a time, always sending the latest order, so responses can't land out of order.
    async function saveOrder() {
        queuedOrder = ids(todos);
        if (savingOrder) return;

        savingOrder = true;
        message = '';

        try {
            while (queuedOrder) {
                const order = queuedOrder;
                queuedOrder = null;
                await reorderTodos(order);
            }
        } catch (error) {
            queuedOrder = null;
            await resync(error);
        } finally {
            savingOrder = false;
        }
    }

    async function resync(error: unknown) {
        showError(error);
        await invalidateAll();
    }

    function showError(error: unknown) {
        message = error instanceof Error ? error.message : 'Something went wrong.';
    }

    function move(list: Todo[], from: number, to: number): Todo[] {
        const next = [...list];
        const [item] = next.splice(from, 1);
        next.splice(to, 0, item);

        return next;
    }

    function ids(list: Todo[]): string[] {
        return list.map((todo) => todo.id);
    }
</script>

<h1 class="text-2xl font-semibold">Your todos</h1>

<form class="mt-6 flex items-start gap-2" onsubmit={handleCreate}>
    <label class="flex-1">
        <span class="sr-only">New todo</span>
        <input
            type="text"
            name="title"
            placeholder="What needs doing?"
            maxlength="250"
            required
            class="w-full rounded-md border border-stone-300 bg-white px-3 py-2"
            bind:value={newTitle}
        />
        {#if titleError}
            <span class="mt-1 block text-sm text-red-600">{titleError}</span>
        {/if}
    </label>
    <button
        type="submit"
        class="rounded-md bg-stone-900 px-4 py-2 font-medium text-white hover:bg-stone-800 disabled:opacity-50"
        disabled={creating}
    >
        Add
    </button>
</form>

{#if message}
    <p role="alert" class="mt-4 rounded-md bg-red-50 px-3 py-2 text-sm text-red-700">{message}</p>
{/if}

<p class="sr-only" aria-live="polite">{announcement}</p>

{#if todos.length === 0}
    <p class="mt-10 text-center text-stone-500">Nothing to do yet. Add your first todo above.</p>
{:else}
    <ul class="mt-6 divide-y divide-stone-200 rounded-xl bg-white shadow-sm ring-1 ring-stone-200">
        {#each todos as todo, index (todo.id)}
            <li
                class="flex items-center gap-3 px-3 py-2 {draggingId === todo.id ? 'opacity-40' : ''}"
                draggable={editingId !== todo.id}
                ondragstart={(event) => handleDragStart(event, todo)}
                ondragover={(event) => handleDragOver(event, index)}
                ondrop={(event) => event.preventDefault()}
                ondragend={handleDragEnd}
            >
                <!-- Not a <button>: Firefox won't start a drag from a button inside a draggable row. -->
                <span
                    role="button"
                    tabindex="0"
                    data-handle={todo.id}
                    class="cursor-grab rounded px-1 text-stone-400 select-none hover:text-stone-700 focus:text-stone-700"
                    aria-label="Reorder “{todo.title}” (use the up and down arrow keys)"
                    onkeydown={(event) => handleHandleKeydown(event, index)}
                >
                    ⋮⋮
                </span>

                <input
                    type="checkbox"
                    class="size-4"
                    aria-label="Mark “{todo.title}” as done"
                    checked={todo.completed_at !== null}
                    onchange={(event) => save(todo, { completed: event.currentTarget.checked })}
                />

                {#if editingId === todo.id}
                    <!-- svelte-ignore a11y_autofocus -->
                    <input
                        type="text"
                        maxlength="250"
                        aria-label="Edit title"
                        class="flex-1 rounded border border-stone-300 px-2 py-1"
                        autofocus
                        onfocus={(event) => event.currentTarget.select()}
                        bind:value={editTitle}
                        onkeydown={(event) => handleEditKeydown(event, todo)}
                        onblur={() => finishEditing(todo)}
                    />
                {:else}
                    <button
                        type="button"
                        class="flex-1 truncate text-left {todo.completed_at ? 'text-stone-400 line-through' : ''}"
                        aria-label="Edit “{todo.title}”"
                        onclick={() => startEditing(todo)}
                    >
                        {todo.title}
                    </button>
                {/if}

                <button
                    type="button"
                    class="rounded px-2 py-1 text-sm text-stone-500 hover:bg-red-50 hover:text-red-700"
                    aria-label="Delete “{todo.title}”"
                    onclick={() => remove(todo)}
                >
                    Delete
                </button>
            </li>
        {/each}
    </ul>
{/if}
