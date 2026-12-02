import { api } from './api.ts';

export interface Todo {
    id: string;
    user_id: string;
    title: string;
    position: number;
    completed_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface TodoChanges {
    title?: string;
    completed?: boolean;
}

export function listTodos(fetch: typeof globalThis.fetch): Promise<Todo[]> {
    return api<Todo[]>('/todos', { fetch });
}

export function createTodo(title: string): Promise<Todo> {
    return api<Todo>('/todos', { method: 'POST', body: { title } });
}

export function updateTodo(id: string, changes: TodoChanges): Promise<Todo> {
    return api<Todo>(`/todos/${id}`, { method: 'PUT', body: changes });
}

export async function deleteTodo(id: string): Promise<void> {
    await api(`/todos/${id}`, { method: 'DELETE' });
}

export function reorderTodos(ids: string[]): Promise<Todo[]> {
    return api<Todo[]>('/todos/order', { method: 'PUT', body: { ids } });
}
