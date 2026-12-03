<script lang="ts">
    import { invalidateAll } from '$app/navigation';
    import { tick } from 'svelte';
    import { flip } from 'svelte/animate';
    import { backOut } from 'svelte/easing';
    import { prefersReducedMotion } from 'svelte/motion';
    import { fly, scale } from 'svelte/transition';

    import { ApiError } from '#lib/api.ts';
    import { play } from '#lib/sounds.svelte.ts';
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

    let sparklingId = $state<string | null>(null);

    const ACCENTS = ['#c4b5fd', '#f9a8d4', '#6ee7b7', '#fdba74', '#7dd3fc', '#fde68a'];
    const PLACEHOLDERS = ['Feed the dragons', 'Water the moon plants', 'Find the missing sock', 'Write to future me'];
    const placeholder = `What needs doing? (${PLACEHOLDERS[Math.floor(Math.random() * PLACEHOLDERS.length)]}…)`;

    let done = $derived(todos.filter((todo) => todo.completed_at !== null).length);
    let allDone = $derived(todos.length > 0 && done === todos.length);
    let motion = $derived(prefersReducedMotion.current ? 0 : 1);

    async function handleCreate(event: SubmitEvent) {
        event.preventDefault();
        creating = true;
        titleError = '';
        message = '';

        try {
            const todo = await createTodo(newTitle);
            todos = [...todos, todo];
            newTitle = '';
            play.add();
        } catch (error) {
            play.error();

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

    async function toggle(todo: Todo, completed: boolean) {
        const completed_at = completed ? new Date().toISOString() : null;
        todos = todos.map((existing) => (existing.id === todo.id ? { ...existing, completed_at } : existing));

        if (completed) {
            const finishesList = todos.every((other) => other.completed_at !== null);
            sparkle(todo.id);
            play.complete();
            if (finishesList) setTimeout(play.allDone, 280);
        } else {
            play.uncomplete();
        }

        await save(todo, { completed });
    }

    function sparkle(id: string) {
        sparklingId = id;
        setTimeout(() => {
            if (sparklingId === id) sparklingId = null;
        }, 700);
    }

    async function remove(todo: Todo) {
        play.remove();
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
        play.pick();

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
        if (from === index) return;

        // Waiting for the pointer to cross the row's middle stops rows swapping back and forth mid-animation.
        const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
        const middle = rect.top + rect.height / 2;
        const crossed = from < index ? event.clientY > middle : event.clientY < middle;

        if (crossed) todos = move(todos, from, index);
    }

    async function handleDragEnd(event: DragEvent) {
        draggingId = null;

        // Re-sort rather than restore the snapshot, so todos created or saved mid-drag survive a cancel.
        if (event.dataTransfer?.dropEffect === 'none') {
            const rank = (todo: Todo) => idsBeforeDrag.indexOf(todo.id) >>> 0;
            todos = [...todos].sort((a, b) => rank(a) - rank(b));
            return;
        }

        if (ids(todos).join() !== idsBeforeDrag.join()) {
            play.drop();
            await saveOrder();
        }
    }

    async function handleHandleKeydown(event: KeyboardEvent, index: number) {
        const offset = event.key === 'ArrowUp' ? -1 : event.key === 'ArrowDown' ? 1 : 0;
        const target = index + offset;

        if (offset === 0 || target < 0 || target >= todos.length) return;

        event.preventDefault();
        const { id, title } = todos[index];
        todos = move(todos, index, target);
        announcement = `Moved “${title}” to position ${target + 1} of ${todos.length}.`;
        play.move(target);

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
        play.error();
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

    function accent(id: string): string {
        const hash = [...id].reduce((sum, char) => (sum * 31 + char.charCodeAt(0)) >>> 0, 7);

        return ACCENTS[hash % ACCENTS.length];
    }
</script>

<section class="flex items-end justify-between gap-4">
    <div>
        <h1 class="font-display text-3xl font-semibold tracking-wide text-white sm:text-4xl">
            Tonight's little list
        </h1>
        <p class="mt-1 text-indigo-200/60">
            {#if todos.length === 0}
                A blank sky, full of possibility.
            {:else if allDone}
                Every last one done. The night is yours.
            {:else}
                {todos.length - done} to go{done > 0 ? ` · ${done} done` : ''}
            {/if}
        </p>
    </div>

    {#if allDone}
        <span
            aria-hidden="true"
            class="animate-float text-5xl drop-shadow-[0_0_18px_rgba(254,243,199,0.55)]"
            in:scale={{ duration: 500 * motion, easing: backOut, start: 0.3 }}>🌙</span
        >
    {/if}
</section>

<form class="mt-8 flex items-start gap-3" onsubmit={handleCreate}>
    <label class="flex-1">
        <span class="sr-only">New todo</span>
        <input
            type="text"
            name="title"
            {placeholder}
            maxlength="250"
            required
            class="w-full rounded-full border border-white/10 bg-white/5 px-5 py-3 text-white placeholder:text-indigo-200/35 shadow-inner shadow-black/20 transition outline-none focus:border-violet-300/60 focus:bg-white/[0.07] focus:shadow-[0_0_0_4px_rgba(167,139,250,0.18)]"
            bind:value={newTitle}
        />
        {#if titleError}
            <span class="mt-2 block px-5 text-sm text-rose-300" in:fly={{ y: -4, duration: 200 * motion }}>{titleError}</span>
        {/if}
    </label>
    <button
        type="submit"
        class="group flex items-center gap-1.5 rounded-full bg-gradient-to-br from-violet-400 to-fuchsia-400 px-5 py-3 font-display font-semibold text-night-950 shadow-lg shadow-fuchsia-500/20 transition hover:scale-105 hover:shadow-fuchsia-400/40 active:scale-95 disabled:opacity-50"
        disabled={creating}
    >
        <span aria-hidden="true" class="inline-block text-lg leading-none transition-transform duration-300 group-hover:rotate-90">+</span>
        Add
    </button>
</form>

{#key message}
    {#if message}
        <p
            role="alert"
            class="mt-5 animate-wiggle rounded-2xl border border-rose-300/20 bg-rose-500/10 px-4 py-3 text-sm text-rose-200"
        >
            {message}
        </p>
    {/if}
{/key}

<p class="sr-only" aria-live="polite">{announcement}</p>

{#if todos.length === 0}
    <div class="mt-16 flex flex-col items-center text-center" in:fly={{ y: 12, duration: 400 * motion }}>
        <span aria-hidden="true" class="animate-float text-6xl drop-shadow-[0_0_24px_rgba(196,181,253,0.45)]">☁️</span>
        <p class="mt-4 font-display text-lg text-indigo-100/80">Nothing on the list.</p>
        <p class="text-sm text-indigo-200/50">Add a wish above to get started.</p>
    </div>
{:else}
    <ul class="mt-8 space-y-3">
        {#each todos as todo, index (todo.id)}
            {@const completed = todo.completed_at !== null}
            <li
                style:--accent={accent(todo.id)}
                class="group flex items-center gap-3 rounded-2xl border bg-night-800/60 px-3 py-3 shadow-lg shadow-black/20 backdrop-blur-sm transition-[transform,box-shadow,border-color,opacity] duration-200 {draggingId ===
                todo.id
                    ? 'scale-[1.02] rotate-1 border-dashed border-(--accent)/60 opacity-50'
                    : 'border-white/[0.07] hover:-translate-y-0.5 hover:border-(--accent)/30 hover:shadow-(--accent)/10'}"
                draggable={editingId !== todo.id}
                ondragstart={(event) => handleDragStart(event, todo)}
                ondragover={(event) => handleDragOver(event, index)}
                ondrop={(event) => event.preventDefault()}
                ondragend={handleDragEnd}
                animate:flip={{ duration: 220 * motion }}
                in:fly={{ y: -14, duration: 380 * motion, easing: backOut }}
                out:scale={{ start: 0.85, duration: 220 * motion, opacity: 0 }}
            >
                <!-- Not a <button>: Firefox won't start a drag from a button inside a draggable row. -->
                <span
                    role="button"
                    tabindex="0"
                    data-handle={todo.id}
                    class="cursor-grab rounded-lg px-1 text-indigo-200/45 transition outline-none select-none group-hover:text-indigo-200/75 hover:text-(--accent) focus-visible:text-(--accent) focus-visible:ring-2 focus-visible:ring-(--accent)/50 active:cursor-grabbing"
                    aria-label="Reorder “{todo.title}” (use the up and down arrow keys)"
                    onkeydown={(event) => handleHandleKeydown(event, index)}
                >
                    ⋮⋮
                </span>

                <span class="relative grid shrink-0 place-items-center">
                    <input
                        type="checkbox"
                        class="peer size-6 cursor-pointer appearance-none rounded-full border-2 border-(--accent)/60 transition outline-none checked:border-(--accent) checked:bg-(--accent) hover:border-(--accent) hover:shadow-[0_0_12px_var(--accent)] focus-visible:ring-2 focus-visible:ring-(--accent)/50 focus-visible:ring-offset-2 focus-visible:ring-offset-night-900"
                        aria-label="Mark “{todo.title}” as done"
                        checked={completed}
                        onchange={(event) => toggle(todo, event.currentTarget.checked)}
                    />
                    <svg
                        viewBox="0 0 24 24"
                        aria-hidden="true"
                        class="pointer-events-none absolute size-4 scale-50 text-night-950 opacity-0 transition duration-300 ease-[cubic-bezier(0.34,1.56,0.64,1)] peer-checked:scale-100 peer-checked:opacity-100"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="3.5"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                    >
                        <path d="m5 12.5 4.5 4.5L19 7.5" />
                    </svg>
                    {#if sparklingId === todo.id && motion}
                        {#each [0, 45, 90, 135, 180, 225, 270, 315] as angle (angle)}
                            <span
                                class="sparkle"
                                style:--angle="{angle}deg"
                                style:background={angle % 90 === 0 ? 'var(--accent)' : 'var(--color-moon)'}
                            ></span>
                        {/each}
                    {/if}
                </span>

                {#if editingId === todo.id}
                    <!-- svelte-ignore a11y_autofocus -->
                    <input
                        type="text"
                        maxlength="250"
                        aria-label="Edit title"
                        class="min-w-0 flex-1 rounded-lg border border-(--accent)/40 bg-night-950/60 px-2 py-1 text-white outline-none focus:shadow-[0_0_0_3px_color-mix(in_oklab,var(--accent)_25%,transparent)]"
                        autofocus
                        onfocus={(event) => event.currentTarget.select()}
                        bind:value={editTitle}
                        onkeydown={(event) => handleEditKeydown(event, todo)}
                        onblur={() => finishEditing(todo)}
                    />
                {:else}
                    <button
                        type="button"
                        class="min-w-0 flex-1 cursor-text text-left transition-colors duration-300 {completed
                            ? 'text-indigo-200/40'
                            : 'text-indigo-50'}"
                        aria-label="Edit “{todo.title}”"
                        onclick={() => startEditing(todo)}
                    >
                        <span
                            class="relative inline-block max-w-full truncate align-middle after:absolute after:top-1/2 after:left-0 after:h-0.5 after:rounded-full after:bg-(--accent)/70 after:transition-[width] after:duration-500 after:ease-out after:content-[''] {completed
                                ? 'after:w-full'
                                : 'after:w-0'}">{todo.title}</span
                        >
                    </button>
                {/if}

                <button
                    type="button"
                    class="grid size-8 shrink-0 place-items-center rounded-full text-indigo-200/40 transition outline-none group-hover:opacity-100 hover:rotate-90 hover:bg-rose-400/15 hover:text-rose-300 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-rose-300/50 sm:opacity-0"
                    aria-label="Delete “{todo.title}”"
                    onclick={() => remove(todo)}
                >
                    <svg viewBox="0 0 24 24" aria-hidden="true" class="size-4" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round">
                        <path d="M6 6l12 12M18 6 6 18" />
                    </svg>
                </button>
            </li>
        {/each}
    </ul>
{/if}
