<script lang="ts">
    import '../../css/app.css';

    let { children } = $props();
</script>

<div class="min-h-screen bg-stone-50 text-stone-900 antialiased">
    {@render children()}
</div>
