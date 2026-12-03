<script lang="ts">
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
    <form
        class="w-full max-w-sm space-y-5 rounded-3xl border border-white/10 bg-night-800/60 p-8 shadow-2xl shadow-black/40 backdrop-blur"
        onsubmit={handleSubmit}
    >
        <div class="text-center">
            <span aria-hidden="true" class="inline-block animate-float text-4xl text-moon drop-shadow-[0_0_14px_rgba(254,243,199,0.6)]">☾</span>
            <h1 class="mt-2 font-display text-2xl font-semibold tracking-wide text-white">Welcome back</h1>
            <p class="text-sm text-indigo-200/60">Your little list missed you.</p>
        </div>

        {#if message}
            <p class="animate-wiggle rounded-2xl border border-rose-300/20 bg-rose-500/10 px-3 py-2 text-sm text-rose-200">{message}</p>
        {/if}

        <label class="block space-y-1">
            <span class="text-sm font-semibold text-indigo-100/80">Email</span>
            <input
                type="email"
                name="email"
                autocomplete="username"
                required
                class="w-full rounded-xl border border-white/10 bg-white/5 px-3.5 py-2.5 text-white transition outline-none focus:border-violet-300/60 focus:shadow-[0_0_0_4px_rgba(167,139,250,0.18)]"
                bind:value={email}
            />
            {#each errors.email ?? [] as error (error)}
                <span class="block text-sm text-rose-300">{error}</span>
            {/each}
        </label>

        <label class="block space-y-1">
            <span class="text-sm font-semibold text-indigo-100/80">Password</span>
            <input
                type="password"
                name="password"
                autocomplete="current-password"
                required
                class="w-full rounded-xl border border-white/10 bg-white/5 px-3.5 py-2.5 text-white transition outline-none focus:border-violet-300/60 focus:shadow-[0_0_0_4px_rgba(167,139,250,0.18)]"
                bind:value={password}
            />
            {#each errors.password ?? [] as error (error)}
                <span class="block text-sm text-rose-300">{error}</span>
            {/each}
        </label>

        <label class="flex items-center gap-2 text-sm text-indigo-100/70">
            <input type="checkbox" name="remember" class="size-4 accent-violet-400" bind:checked={remember} />
            Remember me
        </label>

        <button
            type="submit"
            class="w-full rounded-full bg-gradient-to-br from-violet-400 to-fuchsia-400 px-4 py-2.5 font-display font-semibold text-night-950 shadow-lg shadow-fuchsia-500/20 transition hover:scale-[1.02] hover:shadow-fuchsia-400/40 active:scale-[0.98] disabled:opacity-50"
            disabled={submitting}
        >
            Log in
        </button>
    </form>
</main>
