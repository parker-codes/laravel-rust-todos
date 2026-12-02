<script lang="ts">
    import { goto } from '$app/navigation';
    import { logout } from '#lib/auth.ts';

    let { data, children } = $props();

    let loggingOut = $state(false);

    async function handleLogout() {
        loggingOut = true;

        try {
            await logout();
            await goto('/login');
        } finally {
            loggingOut = false;
        }
    }
</script>

<svelte:head>
    <title>Todos</title>
</svelte:head>

<header class="border-b border-stone-200 bg-white">
    <div class="mx-auto flex max-w-3xl items-center justify-between px-6 py-4">
        <a href="/" class="font-semibold">Todos</a>

        <div class="flex items-center gap-4 text-sm">
            <span class="text-stone-500">{data.user.name}</span>
            <button
                type="button"
                class="rounded-md border border-stone-300 px-3 py-1.5 hover:bg-stone-100 disabled:opacity-50"
                disabled={loggingOut}
                onclick={handleLogout}
            >
                Log out
            </button>
        </div>
    </div>
</header>

<main class="mx-auto max-w-3xl px-6 py-10">
    {@render children()}
</main>
