<script lang="ts">
    import { logout } from '#lib/auth.ts';
    import { sound, toggleMuted } from '#lib/sounds.svelte.ts';

    let { data, children } = $props();

    let loggingOut = $state(false);
    let logoutError = $state('');

    async function handleLogout() {
        loggingOut = true;
        logoutError = '';

        try {
            await logout();
        } catch (error) {
            logoutError = error instanceof Error ? error.message : 'Could not log out.';
        } finally {
            loggingOut = false;
        }
    }
</script>

<svelte:head>
    <title>Todos</title>
</svelte:head>

<header class="border-b border-white/5 bg-night-950/40 backdrop-blur">
    <div class="mx-auto flex max-w-2xl items-center justify-between gap-4 px-6 py-4">
        <a href="/" class="group flex items-center gap-2 font-display text-lg font-semibold tracking-wide">
            <span
                aria-hidden="true"
                class="inline-block text-moon drop-shadow-[0_0_8px_rgba(254,243,199,0.6)] transition-transform duration-500 group-hover:rotate-[-20deg]"
                >☾</span
            >
            Todos
        </a>

        <div class="flex items-center gap-2 text-sm">
            {#if logoutError}
                <span class="text-rose-300">{logoutError}</span>
            {/if}
            <span class="hidden text-indigo-200/60 sm:inline">{data.user.name}</span>
            <button
                type="button"
                class="grid size-9 place-items-center rounded-full text-indigo-200/70 transition hover:bg-white/10 hover:text-white"
                aria-label={sound.muted ? 'Turn sounds on' : 'Turn sounds off'}
                aria-pressed={!sound.muted}
                onclick={toggleMuted}
            >
                <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M11 5 6 9H3v6h3l5 4z" />
                    {#if sound.muted}
                        <path d="m22 9-6 6M16 9l6 6" />
                    {:else}
                        <path d="M15.5 8.5a5 5 0 0 1 0 7M18.5 5.5a9 9 0 0 1 0 13" />
                    {/if}
                </svg>
            </button>
            <button
                type="button"
                class="rounded-full border border-white/10 px-3.5 py-1.5 text-indigo-100/80 transition hover:border-white/25 hover:bg-white/5 hover:text-white disabled:opacity-50"
                disabled={loggingOut}
                onclick={handleLogout}
            >
                Log out
            </button>
        </div>
    </div>
</header>

<main class="mx-auto max-w-2xl px-6 py-12">
    {@render children()}
</main>
