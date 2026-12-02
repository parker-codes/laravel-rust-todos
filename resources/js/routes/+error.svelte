<script lang="ts">
    import { page } from '$app/state';
</script>

<main class="flex min-h-screen items-center justify-center gap-4 px-6 text-stone-500">
    <span class="border-r border-stone-900/10 pr-4 text-lg font-medium text-stone-900">{page.status}</span>
    <p class="text-sm">{page.error?.message}</p>
</main>
