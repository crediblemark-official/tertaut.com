import { createMemoryHistory, createRouter, createWebHistory } from "vue-router";
import { authClient } from "./lib/auth";

const LoginView = () => import("./views/LoginView.vue");
const DashboardView = () => import("./views/DashboardView.vue");
const AdminView = () => import("./views/AdminView.vue");

export const router = createRouter({
  history: import.meta.env.SSR ? createMemoryHistory() : createWebHistory(),
  routes: [
    { path: "/login", component: LoginView },
    { path: "/login/", component: LoginView },
    { path: "/dashboard", redirect: "/dashboard/products" },
    { path: "/dashboard/", redirect: "/dashboard/products" },
    {
      path: "/dashboard/products",
      component: DashboardView,
      meta: { requiresAuth: true, section: "products" },
    },
    {
      path: "/dashboard/payments",
      component: DashboardView,
      meta: { requiresAuth: true, section: "payments" },
    },
    { path: "/dashboard/customers", redirect: "/dashboard/products" },
    { path: "/dashboard/orders", redirect: "/dashboard/products" },
    {
      path: "/dashboard/payouts",
      component: DashboardView,
      meta: { requiresAuth: true, section: "payouts" },
    },
    { path: "/dashboard/gateways", redirect: "/dashboard/products" },
    {
      path: "/dashboard/billing",
      component: DashboardView,
      meta: { requiresAuth: true, section: "billing" },
    },
    { path: "/dashboard/p/:appId", redirect: (to) => `/dashboard/p/${to.params.appId}/overview` },
    {
      path: "/dashboard/p/:appId/:tab",
      component: DashboardView,
      meta: { requiresAuth: true, section: "product" },
    },
    { path: "/dashboard/:pathMatch(.*)*", redirect: "/dashboard/products" },
    {
      path: "/admin",
      component: AdminView,
      meta: { requiresAuth: true, section: "admin" },
    },
    {
      path: "/admin/",
      component: AdminView,
      meta: { requiresAuth: true, section: "admin" },
    },
    { path: "/admin/:pathMatch(.*)*", redirect: "/admin/" },
  ],
});

router.beforeEach(async (to) => {
  if (import.meta.env.SSR) return;
  if (to.path.startsWith("/login")) {
    try {
      const { data } = await authClient.getSession();
      if (data?.user) {
        return "/dashboard/products";
      }
    } catch {
      // stay on login
    }
    return;
  }
  if (!to.meta.requiresAuth) return;
  try {
    const { data } = await authClient.getSession();
    if (!data?.user) {
      return { path: "/login/", query: { redirect: to.fullPath } };
    }
  } catch {
    return { path: "/login/", query: { redirect: to.fullPath } };
  }
});
