<script lang="ts">
    import { goto } from '$app/navigation';
    import { ApiError } from '#lib/api.ts';
    import { login } from '#lib/auth.ts';

    let email = $state('');
    let password = $state('');
    let remember = $state(false);
    let errors = $state<Record<string, string[]>>({});
    let message = $state('');
    let submitting = $state(false);

    async function handleSubmit(event: SubmitEvent) {
        event.preventDefault();
        submitting = true;
        errors = {};
        message = '';

        try {
            await login({ email, password, remember });
            await goto('/');
        } catch (error) {
            if (error instanceof ApiError && Object.keys(error.errors).length > 0) {
                errors = error.errors;
            } else {
                message = error instanceof Error ? error.message : 'Something went wrong.';
            }
            password = '';
        } finally {
            submitting = false;
        }
    }
</script>

<svelte:head>
    <title>Log in · Todos</title>
</svelte:head>

<main class="flex min-h-screen items-center justify-center px-6">
    <form class="w-full max-w-sm space-y-5 rounded-xl bg-white p-8 shadow-sm ring-1 ring-stone-200" onsubmit={handleSubmit}>
        <h1 class="text-xl font-semibold">Log in</h1>

        {#if message}
            <p class="rounded-md bg-red-50 px-3 py-2 text-sm text-red-700">{message}</p>
        {/if}

        <label class="block space-y-1">
            <span class="text-sm font-medium">Email</span>
            <input
                type="email"
                name="email"
                autocomplete="username"
                required
                class="w-full rounded-md border border-stone-300 px-3 py-2"
                bind:value={email}
            />
            {#each errors.email ?? [] as error (error)}
                <span class="block text-sm text-red-600">{error}</span>
            {/each}
        </label>

        <label class="block space-y-1">
            <span class="text-sm font-medium">Password</span>
            <input
                type="password"
                name="password"
                autocomplete="current-password"
                required
                class="w-full rounded-md border border-stone-300 px-3 py-2"
                bind:value={password}
            />
            {#each errors.password ?? [] as error (error)}
                <span class="block text-sm text-red-600">{error}</span>
            {/each}
        </label>

        <label class="flex items-center gap-2 text-sm">
            <input type="checkbox" name="remember" bind:checked={remember} />
            Remember me
        </label>

        <button
            type="submit"
            class="w-full rounded-md bg-stone-900 px-4 py-2 font-medium text-white hover:bg-stone-800 disabled:opacity-50"
            disabled={submitting}
        >
            Log in
        </button>
    </form>
</main>
