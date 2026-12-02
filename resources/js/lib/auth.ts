import { invalidate } from '$app/navigation';

import { api } from './api.ts';

export interface User {
    id: string;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface Credentials {
    email: string;
    password: string;
    remember: boolean;
}

// Invalidating this reruns the guards, which redirect after login and logout, so callers don't navigate.
export const USER_DEPENDENCY = 'app:user';

export function currentUser(fetch: typeof globalThis.fetch): Promise<User | null> {
    return api<User | null>('/user', { fetch });
}

export async function login(credentials: Credentials): Promise<void> {
    await api('/session', { method: 'POST', body: credentials });
    await invalidate(USER_DEPENDENCY);
}

// Reloading the user even when the request fails lets an expired session fall through to /login.
export async function logout(): Promise<void> {
    try {
        await api('/session', { method: 'DELETE' });
    } finally {
        await invalidate(USER_DEPENDENCY);
    }
}
