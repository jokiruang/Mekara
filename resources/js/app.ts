import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import { setupMotion } from './lib/motion';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#0150FE',
    },
});

if (typeof document !== 'undefined') {
    setupMotion();
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
