import { listTodos } from '#lib/todos.ts';

import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent }) => {
    // Loads run in parallel, so wait for the layout's guest redirect before calling a protected endpoint.
    await parent();

    return { todos: await listTodos(fetch) };
};
