import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', '.svelte-kit/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'public/**', '.svelte-kit/**'],
    },
    plugins: lazyPlugins(() => [
        tailwindcss(),
        sveltekit({
            // The Rust server serves public/ and answers unknown page URLs with 200.html.
            adapter: adapter({ pages: 'public', fallback: '200.html' }),
            files: { src: 'resources/js', assets: 'resources/static' },
        }),
    ]),
    server: {
        host: 'localhost',
        proxy: {
            '/api': { target: 'http://localhost:8000', changeOrigin: true },
        },
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
