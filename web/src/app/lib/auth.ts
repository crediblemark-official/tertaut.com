import { createAuthClient } from "better-auth/vue";

// NOTE (Split-Origin Migration): Currently same-origin with tertaut-server.
// When moving frontend to a separate CDN and API to https://api.tertaut.com,
// set `baseURL: import.meta.env.PUBLIC_API_BASE_URL || window.location.origin`
// and configure Better Auth session cookies with Domain=.tertaut.com.
export const authClient = createAuthClient({
  baseURL: typeof window !== "undefined" ? window.location.origin : "http://localhost:3000",
  basePath: "/api/auth",
});
