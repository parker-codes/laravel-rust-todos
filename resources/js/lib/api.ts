export class ApiError extends Error {
    constructor(
        readonly status: number,
        message: string,
        readonly errors: Record<string, string[]> = {},
    ) {
        super(message);
    }
}

type Fetch = typeof fetch;

// Plain HTTP requests carry no Sec-Fetch-Site header, so writes need the CSRF token the server sets in this cookie.
function xsrfToken(): string | undefined {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));

    return cookie && decodeURIComponent(cookie.slice('XSRF-TOKEN='.length));
}

export async function api<T>(
    path: string,
    { method = 'GET', body, fetch: fetcher = fetch }: { method?: string; body?: unknown; fetch?: Fetch } = {},
): Promise<T> {
    const headers: Record<string, string> = { Accept: 'application/json' };
    const token = xsrfToken();

    if (token) headers['X-XSRF-TOKEN'] = token;
    if (body !== undefined) headers['Content-Type'] = 'application/json';

    const response = await fetcher(`/api${path}`, {
        method,
        headers,
        body: body === undefined ? undefined : JSON.stringify(body),
    });

    // Proxies and the server's HTML error pages don't send JSON, so only parse what says it is.
    const isJson = response.headers.get('content-type')?.includes('application/json') ?? false;
    const data = isJson ? await response.json() : undefined;

    if (!response.ok) {
        const message = data?.message || response.statusText || `Request failed with status ${response.status}.`;

        throw new ApiError(response.status, message, data?.errors);
    }

    return data as T;
}
