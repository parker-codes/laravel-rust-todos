<script lang="ts">
    import { page } from '$app/state';
</script>

<main class="flex min-h-screen flex-col items-center justify-center gap-3 px-6 text-center">
    <span aria-hidden="true" class="animate-float text-5xl">🌠</span>
    <p class="font-display text-4xl font-semibold text-white">{page.status}</p>
    <p class="text-indigo-200/60">{page.error?.message}</p>
    <a href="/" class="mt-2 text-sm text-violet-300 underline-offset-4 hover:underline">Back to your list</a>
</main>
