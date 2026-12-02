import { currentUser, USER_DEPENDENCY } from '#lib/auth.ts';

import type { LayoutLoad } from './$types';

// The Rust server serves the built app as static files, so everything renders in the browser.
export const ssr = false;
export const prerender = false;

export const load: LayoutLoad = async ({ fetch, depends }) => {
    depends(USER_DEPENDENCY);

    return { user: await currentUser(fetch) };
};
