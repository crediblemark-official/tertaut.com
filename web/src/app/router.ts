import { createMemoryHistory, createRouter, createWebHistory } from "vue-router";
import { authClient } from "./lib/auth";
import LoginView from "./views/LoginView.vue";
import DashboardView from "./views/DashboardView.vue";

export const router = createRouter({
  history: import.meta.env.SSR ? createMemoryHistory() : createWebHistory(),
  routes: [
    { path: "/login", component: LoginView },
    { path: "/login/", component: LoginView },
    { path: "/dashboard", component: DashboardView, meta: { requiresAuth: true } },
    { path: "/dashboard/:pathMatch(.*)*", component: DashboardView, meta: { requiresAuth: true } },
  ],
});

router.beforeEach(async (to) => {
  if (import.meta.env.SSR || !to.meta.requiresAuth) return;
  try {
    const { data } = await authClient.getSession();
    if (!data?.user) {
      return { path: "/login/", query: { redirect: to.fullPath } };
    }
  } catch {
    return { path: "/login/", query: { redirect: to.fullPath } };
  }
});
