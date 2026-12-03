<script lang="ts">
    import '../../css/app.css';

    let { children } = $props();
</script>

<div class="relative min-h-screen overflow-x-hidden bg-night-950 font-sans text-indigo-50 antialiased">
    <div
        aria-hidden="true"
        class="pointer-events-none fixed inset-0 bg-[radial-gradient(ellipse_at_top,rgba(139,92,246,0.22),transparent_60%),radial-gradient(ellipse_at_bottom_right,rgba(236,72,153,0.12),transparent_55%)]"
    ></div>
    <div aria-hidden="true" class="starfield"></div>
    <div
        aria-hidden="true"
        class="pointer-events-none fixed -top-24 -right-24 size-72 rounded-full bg-moon/10 blur-3xl"
    ></div>

    <div class="relative">
        {@render children()}
    </div>
</div>
